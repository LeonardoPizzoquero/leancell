# AGENTS.md

Guidance for AI coding agents (and humans) working **on** this repository.
To **use** leancell as a tool, read [`llms.txt`](llms.txt) and the [skill](skills/leancell/SKILL.md).

## Project in one paragraph

leancell rewrites an Excel file so that it is smaller. It is a Rust library with a command and Python bindings. It removes from
the XML of the sheets what a reader can work out, packs the parts again, and compares the result with the original before it
returns it.

## Checks (all must pass before a commit)

| Command | What it checks |
|---|---|
| `cargo fmt --all --check` | formatting |
| `cargo clippy --workspace --all-targets -- -D warnings` | lint |
| `cargo test --release` | Rust tests |
| `pip install -e ".[dev]"` then `pytest` | Python tests; install again after a change in Rust |
| `ruff check . && ruff format --check . && mypy` | Python lint, formatting, types |
| `cd web && npm ci && npm run wasm`, then `npm run format:check`, `lint`, `typecheck`, `test`, `build` | the site |
| `pwsh tests/excel.ps1 OLD_FOLDER NEW_FOLDER` | Excel itself sees the same workbooks (Windows with Excel) |

Run the last one on real workbooks after any change to `src/sheet.rs` or `src/package.rs`. It starts its own Excel, invisible and
with macros off. On Windows, set `CARGO_TARGET_DIR` to a short path if the linker cannot open a file.

## Layout

| Path | Contents |
|---|---|
| `src/lib.rs` | public API: `shrink`, options, report |
| `src/sheet.rs` | what goes from the XML of a sheet, and the comparison of two sheets |
| `src/package.rs` | the parts of the file, the calculation chain, packing, and the comparison of two files |
| `src/cli.rs` | the command |
| `python/` | bindings, Python API and their tests |
| `tests/excel.ps1` | the comparison in Excel |
| `web/` | the site: `web/wasm` compiles the library for the browser, `web/src` is the page ([design](web/DESIGN.md)) |

## Conventions

- **Nothing may change.** Never weaken the checks in `package::check` and `sheet::same`. When in doubt, leave the sheet alone.
- **A file that opens is not enough.** Compare values, formulas and formats, as `tests/excel.ps1` does.
- **Readers matter.** A new removal must work in Excel, LibreOffice, openpyxl, calamine and SheetJS, or stay behind an option.
- `52.0` stays `52.0`: openpyxl would read `52` as another type.
- **Benchmark honesty.** A new claim needs workbooks that nobody looked at, a goal written before the run, and one run.
- English in code and documentation; `README.pt-BR.md` mirrors `README.md`. Conventional Commits.

## Definition of done

1. All checks pass. 2. New behaviour has tests; fixes have a regression test. 3. README (both languages), `llms.txt` and the
skill are updated if the command or the API changed.
