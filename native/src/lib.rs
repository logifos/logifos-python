//! The CPython extension: `_logifos_native` delegates to the engine's PyO3
//! transport, the way logifos-ruby's extension delegates to the magnus tier.
//! Request semantics stay in the engine's facade; this crate only names the
//! module the wheel imports.

use pyo3::prelude::*;

#[pymodule]
fn _logifos_native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    logifos_ffi::python::init(module)
}
