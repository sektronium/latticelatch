# Changelog

All notable changes to `latticelatch` will be documented in this file.

## [0.1.0] - 2026-12-10

### Added
- `Decision` bounded total-order lattice (`Allow < RequireApproval < Deny`) with `Decision::meet`.
- `RuleOutcome`, `Violation`, and fail-closed `Evaluation` (`from_outcomes`, `combine`).
- Kani symbolic proofs for commutativity, associativity, idempotence, identity, absorption, and monotonicity.
