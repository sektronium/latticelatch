# latticelatch Roadmap (`v0.1.0` -> `v1.0.0`)

## `v0.1.0` (Current — `2026-12-10`)
- `#![no_std]` (`alloc`), `0` external deps, `#![forbid(unsafe_code)]`.
- `Decision` total-order lattice (`Allow < RequireApproval < Deny`), `RuleOutcome`, `Violation`, and fail-closed `Evaluation`.
- Exhaustive join-law tests (9/9 pairs, 27/27 triples) plus 3 Kani harnesses over the same 9–27 combinations (no coverage beyond the enumeration), a historical local Miri 4/4 run, and CI. Kani/Miri/`cargo-deny` are not CI gates proven on a runner. Sandbox rename `meet`→`join` (deprecated alias) is unpublished; published `0.1.0` exposes only `meet`.

## `v0.2.x` (Ecosystem Composition)
- Optional feature-gated adapters for `jsonlatch::JsonTape` and `netlatch::PinPolicy`.
- Optional `serde` feature for serializing `Evaluation` / `Violation` diagnostics.

## `v1.0.0` (SemVer Freeze)
- Lock public API under `cargo-semver-checks`.
