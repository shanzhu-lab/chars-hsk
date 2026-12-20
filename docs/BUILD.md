# How the build works

The workspace has two crates:
`types/`, the crate `chars-hsk` with the types of the dataset, and `builder/`, the binary `chars-hsk-builder` that writes `result/` through them.
`nix build` builds the binary with crane and runs it on `source/`.

## The saved lists

The syllabus is a PDF without a revision to pin, so the two lists are saved in `source/`, one line per character, the character and its level apart by a tab:

| File                 | Holds                                            |
| -------------------- | ------------------------------------------------ |
| `source/reading.tsv` | the recognition characters (认读字), 3,088 lines |
| `source/writing.tsv` | the writing characters (书写字), 1,200 lines     |

Each is in the order of the syllabus.
Neither the PDF nor the text taken from it is committed:
the lists hold the characters and their levels and nothing else.
The builder checks them on every build, as [`SCHEMA.md`](SCHEMA.md) describes, and fails on any line that does not fit.

The lists are not edited by hand.
`chars-hsk-builder extract` cuts them from the text `pdftotext -raw` takes out of the syllabus.
It finds the heading of each list, such as `HSK（一级）认读字`, takes the numbered entries below it, `1. 爱`, and leaves out the glyphs of the page's watermark, which are not numbered.
Each list must be numbered from 1 to the count the builder expects for its level.

## The build

`chars-hsk-builder build` reads the lists, checks them, and writes:

- `hsk.json`, through the types of the crate,
- `schema/hsk.schema.json`, from the same types,
- `NOTICE.md`, from the same values as `meta`, so the two cannot disagree,
- `LICENSES/`, the texts of MIT and Apache-2.0.

The day in the notice is the day of the commit the build is made from, which the flake passes as `--day`.
`nix flake check` builds the dataset, runs the tests, reads `result/` back through the crate with `chars-hsk-builder check`, and checks the formatting.
CI also rebuilds the dataset with `nix build --rebuild`, which fails when a second build differs from the first.

## When the syllabus changes

1. Download the new PDF, and find the pages of its character lists.
2. Cut the lists again, from the dev shell:

   ```sh
   pdftotext -raw -f <first page> -l <last page> syllabus.pdf - | cargo run -p chars-hsk-builder -- extract --source source
   ```

3. In `builder/src/syllabus.rs`, update the address, the day of the fetch, the SHA-256 of the PDF, its date of publication, the headings and the count of each level.
4. Run `nix build` and `nix flake check`, and read the diff of `source/`.
5. If the format of `hsk.json` changes, raise `SCHEMA` in the types crate, and release a new major version.

A release is a tag `v<major>.<minor>.<patch>` on `main`.
The release workflow builds `result/` and attaches it as `chars-hsk-<tag>.tar.gz` with its SHA-256.
