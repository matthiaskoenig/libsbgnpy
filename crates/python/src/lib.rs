//! CPython adapter for the same operations exported through WebAssembly.
use pyo3::prelude::*;

#[pymodule]
mod _native {
    use super::*;

    #[pyfunction]
    fn request(py: Python<'_>, json: &str) -> String {
        py.detach(|| libsbgn_core::request(json))
    }

    #[pyfunction]
    fn decode(data: &[u8]) -> PyResult<String> {
        libsbgn_core::decode(data).map_err(pyo3::exceptions::PyValueError::new_err)
    }
}
