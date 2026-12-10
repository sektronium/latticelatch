# latticelatch v0.1.0 — Technical Limits & Non-Goals

- **No rule DSL or parser:** `latticelatch` is the algebraic policy lattice and diagnostic aggregator; parsing JSON payloads or validating network targets belongs to [`jsonlatch`](https://github.com/sektronium/jsonlatch) and [`netlatch`](https://github.com/sektronium/netlatch).
- **Fixed 3-level lattice:** `v0.1.0` models `Allow < RequireApproval < Deny`; custom lattices or weighted scoring are intentionally out of scope.
- **Requires `alloc`:** while `#![no_std]`, `Violation` and `Evaluation` use `alloc::string::String` and `alloc::vec::Vec`.
