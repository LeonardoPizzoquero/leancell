//! leancell for the browser: one function that takes the bytes of a workbook and returns the smaller one.

use leancell::{Error, Options, Report};
use wasm_bindgen::prelude::*;

/// A workbook that was made smaller.
#[wasm_bindgen]
pub struct Shrunk {
    bytes: Vec<u8>,
    report: Report,
}

#[wasm_bindgen]
impl Shrunk {
    /// Take the bytes of the new workbook. A second call returns nothing.
    #[wasm_bindgen(js_name = takeBytes)]
    pub fn take_bytes(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.bytes)
    }

    /// The file has a digital signature, so it was not changed.
    #[wasm_bindgen(getter)]
    pub fn signed(&self) -> bool {
        self.report.signed
    }

    /// The result is the original: it is signed, or nothing made it smaller.
    #[wasm_bindgen(getter)]
    pub fn unchanged(&self) -> bool {
        self.report.unchanged
    }
}

/// Make a workbook smaller. The error is a word that the page translates: `unsupported`, `damaged` or `mismatch`.
#[wasm_bindgen]
pub fn shrink(file: &[u8], fast: bool) -> Result<Shrunk, JsValue> {
    leancell::shrink(file, &Options { fast, ..Options::default() })
        .map(|(bytes, report)| Shrunk { bytes, report })
        .map_err(|error| {
            JsValue::from_str(match error {
                Error::Unsupported(_) => "unsupported",
                Error::Mismatch(_) => "mismatch",
                _ => "damaged",
            })
        })
}
