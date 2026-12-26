//! Python bindings: thin wrappers, the rest is in `python/leancell/__init__.py`.

use pyo3::prelude::*;

#[pymodule]
mod _leancell {
    use leancell::{Error, Options, Report};
    use pyo3::exceptions::{PyRuntimeError, PyValueError};
    use pyo3::prelude::*;

    #[pymodule_export]
    #[allow(non_upper_case_globals)]
    const __version__: &str = env!("CARGO_PKG_VERSION");

    /// The new bytes, then the size before, the sheets, the sheets kept, and whether it is signed or unchanged.
    type Shrunk = (Vec<u8>, usize, usize, usize, bool, bool);

    #[pyfunction]
    fn shrink_bytes(py: Python<'_>, data: Vec<u8>, fast: bool, all_names: bool) -> PyResult<Shrunk> {
        let options = Options { fast, all_names };
        let (bytes, report) = py.detach(|| leancell::shrink(&data, &options)).map_err(|error| match error {
            Error::Mismatch(_) => PyRuntimeError::new_err(error.to_string()),
            _ => PyValueError::new_err(error.to_string()),
        })?;
        let Report { bytes_before, sheets, sheets_kept, signed, unchanged, .. } = report;
        Ok((bytes, bytes_before, sheets, sheets_kept, signed, unchanged))
    }

    /// Runs the command and returns its exit code.
    #[pyfunction]
    fn run_cli(py: Python<'_>, arguments: Vec<String>) -> u8 {
        py.detach(|| leancell::cli::run(arguments, &mut std::io::stdout(), &mut std::io::stderr()))
    }
}
