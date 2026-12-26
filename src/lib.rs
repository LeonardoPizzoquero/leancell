//! leancell makes Excel files (.xlsx, .xlsm) smaller without changing what is in them.
//!
//! Excel writes the name of every cell (`A1`, `B1`, ...) in the file, although the standard makes it optional: a cell
//! without a name stands to the right of the one before. In a file full of numbers these names can be more than half of
//! the compressed bytes. leancell removes the ones that can be worked out, and a few other things that Excel makes again.
//!
//! ```no_run
//! let old = std::fs::read("report.xlsx")?;
//! let (new, report) = leancell::shrink(&old, &leancell::Options::default())?;
//! std::fs::write("small.xlsx", new)?;
//! println!("{} -> {} bytes", report.bytes_before, report.bytes_after);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
#![warn(clippy::pedantic)]
#![allow(
    clippy::cast_precision_loss,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::must_use_candidate
)]

pub mod cli;
mod error;
mod package;
mod sheet;

pub use error::Error;

/// Settings of a run.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Pack faster, for a file that is a little larger.
    pub fast: bool,
    /// Remove the names of cells with formulas too. Excel and `LibreOffice` open the result; openpyxl and pandas do not.
    pub all_names: bool,
}

/// What was done to a file.
#[derive(Clone, Debug)]
pub struct Report {
    /// Size of the original.
    pub bytes_before: usize,
    /// Size of the result.
    pub bytes_after: usize,
    /// Number of sheets with data.
    pub sheets: usize,
    /// Sheets that were left as they are, because they hold something unexpected.
    pub sheets_kept: usize,
    /// The file has a digital signature, so it was not changed.
    pub signed: bool,
    /// The result is the original: it is signed, or nothing made it smaller.
    pub unchanged: bool,
}

/// Make the bytes of a workbook smaller.
///
/// The result is read again and compared with the original before it is returned, and it is never larger.
pub fn shrink(file: &[u8], options: &Options) -> Result<(Vec<u8>, Report), Error> {
    let old = package::open(file)?;
    let signed = package::is_signed(&old);
    let mut report = Report {
        bytes_before: file.len(),
        bytes_after: file.len(),
        sheets: 0,
        sheets_kept: 0,
        signed,
        unchanged: true,
    };
    if signed {
        return Ok((file.to_vec(), report));
    }
    let mut new = Vec::with_capacity(old.len());
    for part in &old {
        let mut bytes = None;
        if package::is_sheet(&part.name) && sheet::has_data(&part.bytes) {
            bytes = sheet::slim(&part.bytes, options.all_names);
            report.sheets += 1;
            report.sheets_kept += usize::from(bytes.is_none());
        }
        new.push(package::Part { name: part.name.clone(), bytes: bytes.unwrap_or_else(|| part.bytes.clone()) });
    }
    package::drop_calculation_chain(&mut new);
    let packed = package::pack(&new, options.fast)?;
    if packed.len() >= file.len() {
        return Ok((file.to_vec(), report));
    }
    package::check(&old, &packed)?;
    report.bytes_after = packed.len();
    report.unchanged = false;
    Ok((packed, report))
}
