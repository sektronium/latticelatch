# latticelatch v0.1.0 — Lightweight Threat Model

| ID | Threat & Attack Surface | Control | Verification |
| --- | --- | --- | --- |
| LL-01 | Policy relaxation when composing multiple rule sets (`Allow` overriding `Deny` or `RequireApproval`) | `Decision::meet` implements a bounded total-order lattice (`Allow < RequireApproval < Deny`) where `Deny` is absorbing | `prove_lattice_identity_absorption_and_monotonicity`, `deny_dominates_require_approval_and_allow` |
| LL-02 | Fail-open on empty or misconfigured policy sets (0 rules evaluated -> implicit allow) | `Evaluation::from_outcomes` defaults empty iterators to `Decision::Deny` with synthetic violation `lattice.empty_policy_set` | `empty_policy_set_is_fail_closed_deny` |
| LL-03 | Order-dependent evaluation results across pipelines or composed policies | `Decision::meet` is commutative, associative, and idempotent | `prove_lattice_commutativity_and_idempotence`, `prove_lattice_associativity` |
| LL-04 | Opaque denials that prevent auditability or deterministic policy refinement | Every non-`Allow` rule emits a structured `Violation { rule_id, decision, reason }` preserved across `Evaluation::combine` | `deny_dominates_require_approval_and_allow` |
