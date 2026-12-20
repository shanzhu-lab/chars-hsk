# The format of `hsk.json`

The fields are documented in the types crate, [`types/src/lib.rs`](../types/src/lib.rs), and in `result/schema/hsk.schema.json`, which the build makes from it.
This file says what spans fields, and why.

## The envelope

```json
{
  "meta": {
    "schema": 1,
    "source": "…",
    "fetched": "2026-12-20",
    "license": "MIT OR Apache-2.0",
    "notice": "…"
  },
  "characters": {
    "一": { "reading": "1", "writing": "1-2" },
    "万": { "reading": "2" }
  }
}
```

`meta` comes first.
`schema` is the schema version, and the major version of the releases that hold it.
A reader rejects a file of another version before it reads any other field, as `chars_hsk::read` does.
`fetched` is the day the syllabus was saved, as it has no revision to pin.
The day of the build is in no field, so two builds of one commit are the same file.
`notice` names the syllabus and every change the build makes, with the day of the commit the build is made from, so the file still credits its source once it leaves `result/`.

## Characters and levels

`characters` holds every character the syllabus lists to read, keyed by character, in the order of the code points.
A character to write is always one to read as well, so the writing level stands beside the reading level, and a character that is only read has no `writing`.

The syllabus does not split every level:
it gives the characters to read for the levels 7 to 9 as one list, and the characters to write for the levels 1 and 2, and for 7 to 9.
A level is therefore a string, `1` to `6` or a band such as `7-9`, and never a number.
A band is kept as the syllabus gives it, and no character is assigned to a level within it.

The lists are checked against each other when the file is built:

- every level has as many characters as the syllabus numbers,
- a character is read at one level, and written at one level at most,
- every character to write is also one to read,
- and no character is written in a band that ends before the level at which it is read.
