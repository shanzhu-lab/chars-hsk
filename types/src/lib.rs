//! The types of the chars-hsk dataset: the level at which each character of
//! the 2026 HSK is read and, for the characters to write, written.
//!
//! [`read`] reads `hsk.json` of a build and rejects a file of another
//! [`SCHEMA`].

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The schema version this crate reads and writes, the major version of the
/// releases that hold it.
pub const SCHEMA: u32 = 1;

/// `hsk.json`: every character of the syllabus with its levels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hsk {
    pub meta: Meta,
    /// Every character the syllabus lists to read, keyed by character.
    pub characters: BTreeMap<char, Levels>,
}

/// Where the data comes from, under which license, and what the build
/// changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Meta {
    /// The schema version of the file. A reader rejects a file of another.
    pub schema: u32,
    /// The address of the syllabus the lists were taken from.
    pub source: String,
    /// The day the syllabus was fetched, as `YYYY-MM-DD`.
    pub fetched: String,
    /// The license of the file, as an SPDX expression.
    pub license: String,
    /// The syllabus, its publisher, and every change the build made, with
    /// the day of the change.
    pub notice: String,
}

/// The levels of one character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Levels {
    /// The level at which the character is read (认读字).
    pub reading: Reading,
    /// The level at which it is written (书写字), absent for the
    /// characters that are only read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub writing: Option<Writing>,
}

/// A level of the characters to read. The syllabus gives the levels 7 to 9
/// as one band.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
pub enum Reading {
    #[serde(rename = "1")]
    Level1,
    #[serde(rename = "2")]
    Level2,
    #[serde(rename = "3")]
    Level3,
    #[serde(rename = "4")]
    Level4,
    #[serde(rename = "5")]
    Level5,
    #[serde(rename = "6")]
    Level6,
    #[serde(rename = "7-9")]
    Levels7To9,
}

/// A level of the characters to write. The syllabus gives the levels 1 and
/// 2 as one band, and the levels 7 to 9 as another.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
pub enum Writing {
    #[serde(rename = "1-2")]
    Levels1To2,
    #[serde(rename = "3")]
    Level3,
    #[serde(rename = "4")]
    Level4,
    #[serde(rename = "5")]
    Level5,
    #[serde(rename = "6")]
    Level6,
    #[serde(rename = "7-9")]
    Levels7To9,
}

impl Reading {
    /// Every level, from the first.
    pub const ALL: [Self; 7] = [
        Self::Level1,
        Self::Level2,
        Self::Level3,
        Self::Level4,
        Self::Level5,
        Self::Level6,
        Self::Levels7To9,
    ];

    /// The level as the file writes it: `1` to `6`, or `7-9`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Level1 => "1",
            Self::Level2 => "2",
            Self::Level3 => "3",
            Self::Level4 => "4",
            Self::Level5 => "5",
            Self::Level6 => "6",
            Self::Levels7To9 => "7-9",
        }
    }

    /// The first and the last level of the band.
    pub fn levels(self) -> (u8, u8) {
        match self {
            Self::Level1 => (1, 1),
            Self::Level2 => (2, 2),
            Self::Level3 => (3, 3),
            Self::Level4 => (4, 4),
            Self::Level5 => (5, 5),
            Self::Level6 => (6, 6),
            Self::Levels7To9 => (7, 9),
        }
    }
}

impl Writing {
    /// Every level, from the first.
    pub const ALL: [Self; 6] = [
        Self::Levels1To2,
        Self::Level3,
        Self::Level4,
        Self::Level5,
        Self::Level6,
        Self::Levels7To9,
    ];

    /// The level as the file writes it: `1-2`, `3` to `6`, or `7-9`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Levels1To2 => "1-2",
            Self::Level3 => "3",
            Self::Level4 => "4",
            Self::Level5 => "5",
            Self::Level6 => "6",
            Self::Levels7To9 => "7-9",
        }
    }

    /// The first and the last level of the band.
    pub fn levels(self) -> (u8, u8) {
        match self {
            Self::Levels1To2 => (1, 2),
            Self::Level3 => (3, 3),
            Self::Level4 => (4, 4),
            Self::Level5 => (5, 5),
            Self::Level6 => (6, 6),
            Self::Levels7To9 => (7, 9),
        }
    }
}

impl fmt::Display for Reading {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl fmt::Display for Writing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The JSON Schema of `hsk.json`.
pub fn schema() -> schemars::Schema {
    schemars::schema_for!(Hsk)
}

/// Reads `hsk.json` at `path`.
///
/// # Errors
///
/// When the file cannot be read, holds another schema version than
/// [`SCHEMA`], or is not a dataset of this schema.
pub fn read(path: impl AsRef<Path>) -> Result<Hsk, Error> {
    let path = path.as_ref();
    let at = |kind| Error {
        path: path.to_path_buf(),
        kind,
    };
    let bytes = std::fs::read(path).map_err(|err| at(ErrorKind::Io(err)))?;
    match serde_json::from_slice::<Probe>(&bytes) {
        Ok(Probe {
            meta: ProbeMeta { schema },
        }) if schema == SCHEMA => {}
        Ok(Probe {
            meta: ProbeMeta { schema },
        }) => return Err(at(ErrorKind::Schema(Some(schema)))),
        Err(err) if err.is_data() => return Err(at(ErrorKind::Schema(None))),
        Err(err) => return Err(at(ErrorKind::Json(err))),
    }
    serde_json::from_slice(&bytes).map_err(|err| at(ErrorKind::Json(err)))
}

#[derive(Deserialize)]
struct Probe {
    meta: ProbeMeta,
}

#[derive(Deserialize)]
struct ProbeMeta {
    schema: u32,
}

/// Why a file could not be read.
#[derive(Debug)]
pub struct Error {
    path: PathBuf,
    kind: ErrorKind,
}

#[derive(Debug)]
enum ErrorKind {
    Io(std::io::Error),
    Schema(Option<u32>),
    Json(serde_json::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = self.path.display();
        match &self.kind {
            ErrorKind::Io(err) => write!(f, "reading {path}: {err}"),
            ErrorKind::Schema(Some(found)) => write!(
                f,
                "{path} holds schema {found}, and this reader reads schema {SCHEMA}, \
                 the one of the chars-hsk releases {SCHEMA}.x.y"
            ),
            ErrorKind::Schema(None) => write!(
                f,
                "{path} names no schema in `meta.schema`, and this reader reads schema \
                 {SCHEMA}, the one of the chars-hsk releases {SCHEMA}.x.y"
            ),
            ErrorKind::Json(err) => write!(f, "{path} is no chars-hsk dataset: {err}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            ErrorKind::Io(err) => Some(err),
            ErrorKind::Json(err) => Some(err),
            ErrorKind::Schema(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, text: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("chars-hsk-{}-{name}.json", std::process::id()));
        std::fs::write(&path, text).unwrap();
        path
    }

    const META: &str =
        r#""source":"s","fetched":"2026-12-20","license":"MIT OR Apache-2.0","notice":"n""#;

    #[test]
    fn reads_a_dataset_of_its_schema() {
        let hsk = read(file(
            "dataset",
            &format!(
            r#"{{"meta":{{"schema":1,{META}}},"characters":{{"爱":{{"reading":"1","writing":"1-2"}},"龟":{{"reading":"7-9"}}}}}}"#
        )))
        .unwrap();
        assert_eq!(
            hsk.characters[&'爱'],
            Levels {
                reading: Reading::Level1,
                writing: Some(Writing::Levels1To2)
            }
        );
        assert_eq!(hsk.characters[&'龟'].writing, None);
    }

    #[test]
    fn rejects_another_schema_before_reading_further() {
        let err = read(file("schema-2", r#"{"meta":{"schema":2},"levels":[]}"#)).unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Schema(Some(2))), "{err}");
        assert!(err.to_string().contains("releases 1.x.y"), "{err}");
    }

    #[test]
    fn rejects_a_file_without_schema() {
        let err = read(file("no-schema", r#"{"levels":{}}"#)).unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Schema(None)), "{err}");
    }

    #[test]
    fn rejects_unknown_fields() {
        let err = read(file(
            "unknown-field",
            &format!(
            r#"{{"meta":{{"schema":1,{META}}},"characters":{{"爱":{{"reading":"1","tone":3}}}}}}"#
        )))
        .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Json(_)), "{err}");
    }

    #[test]
    fn rejects_a_level_the_syllabus_does_not_have() {
        let err = read(file(
            "unknown-level",
            &format!(
            r#"{{"meta":{{"schema":1,{META}}},"characters":{{"爱":{{"reading":"1","writing":"2"}}}}}}"#
        )))
        .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Json(_)), "{err}");
    }

    #[test]
    fn the_names_are_the_ones_serde_writes() {
        for level in Reading::ALL {
            assert_eq!(
                serde_json::to_value(level).unwrap(),
                serde_json::Value::from(level.as_str())
            );
        }
        for level in Writing::ALL {
            assert_eq!(
                serde_json::to_value(level).unwrap(),
                serde_json::Value::from(level.as_str())
            );
        }
    }
}
