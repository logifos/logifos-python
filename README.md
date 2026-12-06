# logifos-python

`logifos` connects Python to the Logifos engine. The wheel carries a compiled
PyO3 extension over the engine's transport — the Python counterpart of
logifos-ruby's magnus extension — so a plain install negotiates, parses and
renders without any external library. A ctypes tier over the C ABI remains for
an explicitly selected `logifos_ffi` cdylib.

## Tiers

1. **The extension (default).** `logifos._logifos_native` is built with maturin
   from `native/`, delegating to `logifos-ffi`'s `python` feature at a pinned
   engine revision. It carries the transport queries and the v1 request;
   request semantics stay in the engine's facade.
2. **The cdylib (explicit).** `NativeContext(library_path=...)`, or
   `LOGIFOS_LIBRARY_PATH`, selects an external `logifos_ffi` shared library
   through ctypes; without either, the system loader is searched.

```python
import logifos

engine = logifos.NativeContext()          # the extension tier
assert engine.tier == "extension"
capabilities = logifos.negotiate(context=engine)
assert {"parse", "render"} <= set(capabilities["implemented_operations"])

parsed = engine.request({"abi_version": 1, "schema_version": 1, "op": "parse",
                         "format": "mathml", "source": "<math><ms>x</ms></math>"})
svg = engine.render(parsed["model"], formula_contract=parsed["formula_contract"],
                    options={"fonts": [logifos.font_resource("main", font_bytes)],
                             "fallback_order": ["main"]})
```

Construction checks ABI version 1, schema version 1, an engine version and the
buffer-v1/JSON-v1 feature bits before transport use, on either tier. Unknown
feature bits are ignored; the package version is independent of ABI and schema
versions. An explicit `library_path` selects that exact file, including
relative file names, and never falls back to the extension. Loading or
compatibility failure raises `NativeLibraryError` without searching elsewhere.

Each context retains its transport (the extension, or the library and its
matching allocator). Contexts can coexist, and constructing one does not change
another. Every response is copied into Python-owned bytes and released exactly
once before JSON decoding. No native response pointer escapes the call.

## Requests, resources and refusals

`engine.request(message)` accepts a dictionary or exact `bytes`, `bytearray`
or `memoryview`. It returns the decoded `result` or raises an `EngineError`
subclass with `code`, `message`, `path` and `stage`. Dictionary requests use
UTF-8 without Unicode normalization; byte requests preserve their exact length,
including embedded NULs, for native decoding. `engine.request_bytes(data)` is
the low-level transport: it returns the complete JSON envelope as owned bytes,
including refusal envelopes. It raises for transport or buffer failures.

`engine.render(formula, fmt="svg", formula_contract=identity, options=options)`
forwards the caller's model and immutable external contract descriptor to the
engine's layout and SVG emitter. The model and contract come from a parse of
the same engine, so caller and artifact always agree. PNG requests raise
`UnsupportedOutputError`; omitting the identity sends null and receives the
core's `InvalidRequestError`. Negotiation supplies no qualified formula
identity, so the runtime never invents one.

Options are per call and use the native envelope keys: `font_size_px`, `display`,
`color`, `limits`, `fonts` and `fallback_order`. The binding does not mutate them
or retain resources between calls. Create a wire font resource from caller bytes
with `logifos.font_resource(resource_id, data, face_index=0)`. It computes SHA-256
and padded base64; put the returned dictionary in `options["fonts"]` and list
its ID in `options["fallback_order"]`. No fonts are bundled, discovered or
fetched; a render without fonts refuses `FontError` (`MISSING_FONT`).

Other native refusals map to `InvalidRequestError`, `ResourceLimitError`,
`FontError`, `ContractError` or the base `EngineError`. Transport failures raise
`TransportError` with numeric `status` and symbolic `code`; malformed native
responses raise `ProtocolError`.

The module functions `logifos.negotiate` and `logifos.render` accept either
`context=engine` or `library_path=...`. Without either they construct a context
using the selection rules above. There is no mutable process-wide context.

## Installed-package checks

CI builds the engine cdylib at the revision `native/Cargo.toml` pins and sets
`LOGIFOS_TEST_LIBRARY` to it, so the ctypes tier's integration checks run
against the same engine as the compiled tier. Without it they are skipped, and
the compiled-tier and fixed-response checks still run. With the package
installed (editable or from a wheel), from the checkout:

```sh
LOGIFOS_TEST_LIBRARY=/path/to/liblogifos_ffi.so python -m pytest tests -q
```

A built wheel is qualified from outside the source checkout: install it into a
separate virtual environment, name it with `LOGIFOS_TEST_WHEEL`, and run the
same suite from another directory, or use the standalone form with isolated
imports:

```sh
python -m pip install dist/*.whl pytest
cd "$(mktemp -d)"
LOGIFOS_TEST_WHEEL=/path/to/logifos-0.1.1-*.whl \
LOGIFOS_TEST_LIBRARY=/path/to/liblogifos_ffi.so \
  python -m pytest -p no:cacheprovider "$checkout/tests" -q
python -I "$checkout/tests/test_distribution.py" /path/to/logifos-0.1.1-*.whl
```

Here `checkout` names the source checkout. The distribution checks compare the
wheel and the installed distribution with this checkout's `pyproject.toml`;
without `LOGIFOS_TEST_WHEEL` they are skipped. The fixed responses test Python
encoding and ownership only. Native tests establish negotiation, UTF-8 byte
limits, typed refusals, per-call options, independent contexts and repeated
cleanup.
