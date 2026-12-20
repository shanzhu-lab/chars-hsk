# chars-hsk

[![CI](https://github.com/shanzhu-lab/chars-hsk/actions/workflows/ci.yml/badge.svg)](https://github.com/shanzhu-lab/chars-hsk/actions/workflows/ci.yml)

`chars-hsk` builds the character lists of [新版HSK考试大纲](https://hsk.cn-bj.ufileos.com/3.0/%E6%96%B0%E7%89%88HSK%E8%80%83%E8%AF%95%E5%A4%A7%E7%BA%B2%EF%BC%88%E8%AF%8D%E6%B1%87%E3%80%81%E6%B1%89%E5%AD%97%E3%80%81%E8%AF%AD%E6%B3%95%EF%BC%89.pdf), the HSK syllabus of November 2025, into one JSON file keyed by character. It keeps the level at which each of the 3,088 characters is read and, for the 1,200 characters to write, the level at which it is written, and nothing else of the syllabus. The levels are published by the Center for Language Education and Cooperation (中外语言交流合作中心), and the data and code are under [MIT](types/LICENSE-MIT) or [Apache-2.0](types/LICENSE-APACHE).

## Contents

`nix build` writes `result/`:

| File        | Holds                                                             |
| ----------- | ----------------------------------------------------------------- |
| `hsk.json`  | every character to read, with its reading level and writing level |
| `schema/`   | the JSON Schema of each JSON file                                 |
| `NOTICE.md` | the source, author and license of each file                       |
| `LICENSES/` | the text of each license                                          |

[`docs/SCHEMA.md`](docs/SCHEMA.md) describes the format.

## Usage

Download the archive of a [release](https://github.com/shanzhu-lab/chars-hsk/releases). Releases follow Semantic Versioning, and the major version is the schema version of the build.

With Nix, build it, or take the flake as an input and use its `packages.<system>.default`:

```sh
nix build github:shanzhu-lab/chars-hsk
```

From Rust, read it through the crate, pinned to a commit:

```toml
chars-hsk = { git = "https://github.com/shanzhu-lab/chars-hsk", rev = "<commit>" }
```

## Development

```sh
nix develop            # the dev shell, or `direnv allow` once
nix build              # result/
nix flake check        # the build, the tests and the formatting
nix fmt                # format every file
prek install           # run the hooks before every commit
prek run --all-files   # run them by hand
pdftotext -raw -f 270 -l 330 syllabus.pdf - | cargo run -p chars-hsk-builder -- extract --source source   # cut the lists from the syllabus again
```

[`docs/BUILD.md`](docs/BUILD.md) says how the build works.

## Sources

| Source                                                                                                                                                                                                                           | Author                                                               | License     | Pinned by                   |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- | ----------- | --------------------------- |
| [新版HSK考试大纲（词汇、汉字、语法）](https://hsk.cn-bj.ufileos.com/3.0/%E6%96%B0%E7%89%88HSK%E8%80%83%E8%AF%95%E5%A4%A7%E7%BA%B2%EF%BC%88%E8%AF%8D%E6%B1%87%E3%80%81%E6%B1%89%E5%AD%97%E3%80%81%E8%AF%AD%E6%B3%95%EF%BC%89.pdf) | Center for Language Education and Cooperation (中外语言交流合作中心) | none stated | `source/`, saved 2026-12-20 |

Which character belongs to which level is a fact the syllabus publishes, so only the levels are kept, and neither the syllabus nor text taken from it is in this repository.

## License

The data in `result/` comes from the syllabus of the Center for Language Education and Cooperation (中外语言交流合作中心). Which character belongs to which level is a fact, not a work, so the data, the saved lists in `source/` and the code are all under [MIT](types/LICENSE-MIT) or [Apache-2.0](types/LICENSE-APACHE), at your option. `result/NOTICE.md` names the license of each file. [`REUSE.toml`](REUSE.toml) states the license of every file.
