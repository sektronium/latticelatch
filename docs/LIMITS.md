# latticelatch v0.1.0 — Technical Limits & Non-Goals

- **No rule DSL or parser:** `latticelatch` is the algebraic policy lattice and diagnostic aggregator; parsing JSON payloads or validating network targets belongs to [`jsonlatch`](https://github.com/sektronium/jsonlatch) and [`netlatch`](https://github.com/sektronium/netlatch).
- **Fixed 3-level lattice:** `v0.1.0` models `Allow < RequireApproval < Deny`; custom lattices or weighted scoring are intentionally out of scope.
- **Requires `alloc`:** while `#![no_std]`, `Violation` and `Evaluation` use `alloc::string::String` and `alloc::vec::Vec`.
- **`join`, not `meet`:** composition is the lattice join (supremum/maximum). `Decision::meet` is a `#[deprecated]` alias with identical behaviour, kept for `0.1.0` source compatibility; the published `0.1.0` exposes only `meet`. This sandbox tree is unpublished, and the commit the published `0.1.0` was built from is not recorded in this repo.
- **Verification scope:** exhaustive tests cover all 9/9 pairs and 27/27 triples; the 3 Kani harnesses check the same 9–27 combinations and add no coverage beyond that enumeration. Kani/Miri/`cargo-deny` figures are historical local runs, not CI gates proven on a runner.
