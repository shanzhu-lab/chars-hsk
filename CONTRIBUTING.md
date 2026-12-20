# Contributing

A contribution comes in under the license of the files it changes, as [`REUSE.toml`](REUSE.toml) states it.
There is nothing to sign.

## Data

The levels in `source/` are facts the syllabus publishes, and are under MIT OR Apache-2.0, as the code.
A correction of a level comes in under the same license.
The lists are cut from the syllabus and not edited by hand: [`docs/BUILD.md`](docs/BUILD.md) says how.
Never commit the syllabus or text taken from it.

## Code

The code is under MIT OR Apache-2.0, at your option.
Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

## Checks

Run the hooks before you open a pull request:

```sh
nix develop -c prek run --all-files
nix flake check
```
