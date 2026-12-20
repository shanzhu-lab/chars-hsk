use std::fmt::Write;

use crate::syllabus::{FETCHED, PUBLISHED, PUBLISHER, SHA256, TITLE, URL};
use crate::{LICENSE, LICENSES};

const REPOSITORY: &str = "https://github.com/shanzhu-lab/chars-hsk";

fn source() -> String {
    format!(
        "the recognition characters (认读字) and the writing characters (书写字) of {TITLE}, \
         the syllabus of the HSK published by {PUBLISHER} in {PUBLISHED} ({URL}, fetched \
         {FETCHED})"
    )
}

const CHANGES: [&str; 4] = [
    "only the level of each character is kept, and neither the syllabus nor text taken from \
     it",
    "the characters are keyed by character, in the order of their code points",
    "the writing level of a character stands beside its reading level",
    "a level the syllabus gives as a band, 1 to 2 or 7 to 9, is kept as that band",
];

pub(crate) fn meta(day: &str) -> String {
    format!(
        "Taken from {}. Changed by chars-hsk ({REPOSITORY}) on {day}: {}. Which character \
         belongs to which level is a fact the syllabus publishes, so the file is under the \
         license of the code, {LICENSE}.",
        source(),
        CHANGES.join("; ")
    )
}

pub(crate) fn markdown(day: &str, reading: usize, writing: usize) -> String {
    let mut changes = String::new();
    for change in CHANGES {
        let _ = writeln!(changes, "  - {}.", capitalize(change));
    }
    let licenses: Vec<String> = LICENSES
        .iter()
        .map(|license| format!("[`{license}`](LICENSES/{license}.txt)"))
        .collect();
    format!(
        "# Notice\n\
         \n\
         ## `hsk.json`\n\
         \n\
         The levels of the {reading} characters to read and the {writing} characters to write \
         of the HSK.\n\
         \n\
         - Source: {}.\n\
         - SHA-256 of the syllabus as fetched: `{SHA256}`.\n\
         - Author: {PUBLISHER}.\n\
         - License: `{LICENSE}`, {}. Which character belongs to which level is a fact the \
         syllabus publishes, so the file is under the license of the code of {REPOSITORY}.\n\
         - Changed by chars-hsk on {day}:\n\
         {changes}\
         \n\
         ## `schema/hsk.schema.json`\n\
         \n\
         The JSON Schema of `hsk.json`, made from the types of {REPOSITORY}.\n\
         \n\
         - License: `{LICENSE}`, {}.\n",
        capitalize(&source()),
        licenses.join(" or "),
        licenses.join(" or "),
    )
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}
