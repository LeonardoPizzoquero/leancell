---
name: leancell
description: Make Excel files (.xlsx, .xlsm) smaller without changing their content. Use when a spreadsheet is too large to e-mail or upload, when someone asks to compress or shrink an Excel file, or when an application should produce smaller .xlsx files.
---

# Make an Excel file smaller

1. Run it. The original is not changed.

   ```console
   leancell report.xlsx --json
   ```

2. Read `bytes_before` and `bytes_after` from the output and report the saving. `unchanged: true` means that the file was already
   small, or that it is signed (`signed: true`), and the output is a copy.
3. Say that Excel brings the old size back if someone edits and saves the file.
4. Replace the original only if the user asks for it.

If the saving is small, look for pictures inside the file: leancell does not touch them. If the file will be read by JavaScript code
with ExcelJS, do not use leancell.

Install: `pip install leancell`, or run it once with `uvx leancell report.xlsx --json`.
