"""Make Excel files smaller without changing what is in them."""

from __future__ import annotations

from dataclasses import dataclass
from os import PathLike
from pathlib import Path

from leancell import _leancell
from leancell._leancell import __version__

__all__ = ["Report", "__version__", "shrink", "shrink_bytes"]


@dataclass(frozen=True)
class Report:
    """What was done to a file."""

    bytes_before: int
    bytes_after: int
    sheets: int
    """Sheets with data."""
    sheets_kept: int
    """Sheets that were left as they are, because they hold something unexpected."""
    signed: bool
    """The file has a digital signature, so it was not changed."""
    unchanged: bool
    """The result is the original: it is signed, or nothing made it smaller."""
    path: Path | None = None
    """The new file, if one was written."""

    @property
    def saving(self) -> float:
        """The share of bytes that was saved: 0.4 for a file that is 40% smaller."""
        return 1 - self.bytes_after / self.bytes_before


def shrink_bytes(data: bytes, *, fast: bool = False, all_names: bool = False) -> tuple[bytes, Report]:
    """Make the bytes of a workbook smaller, for files that are not on disk.

    :param fast: pack faster, for a result that is a little larger.
    :param all_names: remove the names of cells with formulas too. Excel opens the result, openpyxl and pandas do not.
    :raises ValueError: it is not a workbook, or it is protected by a password.
    """
    new, before, sheets, kept, signed, unchanged = _leancell.shrink_bytes(data, fast, all_names)
    return new, Report(before, len(new), sheets, kept, signed, unchanged)


def shrink(
    source: str | PathLike[str],
    target: str | PathLike[str] | None = None,
    *,
    fast: bool = False,
    all_names: bool = False,
) -> Report:
    """Write a smaller copy of an Excel file.

    The original is not changed. Without ``target``, ``report.xlsx`` becomes ``report-small.xlsx``. A file that is
    already there is replaced. The options are the ones of :func:`shrink_bytes`.
    """
    source = Path(source)
    path = source.with_name(f"{source.stem}-small{source.suffix}") if target is None else Path(target)
    if path.exists() and path.samefile(source):
        raise ValueError("the target must be another file")
    new, report = shrink_bytes(source.read_bytes(), fast=fast, all_names=all_names)
    path.write_bytes(new)
    return Report(
        report.bytes_before,
        report.bytes_after,
        report.sheets,
        report.sheets_kept,
        report.signed,
        report.unchanged,
        path,
    )
