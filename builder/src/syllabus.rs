use std::collections::BTreeMap;
use std::fmt::{Display, Write};

use chars_hsk::{Levels, Reading, Writing};

pub(crate) const TITLE: &str = "新版HSK考试大纲（词汇、汉字、语法）";
pub(crate) const PUBLISHER: &str =
    "中外语言交流合作中心 (Center for Language Education and Cooperation)";
pub(crate) const PUBLISHED: &str = "November 2025";
pub(crate) const URL: &str = "https://hsk.cn-bj.ufileos.com/3.0/%E6%96%B0%E7%89%88HSK%E8%80%83%E8%AF%95%E5%A4%A7%E7%BA%B2%EF%BC%88%E8%AF%8D%E6%B1%87%E3%80%81%E6%B1%89%E5%AD%97%E3%80%81%E8%AF%AD%E6%B3%95%EF%BC%89.pdf";
pub(crate) const FETCHED: &str = "2026-12-20";
pub(crate) const SHA256: &str = "a4544ceb385349a0ea078cccecb9319c7338a0cbd8308fa08d47d6d4d3bba023";

const READING: [(&str, Reading, usize); 7] = [
    ("HSK（一级）认读字", Reading::Level1, 246),
    ("HSK（二级）认读字", Reading::Level2, 125),
    ("HSK（三级）认读字", Reading::Level3, 284),
    ("HSK（四级）认读字", Reading::Level4, 441),
    ("HSK（五级）认读字", Reading::Level5, 431),
    ("HSK（六级）认读字", Reading::Level6, 413),
    ("HSK（七—九级）认读字", Reading::Levels7To9, 1148),
];

const WRITING: [(&str, Writing, usize); 6] = [
    ("HSK（一级）~（二级）书写字", Writing::Levels1To2, 100),
    ("HSK（三级）书写字", Writing::Level3, 150),
    ("HSK（四级）书写字", Writing::Level4, 150),
    ("HSK（五级）书写字", Writing::Level5, 150),
    ("HSK（六级）书写字", Writing::Level6, 150),
    ("HSK（七—九级）书写字", Writing::Levels7To9, 500),
];

const END: &str = "HSK（一级）语法";

pub(crate) struct Lists {
    pub(crate) reading: Vec<(char, Reading)>,
    pub(crate) writing: Vec<(char, Writing)>,
}

impl Lists {
    pub(crate) fn extract(text: &str) -> Result<Self, String> {
        let headings: Vec<&str> = READING
            .iter()
            .map(|(heading, ..)| *heading)
            .chain(WRITING.iter().map(|(heading, ..)| *heading))
            .chain([END])
            .collect();
        let mut starts = Vec::with_capacity(headings.len());
        let mut from = 0;
        for heading in &headings {
            let at = text[from..]
                .find(heading)
                .ok_or_else(|| format!("the syllabus has no heading {heading} after the last"))?;
            starts.push((from + at, from + at + heading.len()));
            from += at + heading.len();
        }
        let bodies: Vec<&str> = starts
            .windows(2)
            .map(|pair| &text[pair[0].1..pair[1].0])
            .collect();
        let mut reading = Vec::new();
        for ((heading, level, count), body) in READING.iter().zip(&bodies) {
            reading.extend(numbered(heading, body, *count)?.map(|glyph| (glyph, *level)));
        }
        let mut writing = Vec::new();
        for ((heading, level, count), body) in WRITING.iter().zip(&bodies[READING.len()..]) {
            writing.extend(numbered(heading, body, *count)?.map(|glyph| (glyph, *level)));
        }
        let lists = Self { reading, writing };
        lists.levels()?;
        Ok(lists)
    }

    pub(crate) fn parse(reading: &str, writing: &str) -> Result<Self, String> {
        let lists = Self {
            reading: lines("reading.tsv", reading)?,
            writing: lines("writing.tsv", writing)?,
        };
        lists.levels()?;
        Ok(lists)
    }

    pub(crate) fn write(&self) -> (String, String) {
        (tsv(&self.reading), tsv(&self.writing))
    }

    pub(crate) fn levels(&self) -> Result<BTreeMap<char, Levels>, String> {
        for (heading, level, count) in READING {
            let found = self.reading.iter().filter(|(_, l)| *l == level).count();
            if found != count {
                return Err(format!("{heading} has {found} characters, not {count}"));
            }
        }
        for (heading, level, count) in WRITING {
            let found = self.writing.iter().filter(|(_, l)| *l == level).count();
            if found != count {
                return Err(format!("{heading} has {found} characters, not {count}"));
            }
        }
        let mut levels = BTreeMap::new();
        for &(glyph, reading) in &self.reading {
            let listed = Levels {
                reading,
                writing: None,
            };
            if levels.insert(glyph, listed).is_some() {
                return Err(format!("{glyph} is read at two levels"));
            }
        }
        for &(glyph, writing) in &self.writing {
            let Some(listed) = levels.get_mut(&glyph) else {
                return Err(format!("{glyph} is to be written, but not to be read"));
            };
            if listed.writing.replace(writing).is_some() {
                return Err(format!("{glyph} is written at two levels"));
            }
            if writing.levels().1 < listed.reading.levels().0 {
                return Err(format!(
                    "{glyph} is written at level {writing}, before it is read at level {}",
                    listed.reading
                ));
            }
        }
        Ok(levels)
    }
}

fn numbered<'a>(
    heading: &str,
    body: &'a str,
    count: usize,
) -> Result<impl Iterator<Item = char> + 'a, String> {
    let entries = entries(body);
    let numbers: Vec<usize> = entries.iter().map(|(number, _)| *number).collect();
    if !numbers.iter().copied().eq(1..=count) {
        return Err(format!(
            "{heading} is not numbered 1 to {count}: {} entries, the last {:?}",
            numbers.len(),
            numbers.last()
        ));
    }
    Ok(entries.into_iter().map(|(_, glyph)| glyph))
}

fn entries(body: &str) -> Vec<(usize, char)> {
    let mut entries = Vec::new();
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        let Some(digit) = c.to_digit(10) else {
            continue;
        };
        let mut number = digit as usize;
        while let Some(digit) = chars.peek().and_then(|c| c.to_digit(10)) {
            number = number * 10 + digit as usize;
            chars.next();
        }
        if chars.next_if_eq(&'.').is_none() {
            continue;
        }
        while chars.next_if(|c| c.is_whitespace()).is_some() {}
        if let Some(glyph) = chars.next_if(|c| is_han(*c)) {
            entries.push((number, glyph));
        }
    }
    entries
}

fn tsv(list: &[(char, impl Display)]) -> String {
    let mut text = String::new();
    for (glyph, level) in list {
        let _ = writeln!(text, "{glyph}\t{level}");
    }
    text
}

fn is_han(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}')
}

fn lines<L: serde::de::DeserializeOwned>(name: &str, text: &str) -> Result<Vec<(char, L)>, String> {
    text.lines()
        .enumerate()
        .map(|(index, line)| {
            let at = || format!("{name}, line {}: {line:?}", index + 1);
            let (glyph, level) = line.split_once('\t').ok_or_else(at)?;
            let mut glyphs = glyph.chars();
            let (Some(glyph), None) = (glyphs.next(), glyphs.next()) else {
                return Err(format!("{} is not one character", at()));
            };
            let level = serde_json::from_value(serde_json::Value::from(level))
                .map_err(|_| format!("{} names no level of the syllabus", at()))?;
            Ok((glyph, level))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_numbered_glyphs_and_leaves_the_watermark() {
        assert_eq!(
            entries("国\n1. 爱\n际\n2. 八\n汉\n10.  爸\n考"),
            vec![(1, '爱'), (2, '八'), (10, '爸')]
        );
    }

    #[test]
    fn a_saved_list_reads_back_as_it_was_written() {
        let lists = Lists {
            reading: vec![('爱', Reading::Level1), ('龟', Reading::Levels7To9)],
            writing: vec![('爱', Writing::Levels1To2)],
        };
        let (reading, writing) = lists.write();
        assert_eq!(reading, "爱\t1\n龟\t7-9\n");
        assert_eq!(writing, "爱\t1-2\n");
        let read = Lists {
            reading: lines("reading.tsv", &reading).unwrap(),
            writing: lines("writing.tsv", &writing).unwrap(),
        };
        assert_eq!(read.reading, lists.reading);
        assert_eq!(read.writing, lists.writing);
    }

    #[test]
    fn a_line_with_an_unknown_level_fails() {
        assert!(lines::<Writing>("writing.tsv", "爱\t2\n").is_err());
        assert!(lines::<Reading>("reading.tsv", "爱爸\t2\n").is_err());
    }
}
