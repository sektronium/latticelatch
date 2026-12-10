# latticelatch Roadmap (`v0.1.0` -> `v1.0.0`)

## `v0.1.0` (Current — `2026-12-10`)
- `#![no_std]` (`alloc`), `0` external deps, `#![forbid(unsafe_code)]`.
- `Decision` total-order lattice (`Allow < RequireApproval < Deny`), `RuleOutcome`, `Violation`, and fail-closed `Evaluation`.
- Kani 3/3 lattice law proofs, Miri 4/4, and CI.

## `v0.2.x` (Ecosystem Composition)
- Optional feature-gated adapters for `jsonlatch::JsonTape` and `netlatch::PinPolicy`.
- Optional `serde` feature for serializing `Evaluation` / `Violation` diagnostics.

## `v1.0.0` (SemVer Freeze)
- Lock public API under `cargo-semver-checks`.
