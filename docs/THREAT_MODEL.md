# latticelatch v0.1.0 — Lightweight Threat Model

| ID | Threat & Attack Surface | Control | Verification |
| --- | --- | --- | --- |
| LL-01 | Policy relaxation when composing multiple rule sets (`Allow` overriding `Deny` or `RequireApproval`) | `Decision::join` (supremum/maximum) on a bounded total-order lattice (`Allow < RequireApproval < Deny`) where `Deny` is the absorbing element | `prove_lattice_identity_absorbing_element_and_monotonicity`, `join_exhaustive_table_and_laws` (9/9 pairs, 27/27 triples), `deny_dominates_require_approval_and_allow` |
| LL-02 | Fail-open on empty or misconfigured policy sets (0 rules evaluated -> implicit allow) | `Evaluation::from_outcomes` defaults empty iterators to `Decision::Deny` with synthetic violation `lattice.empty_policy_set` | `empty_policy_set_is_fail_closed_deny` |
| LL-03 | Order-dependent evaluation results across pipelines or composed policies | `Decision::join` is commutative, associative, and idempotent | `join_exhaustive_table_and_laws` (exhaustive, 9/9 and 27/27), `prove_lattice_commutativity_and_idempotence`, `prove_lattice_associativity` (same 9–27 combinations) |
| LL-04 | Opaque denials that prevent auditability or deterministic policy refinement | Every non-`Allow` rule emits a structured `Violation { rule_id, decision, reason }` preserved across `Evaluation::combine` | `deny_dominates_require_approval_and_allow` |
