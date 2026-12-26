import json
import subprocess
import sys
from datetime import date

import openpyxl
import pytest
from openpyxl.styles import Font
from python_calamine import CalamineWorkbook

import leancell


@pytest.fixture
def workbook(tmp_path):
    book = openpyxl.Workbook()
    sheet = book.active
    for number in range(1, 2001):
        sheet.append([number, f"city {number % 9}", number / 7, None, number % 2 == 0, date(2026, 1, 1 + number % 28)])
        sheet[f"G{number}"] = f"=A{number}*2"
    sheet["C5"].number_format = "0.00"
    sheet["B7"].font = Font(bold=True)
    sheet.merge_cells("J2:K4")
    sheet["Z90"] = "far away"
    book.create_sheet("empty")
    path = tmp_path / "book.xlsx"
    book.save(path)
    return path


def cells(path):
    book = openpyxl.load_workbook(path)
    return [
        (sheet.title, sheet.merged_cells.ranges, cell.coordinate, cell.value, cell.number_format, cell.font.b)
        for sheet in book
        for row in sheet.iter_rows()
        for cell in row
    ]


def test_the_file_gets_smaller_and_stays_the_same(workbook):
    report = leancell.shrink(workbook)
    assert report.path == workbook.with_name("book-small.xlsx")
    assert report.bytes_after == report.path.stat().st_size < workbook.stat().st_size * 0.7
    assert report.sheets == 1
    assert report.sheets_kept == 0
    assert 0.3 < report.saving < 1
    assert cells(report.path) == cells(workbook)
    values = [CalamineWorkbook.from_path(path).get_sheet_by_index(0).to_python() for path in (workbook, report.path)]
    assert values[0] == values[1]


def test_bytes(workbook):
    new, report = leancell.shrink_bytes(workbook.read_bytes(), fast=True)
    assert len(new) == report.bytes_after
    assert report.path is None
    again, second = leancell.shrink_bytes(new, fast=True)
    assert second.unchanged
    assert again == new


def test_errors(workbook):
    with pytest.raises(ValueError, match="not a workbook"):
        leancell.shrink_bytes(b"a text")
    with pytest.raises(ValueError, match="another file"):
        leancell.shrink(workbook, workbook)
    with pytest.raises(FileNotFoundError):
        leancell.shrink(workbook.with_name("missing.xlsx"))


def test_command(workbook):
    run = [sys.executable, "-m", "leancell.cli", str(workbook), "--json"]
    result = json.loads(subprocess.run(run, capture_output=True, text=True, check=True).stdout)
    assert result["output"].endswith("book-small.xlsx")
    assert result["sheets"] == 1
    assert subprocess.run(run, capture_output=True, check=False).returncode == 1
    assert subprocess.run([*run, "--force"], capture_output=True, check=False).returncode == 0
