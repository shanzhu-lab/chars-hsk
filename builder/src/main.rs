mod notice;
mod syllabus;

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use chars_hsk::{Hsk, Meta, SCHEMA};

use crate::syllabus::Lists;

const LICENSE: &str = "MIT OR Apache-2.0";
const LICENSES: [&str; 2] = ["MIT", "Apache-2.0"];

fn main() -> ExitCode {
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let _ = writeln!(std::io::stderr(), "chars-hsk-builder: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let (command, flags) = args.split_first().ok_or_else(usage)?;
    let mut flags = Flags::parse(flags)?;
    match command.as_str() {
        "build" => {
            let source = flags.path("source")?;
            let licenses = flags.path("licenses")?;
            let day = flags.take("day")?;
            let out = flags.path("out")?;
            flags.done()?;
            build(&source, &licenses, &day, &out)
        }
        "extract" => {
            let source = flags.path("source")?;
            flags.done()?;
            extract(&source)
        }
        "check" => {
            let result = flags.path("result")?;
            flags.done()?;
            check(&result)
        }
        _ => Err(usage()),
    }
}

fn usage() -> String {
    "usage: chars-hsk-builder build --source DIR --licenses DIR --day YYYY-MM-DD --out DIR\n       \
     chars-hsk-builder extract --source DIR < syllabus.txt\n       \
     chars-hsk-builder check --result DIR"
        .to_owned()
}

fn build(source: &Path, licenses: &Path, day: &str, out: &Path) -> Result<(), String> {
    if !is_day(day) {
        return Err(format!("--day {day} is no day of the form YYYY-MM-DD"));
    }
    let lists = Lists::parse(
        &read_to_string(&source.join("reading.tsv"))?,
        &read_to_string(&source.join("writing.tsv"))?,
    )?;
    let characters: BTreeMap<_, _> = lists.levels()?;
    let reading = characters.len();
    let writing = characters.values().filter(|l| l.writing.is_some()).count();
    let hsk = Hsk {
        meta: Meta {
            schema: SCHEMA,
            source: syllabus::URL.to_owned(),
            fetched: syllabus::FETCHED.to_owned(),
            license: LICENSE.to_owned(),
            notice: notice::meta(day),
        },
        characters,
    };
    create_dir(&out.join("schema"))?;
    create_dir(&out.join("LICENSES"))?;
    write(&out.join("hsk.json"), &json(&hsk)?)?;
    write(
        &out.join("schema/hsk.schema.json"),
        &json(&chars_hsk::schema())?,
    )?;
    write(
        &out.join("NOTICE.md"),
        &notice::markdown(day, reading, writing),
    )?;
    for license in LICENSES {
        let name = format!("{license}.txt");
        write(
            &out.join("LICENSES").join(&name),
            &read_to_string(&licenses.join(&name))?,
        )?;
    }
    Ok(())
}

fn extract(source: &Path) -> Result<(), String> {
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|err| format!("reading the syllabus from stdin: {err}"))?;
    let (reading, writing) = Lists::extract(&text)?.write();
    write(&source.join("reading.tsv"), &reading)?;
    write(&source.join("writing.tsv"), &writing)
}

fn check(result: &Path) -> Result<(), String> {
    chars_hsk::read(result.join("hsk.json")).map_err(|err| err.to_string())?;
    let schema = read_to_string(&result.join("schema/hsk.schema.json"))?;
    if schema != json(&chars_hsk::schema())? {
        return Err("schema/hsk.schema.json is not the schema of the types crate".to_owned());
    }
    Ok(())
}

struct Flags(BTreeMap<String, String>);

impl Flags {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut flags = BTreeMap::new();
        let mut args = args.iter();
        while let Some(flag) = args.next() {
            let name = flag
                .strip_prefix("--")
                .ok_or_else(|| format!("{flag} is no flag\n{}", usage()))?;
            let value = args
                .next()
                .ok_or_else(|| format!("{flag} has no value\n{}", usage()))?;
            if flags.insert(name.to_owned(), value.clone()).is_some() {
                return Err(format!("{flag} is given twice"));
            }
        }
        Ok(Self(flags))
    }

    fn take(&mut self, name: &str) -> Result<String, String> {
        self.0
            .remove(name)
            .ok_or_else(|| format!("--{name} is missing\n{}", usage()))
    }

    fn path(&mut self, name: &str) -> Result<PathBuf, String> {
        self.take(name).map(PathBuf::from)
    }

    fn done(self) -> Result<(), String> {
        match self.0.keys().next() {
            Some(name) => Err(format!("--{name} is no flag of this command\n{}", usage())),
            None => Ok(()),
        }
    }
}

fn is_day(day: &str) -> bool {
    let bytes = day.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

fn json(value: &impl serde::Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(value)
        .map(|text| text + "\n")
        .map_err(|err| err.to_string())
}

fn read_to_string(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|err| format!("reading {}: {err}", path.display()))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|err| format!("writing {}: {err}", path.display()))
}

fn create_dir(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|err| format!("creating {}: {err}", path.display()))
}
