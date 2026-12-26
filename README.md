# leancell

[![ci](https://github.com/LeonardoPizzoquero/leancell/actions/workflows/ci.yml/badge.svg)](https://github.com/LeonardoPizzoquero/leancell/actions/workflows/ci.yml)
[![PyPI](https://img.shields.io/pypi/v/leancell)](https://pypi.org/project/leancell/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Makes Excel files smaller without changing what is in them. [Português](README.pt-BR.md)

```console
$ leancell mali-3w-2023.xlsx
mali-3w-2023-small.xlsx: 2437269 -> 382155 bytes (-84.3%), 6.3 s
```

Excel writes the name of every cell in the file: `A1`, `B1`, `C1`, and so on. The standard makes it optional, because a cell
without a name stands to the right of the one before. In a file full of numbers, these names can be more than half of the
compressed bytes. leancell removes the ones that can be worked out, and Excel opens the result as usual.

**In the browser:** [leancell.leonardopizzoquero.dev](https://leancell.leonardopizzoquero.dev). The files are not uploaded.

## Results

49 real workbooks from eight open-data portals, which the program had never seen, measured once with a frozen version:

| | Packing again (ZIP, level 9) | leancell |
|---|---:|---:|
| Median saving | 17% | **43%** |
| Smallest and largest saving | | 1% and 89% |
| Files that got larger | 0 | 0 |

Workbooks full of numbers and short texts save the most. A workbook that is mostly pictures saves little.

After the run, Excel opened all 49 results. Every value and formula was the same, and so were a sample of formats and the number
of charts, tables, comments, links and rules. openpyxl and calamine read the same values from all of them.

## Install

```console
pip install leancell          # or: uvx leancell report.xlsx
```

The [releases](https://github.com/LeonardoPizzoquero/leancell/releases) have the program alone, without Python. With Rust 1.88 or
later: `cargo install --git https://github.com/LeonardoPizzoquero/leancell`.

## Use

```console
leancell report.xlsx                     # writes report-small.xlsx
leancell report.xlsx -o out.xlsx         # another name
leancell *.xlsx --fast                   # much faster, a little larger
leancell report.xlsx --json              # one JSON object per file, for scripts and agents
```

From Python, on files or on bytes:

```python
import leancell

report = leancell.shrink("report.xlsx", "small.xlsx")
print(f"{report.saving:.0%} smaller")

small, report = leancell.shrink_bytes(data)  # before sending a file from a web application
```

From Rust: `leancell::shrink(&bytes, &leancell::Options::default())`.

## What opens the result

| Program | |
|---|---|
| Excel, LibreOffice | yes |
| openpyxl and pandas, calamine, SheetJS, read-excel-file | yes |
| **ExcelJS** | **no**: it needs the name of every cell |

Tested with Excel 16 for Windows. Google Sheets, Numbers and Power BI were not tested. If another program reads your files,
try one first.

## What it promises

- **The same content.** The result is read back and compared with the original, cell by cell and part by part, before it is
  written. A sheet with something unexpected is left as it is.
- **Never larger**, and the original is not touched.
- Files with a digital signature are not changed, since any change would break it. Macros are kept as they are.

## Limits

- When Excel saves the file again, it writes the names back and the size returns. leancell suits files that you send, publish
  or keep.
- Files with a password and the old `.xls` format are refused.
- Pictures are not made smaller.

## How it works

In the sheets, it removes the names of rows and cells that follow the one before, the hints `spans` and `dyDescent`, and
digits beyond what a number needs (`0.28999999999999998` is stored as `0.29`, the same number for Excel). Cells after a gap keep
their names, and so do cells with formulas, because openpyxl needs them; `--all-names` removes those too. It drops the list of
the order of calculation, which Excel makes again. Then it packs each part with Zopfli, a slower search for the same ZIP format.

## License

MIT
