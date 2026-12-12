//! # latticelatch
//!
//! Fail-closed, monotonic policy lattice evaluator with structured diagnostics —
//! `#![no_std]` (`alloc`), zero external dependencies, and `#![forbid(unsafe_code)]`.
//!
//! The join laws below are covered by exhaustive enumeration in the test suite
//! (all 9/9 pairs and 27/27 triples of the 3-value [`Decision`] enum). Three
//! optional Kani harnesses (`cargo kani`) check the same properties symbolically
//! over those same 9–27 combinations; they add no coverage beyond the
//! exhaustive tests and are not, on their own, a broader formal verification
//! of this crate.
//!
//! ## Algebraic guarantee
//!
//! [`Decision`] forms a bounded total-order lattice:
//!
//! `Allow < RequireApproval < Deny`
//!
//! Composing any two decisions with [`Decision::join`] (the supremum, i.e. the
//! maximum under the order above) is commutative, associative, idempotent, has
//! [`Decision::Allow`] as identity, [`Decision::Deny`] as absorbing element, and
//! is **monotonic** (`a.join(b) >= a` and `a.join(b) >= b`): combining policies
//! can **never** relax a restriction.
//!
//! ## Quickstart
//!
//! ```rust
//! use latticelatch::{Decision, Evaluation, RuleOutcome};
//!
//! let eval = Evaluation::from_outcomes([
//!     RuleOutcome::allow("net.public_ip"),
//!     RuleOutcome::require_approval("tool.write_file", "writes to workspace"),
//!     RuleOutcome::deny("net.metadata_imds", "169.254.169.254 is forbidden"),
//! ]);
//!
//! assert_eq!(eval.decision(), Decision::Deny);
//! assert!(!eval.is_allowed());
//! assert_eq!(eval.violations().len(), 2);
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// A fail-closed policy decision ordered from least to most restrictive.
///
/// The lattice order is `Allow < RequireApproval < Deny`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Decision {
    /// Action is permitted by the evaluated rule or policy set.
    Allow = 0,
    /// Action requires explicit human or out-of-band approval before execution.
    RequireApproval = 1,
    /// Action is unconditionally blocked (absorbing element).
    Deny = 2,
}

impl Decision {
    /// Monotonic lattice join (supremum; most-restrictive composition).
    ///
    /// Under the order `Allow < RequireApproval < Deny`, the join of two
    /// decisions is the greater (more restrictive) of the two, so combining
    /// decisions never relaxes a restriction:
    /// - `Allow.join(x) == x` (`Allow` is the identity element)
    /// - `Deny.join(x) == Deny` (`Deny` is the absorbing element)
    #[inline]
    #[must_use]
    pub const fn join(self, other: Self) -> Self {
        if (self as u8) >= (other as u8) {
            self
        } else {
            other
        }
    }

    /// Deprecated alias for [`Decision::join`].
    ///
    /// This operation returns the greater of the two decisions under
    /// `Allow < RequireApproval < Deny`, which is the lattice join
    /// (supremum), not the meet (infimum); it was renamed accordingly
    /// (LAT-01). Kept only for source compatibility with `0.1.0` callers.
    #[inline]
    #[must_use]
    #[deprecated(
        since = "0.1.1",
        note = "this computes the lattice join (supremum/maximum), not the meet; use `join` instead"
    )]
    pub const fn meet(self, other: Self) -> Self {
        self.join(other)
    }

    /// Returns `true` iff the decision is [`Decision::Allow`].
    #[inline]
    #[must_use]
    pub const fn is_allowed(self) -> bool {
        matches!(self, Self::Allow)
    }

    /// Returns `true` iff the decision is [`Decision::Deny`].
    #[inline]
    #[must_use]
    pub const fn is_denied(self) -> bool {
        matches!(self, Self::Deny)
    }
}

impl fmt::Display for Decision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Allow => f.write_str("ALLOW"),
            Self::RequireApproval => f.write_str("REQUIRE_APPROVAL"),
            Self::Deny => f.write_str("DENY"),
        }
    }
}

/// Structured diagnostic emitted when a rule does not return [`Decision::Allow`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// Stable identifier of the rule that triggered this diagnostic.
    pub rule_id: String,
    /// Restrictive decision emitted by the rule (`RequireApproval` or `Deny`).
    pub decision: Decision,
    /// Human- and machine-readable explanation for audit trails or policy synthesis feedback.
    pub reason: String,
}

/// Outcome of evaluating a single policy rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleOutcome {
    /// Stable identifier of the evaluated rule.
    pub rule_id: String,
    /// Decision produced by the rule.
    pub decision: Decision,
    /// Optional reason (populated for non-`Allow` outcomes).
    pub reason: Option<String>,
}

impl RuleOutcome {
    /// Constructs an [`Decision::Allow`] outcome for `rule_id`.
    #[must_use]
    pub fn allow(rule_id: impl Into<String>) -> Self {
        Self {
            rule_id: rule_id.into(),
            decision: Decision::Allow,
            reason: None,
        }
    }

    /// Constructs a [`Decision::RequireApproval`] outcome with a structured reason.
    #[must_use]
    pub fn require_approval(rule_id: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            rule_id: rule_id.into(),
            decision: Decision::RequireApproval,
            reason: Some(reason.into()),
        }
    }

    /// Constructs a [`Decision::Deny`] outcome with a structured reason.
    #[must_use]
    pub fn deny(rule_id: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            rule_id: rule_id.into(),
            decision: Decision::Deny,
            reason: Some(reason.into()),
        }
    }
}

/// Aggregated result of evaluating one or more policy rules in the lattice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluation {
    decision: Decision,
    evaluated_rules: usize,
    violations: Vec<Violation>,
}

impl Evaluation {
    /// Evaluates an iterator of [`RuleOutcome`]s fail-closed.
    ///
    /// If the iterator is empty (no rules evaluated), the result defaults to
    /// [`Decision::Deny`] with a synthetic `lattice.empty_policy_set` violation.
    #[must_use]
    pub fn from_outcomes<I>(outcomes: I) -> Self
    where
        I: IntoIterator<Item = RuleOutcome>,
    {
        let mut decision = Decision::Allow;
        let mut evaluated_rules: usize = 0;
        let mut violations = Vec::new();

        for outcome in outcomes {
            evaluated_rules = evaluated_rules.saturating_add(1);
            decision = decision.join(outcome.decision);
            if !outcome.decision.is_allowed() {
                violations.push(Violation {
                    rule_id: outcome.rule_id,
                    decision: outcome.decision,
                    reason: outcome.reason.unwrap_or_default(),
                });
            }
        }

        if evaluated_rules == 0 {
            return Self {
                decision: Decision::Deny,
                evaluated_rules: 0,
                violations: alloc::vec![Violation {
                    rule_id: String::from("lattice.empty_policy_set"),
                    decision: Decision::Deny,
                    reason: String::from("fail-closed: no policy rules were evaluated"),
                }],
            };
        }

        Self {
            decision,
            evaluated_rules,
            violations,
        }
    }

    /// Composes two [`Evaluation`]s monotonically in the policy lattice.
    ///
    /// The resulting decision is `self.decision.join(other.decision)` and all
    /// violations from both evaluations are preserved.
    #[must_use]
    pub fn combine(mut self, mut other: Self) -> Self {
        self.decision = self.decision.join(other.decision);
        self.evaluated_rules = self.evaluated_rules.saturating_add(other.evaluated_rules);
        self.violations.append(&mut other.violations);
        self
    }

    /// Returns the final lattice [`Decision`].
    #[inline]
    #[must_use]
    pub const fn decision(&self) -> Decision {
        self.decision
    }

    /// Returns `true` iff the aggregated decision is [`Decision::Allow`].
    #[inline]
    #[must_use]
    pub const fn is_allowed(&self) -> bool {
        self.decision.is_allowed()
    }

    /// Returns the number of rules evaluated.
    #[inline]
    #[must_use]
    pub const fn evaluated_rules(&self) -> usize {
        self.evaluated_rules
    }

    /// Returns all non-`Allow` diagnostics recorded during evaluation.
    #[inline]
    #[must_use]
    pub fn violations(&self) -> &[Violation] {
        &self.violations
    }
}

// ---------------------------------------------------------------------------
// LAT-02: approval flow. `RequireApproval` is connected to an explicit
// approval hook: the evaluation only becomes `Allow` with a recorded
// affirmative answer; a negative answer, no answer, or no hook at all is
// `Deny` (fail-closed). MCP elicitation is NOT implemented here — this
// crate has no protocol surface; an integrator can implement
// [`ApprovalHook`] over elicitation, a CLI prompt, or any out-of-band
// channel and keep the same fail-closed resolution.
// ---------------------------------------------------------------------------

/// A request for approval generated by a [`Decision::RequireApproval`]
/// evaluation, carrying every violation that triggered it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRequest {
    /// Violations (rule id, decision, reason) behind the request.
    pub violations: Vec<Violation>,
    /// Number of rules evaluated to reach `RequireApproval`.
    pub evaluated_rules: usize,
}

/// The answer an [`ApprovalHook`] returns for an [`ApprovalRequest`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalResponse {
    /// Affirmative answer; `approver` identifies who/what approved and is
    /// kept in the [`ApprovalRecord`] for audit.
    Approved {
        /// Identity of the approver (person, role, or system), as
        /// reported by the hook. Empty is treated as no answer.
        approver: String,
    },
    /// Explicit negative answer.
    Denied,
    /// No answer (timeout, channel unavailable, prompt dismissed).
    NoResponse,
}

/// Integrator-supplied approval channel (LAT-02). Implementations may ask
/// a human (CLI prompt, UI), call an out-of-band service, or — in an MCP
/// host that supports it — send an elicitation request. Returning
/// [`ApprovalResponse::NoResponse`] on any failure keeps resolution
/// fail-closed.
pub trait ApprovalHook {
    /// Ask for approval of `request` and return the answer.
    fn request_approval(&self, request: &ApprovalRequest) -> ApprovalResponse;
}

/// Record of an affirmative approval, kept with the resolved decision so
/// an `Allow` that came from approval is distinguishable from a plain
/// `Allow` in audit trails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRecord {
    /// Approver identity reported by the hook.
    pub approver: String,
    /// Violations that were approved over.
    pub violations: Vec<Violation>,
}

/// Final decision after resolving `RequireApproval` through a hook
/// (LAT-02). `decision` is only ever `Allow` or `Deny`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedDecision {
    decision: Decision,
    approval: Option<ApprovalRecord>,
}

impl ResolvedDecision {
    /// The final decision (`Allow` or `Deny`, never `RequireApproval`).
    #[inline]
    #[must_use]
    pub const fn decision(&self) -> Decision {
        self.decision
    }

    /// Returns `true` iff the final decision is [`Decision::Allow`].
    #[inline]
    #[must_use]
    pub const fn is_allowed(&self) -> bool {
        self.decision.is_allowed()
    }

    /// The approval record, present only when `RequireApproval` was
    /// resolved to `Allow` by a recorded affirmative answer.
    #[inline]
    #[must_use]
    pub fn approval(&self) -> Option<&ApprovalRecord> {
        self.approval.as_ref()
    }
}

impl Evaluation {
    /// Resolve this evaluation to a final `Allow`/`Deny` (LAT-02).
    ///
    /// - `Allow` stays `Allow` and `Deny` stays `Deny`; the hook is not
    ///   consulted in either case (approval can never override a `Deny`).
    /// - `RequireApproval` generates an [`ApprovalRequest`] to `hook` and
    ///   becomes `Allow` only on [`ApprovalResponse::Approved`] with a
    ///   non-empty approver, recorded in [`ResolvedDecision::approval`].
    ///   [`ApprovalResponse::Denied`], [`ApprovalResponse::NoResponse`]
    ///   and an empty approver all resolve to `Deny` (fail-closed).
    #[must_use]
    pub fn resolve_with_approval<H: ApprovalHook + ?Sized>(&self, hook: &H) -> ResolvedDecision {
        match self.decision {
            Decision::Allow => ResolvedDecision {
                decision: Decision::Allow,
                approval: None,
            },
            Decision::Deny => ResolvedDecision {
                decision: Decision::Deny,
                approval: None,
            },
            Decision::RequireApproval => {
                let request = ApprovalRequest {
                    violations: self.violations.clone(),
                    evaluated_rules: self.evaluated_rules,
                };
                match hook.request_approval(&request) {
                    ApprovalResponse::Approved { approver } if !approver.trim().is_empty() => {
                        ResolvedDecision {
                            decision: Decision::Allow,
                            approval: Some(ApprovalRecord {
                                approver,
                                violations: self.violations.clone(),
                            }),
                        }
                    }
                    _ => ResolvedDecision {
                        decision: Decision::Deny,
                        approval: None,
                    },
                }
            }
        }
    }

    /// Resolve with no approval channel available (LAT-02): `Allow`
    /// stays `Allow`, everything else is `Deny` (fail-closed).
    #[must_use]
    pub fn resolve_without_approval(&self) -> ResolvedDecision {
        struct NoHook;
        impl ApprovalHook for NoHook {
            fn request_approval(&self, _request: &ApprovalRequest) -> ApprovalResponse {
                ApprovalResponse::NoResponse
            }
        }
        self.resolve_with_approval(&NoHook)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn empty_policy_set_is_fail_closed_deny() {
        let eval = Evaluation::from_outcomes(core::iter::empty());
        assert_eq!(eval.decision(), Decision::Deny);
        assert!(!eval.is_allowed());
        assert_eq!(eval.evaluated_rules(), 0);
        assert_eq!(eval.violations().len(), 1);
        assert_eq!(eval.violations()[0].rule_id, "lattice.empty_policy_set");
    }

    #[test]
    fn all_allow_yields_allow_with_no_violations() {
        let eval = Evaluation::from_outcomes([
            RuleOutcome::allow("net.public_only"),
            RuleOutcome::allow("json.strict_rfc8259"),
        ]);
        assert_eq!(eval.decision(), Decision::Allow);
        assert!(eval.is_allowed());
        assert_eq!(eval.evaluated_rules(), 2);
        assert!(eval.violations().is_empty());
    }

    #[test]
    fn deny_dominates_require_approval_and_allow() {
        let a = Evaluation::from_outcomes([
            RuleOutcome::allow("r1"),
            RuleOutcome::require_approval("r2", "needs review"),
        ]);
        assert_eq!(a.decision(), Decision::RequireApproval);

        let b = Evaluation::from_outcomes([RuleOutcome::deny("r3", "blocked")]);
        let combined = a.combine(b);
        assert_eq!(combined.decision(), Decision::Deny);
        assert_eq!(combined.evaluated_rules(), 3);
        assert_eq!(combined.violations().len(), 2);
    }

    /// LAT-01 acceptance: `join` is the supremum (maximum) under
    /// `Allow < RequireApproval < Deny`, checked exhaustively over the
    /// whole 3-value enum — the same 9–27 combinations the 3 Kani
    /// harnesses cover symbolically. Denominators are asserted, not
    /// assumed.
    #[test]
    #[allow(deprecated)] // exercises the deprecated `meet` alias on purpose
    fn join_exhaustive_table_and_laws() {
        use Decision::{Allow, Deny, RequireApproval};
        let all = [Allow, RequireApproval, Deny];
        // Full 3x3 table, identical to the pre-rename operation.
        let table = [
            [Allow, RequireApproval, Deny],
            [RequireApproval, RequireApproval, Deny],
            [Deny, Deny, Deny],
        ];
        let (mut pairs, mut assoc, mut alias) = (0usize, 0usize, 0usize);
        for (i, &a) in all.iter().enumerate() {
            // Idempotence (3/3), identity (3/3), absorbing element (3/3).
            assert_eq!(a.join(a), a);
            assert_eq!(a.join(Allow), a);
            assert_eq!(a.join(Deny), Deny);
            for (j, &b) in all.iter().enumerate() {
                assert_eq!(a.join(b), table[i][j]);
                assert_eq!(a.join(b), core::cmp::max(a, b));
                assert_eq!(a.join(b), b.join(a)); // commutativity
                assert!(a.join(b) >= a && a.join(b) >= b); // monotonicity
                assert_eq!(a.meet(b), a.join(b)); // deprecated alias, same table
                pairs += 1;
                alias += 1;
                for &c in &all {
                    assert_eq!(a.join(b).join(c), a.join(b.join(c)));
                    assoc += 1;
                }
            }
        }
        assert_eq!(pairs, 9);
        assert_eq!(assoc, 27);
        assert_eq!(alias, 9);

        // Controls: empty outcome list stays fail-closed Deny, and Deny
        // absorbs any combined evaluation (3/3).
        let empty = Evaluation::from_outcomes(core::iter::empty());
        assert_eq!(empty.decision(), Deny);
        for &d in &all {
            let other = Evaluation::from_outcomes([RuleOutcome {
                rule_id: String::from("r"),
                decision: d,
                reason: None,
            }]);
            let deny = Evaluation::from_outcomes([RuleOutcome::deny("r.deny", "blocked")]);
            assert_eq!(deny.combine(other).decision(), Deny);
        }
        let allow = Evaluation::from_outcomes([RuleOutcome::allow("r.allow")]);
        assert_eq!(empty.combine(allow).decision(), Deny);
    }

    #[test]
    fn lat02_require_approval_resolves_only_with_recorded_affirmative() {
        use core::cell::Cell;
        struct Hook {
            answer: ApprovalResponse,
            calls: Cell<usize>,
        }
        impl ApprovalHook for Hook {
            fn request_approval(&self, request: &ApprovalRequest) -> ApprovalResponse {
                self.calls.set(self.calls.get() + 1);
                assert_eq!(request.violations.len(), 1);
                assert_eq!(request.violations[0].rule_id, "tool.write_file");
                self.answer.clone()
            }
        }
        let eval = Evaluation::from_outcomes([
            RuleOutcome::allow("net.public_ip"),
            RuleOutcome::require_approval("tool.write_file", "writes to workspace"),
        ]);
        assert_eq!(eval.decision(), Decision::RequireApproval);

        // Affirmative -> Allow with the approval recorded.
        let hook = Hook {
            answer: ApprovalResponse::Approved {
                approver: String::from("operator:joao"),
            },
            calls: Cell::new(0),
        };
        let resolved = eval.resolve_with_approval(&hook);
        assert_eq!(hook.calls.get(), 1);
        assert_eq!(resolved.decision(), Decision::Allow);
        assert!(resolved.is_allowed());
        let record = resolved.approval().unwrap();
        assert_eq!(record.approver, "operator:joao");
        assert_eq!(record.violations.len(), 1);

        // Negative, no response, empty approver, and no hook -> Deny.
        for answer in [
            ApprovalResponse::Denied,
            ApprovalResponse::NoResponse,
            ApprovalResponse::Approved {
                approver: String::from("  "),
            },
        ] {
            let hook = Hook {
                answer,
                calls: Cell::new(0),
            };
            let resolved = eval.resolve_with_approval(&hook);
            assert_eq!(resolved.decision(), Decision::Deny);
            assert!(resolved.approval().is_none());
        }
        assert_eq!(eval.resolve_without_approval().decision(), Decision::Deny);

        // Controls: plain Allow never consults the hook; Deny cannot be
        // approved over (hook not consulted, stays Deny).
        let allow = Evaluation::from_outcomes([RuleOutcome::allow("r1")]);
        let deny = Evaluation::from_outcomes([
            RuleOutcome::require_approval("r2", "review"),
            RuleOutcome::deny("r3", "blocked"),
        ]);
        let hook = Hook {
            answer: ApprovalResponse::Approved {
                approver: String::from("operator:joao"),
            },
            calls: Cell::new(0),
        };
        let resolved = allow.resolve_with_approval(&hook);
        assert_eq!(resolved.decision(), Decision::Allow);
        assert!(resolved.approval().is_none());
        let resolved = deny.resolve_with_approval(&hook);
        assert_eq!(resolved.decision(), Decision::Deny);
        assert_eq!(hook.calls.get(), 0);
    }

    #[test]
    fn display_formatting() {
        assert_eq!(alloc::format!("{}", Decision::Allow), "ALLOW");
        assert_eq!(
            alloc::format!("{}", Decision::RequireApproval),
            "REQUIRE_APPROVAL"
        );
        assert_eq!(alloc::format!("{}", Decision::Deny), "DENY");
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::Decision;

    fn any_decision() -> Decision {
        match kani::any::<u8>() {
            0 => Decision::Allow,
            1 => Decision::RequireApproval,
            _ => Decision::Deny,
        }
    }

    #[kani::proof]
    fn prove_lattice_commutativity_and_idempotence() {
        let a = any_decision();
        let b = any_decision();
        assert_eq!(a.join(b), b.join(a));
        assert_eq!(a.join(a), a);
    }

    #[kani::proof]
    fn prove_lattice_associativity() {
        let a = any_decision();
        let b = any_decision();
        let c = any_decision();
        assert_eq!(a.join(b).join(c), a.join(b.join(c)));
    }

    #[kani::proof]
    fn prove_lattice_identity_absorbing_element_and_monotonicity() {
        let a = any_decision();
        let b = any_decision();
        // Identity (Allow)
        assert_eq!(a.join(Decision::Allow), a);
        // Absorbing element (Deny) — not the lattice absorption law,
        // which would require a meet operation this crate does not expose.
        assert_eq!(a.join(Decision::Deny), Decision::Deny);
        // Monotonicity (fail-closed: never relaxes a restriction)
        let m = a.join(b);
        assert!(m >= a);
        assert!(m >= b);
    }
}
