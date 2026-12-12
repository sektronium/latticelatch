# Changelog

All notable changes to `latticelatch` will be documented in this file.

## [Unreleased]

### Changed
- LAT-01: renamed `Decision::meet` to `Decision::join` — under
  `Allow < RequireApproval < Deny` the operation returns the greater
  (more restrictive) decision, i.e. the lattice join (supremum), not the
  meet (infimum). `meet` is kept as a `#[deprecated]` alias with identical
  behaviour (same 3×3 table, 9/9). Docs corrected: `Deny` is the absorbing
  element of the join (not the lattice absorption law), and the Kani claim
  is calibrated — 3 harnesses over the 9–27 combinations of the 3-value
  enum, fully covered by the new exhaustive test
  `join_exhaustive_table_and_laws` (table = max 9/9, associativity 27/27).

## [0.1.0] - 2026-12-10

### Added
- `Decision` bounded total-order lattice (`Allow < RequireApproval < Deny`) with the composition operation then named `Decision::meet` (renamed to `join` in Unreleased, LAT-01; `meet` is now a deprecated alias).
- `RuleOutcome`, `Violation`, and fail-closed `Evaluation` (`from_outcomes`, `combine`).
- Kani symbolic proofs for commutativity, associativity, idempotence, identity element, absorbing element, and monotonicity of the join (3 harnesses over 9–27 combinations; see Unreleased calibration).
