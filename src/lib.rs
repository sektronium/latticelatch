//! # latticelatch
//!
//! Fail-closed, monotonic policy lattice evaluator with structured diagnostics —
//! `#![no_std]` (`alloc`), zero external dependencies, `#![forbid(unsafe_code)]`,
//! and Kani-verified lattice laws.
//!
//! ## Algebraic guarantee
//!
//! [`Decision`] forms a bounded total-order lattice:
//!
//! `Allow < RequireApproval < Deny`
//!
//! Composing any two decisions with [`Decision::meet`] is commutative, associative,
//! idempotent, has [`Decision::Allow`] as identity, [`Decision::Deny`] as absorbing
//! element, and is **monotonic** (`a.meet(b) >= a` and `a.meet(b) >= b`): combining
//! policies can **never** relax a restriction.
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
    /// Monotonic lattice meet (most-restrictive composition).
    ///
    /// Combining two decisions never relaxes a restriction:
    /// - `Allow.meet(x) == x`
    /// - `Deny.meet(x) == Deny`
    #[inline]
    #[must_use]
    pub const fn meet(self, other: Self) -> Self {
        if (self as u8) >= (other as u8) {
            self
        } else {
            other
        }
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
            decision = decision.meet(outcome.decision);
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
    /// The resulting decision is `self.decision.meet(other.decision)` and all
    /// violations from both evaluations are preserved.
    #[must_use]
    pub fn combine(mut self, mut other: Self) -> Self {
        self.decision = self.decision.meet(other.decision);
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
        assert_eq!(a.meet(b), b.meet(a));
        assert_eq!(a.meet(a), a);
    }

    #[kani::proof]
    fn prove_lattice_associativity() {
        let a = any_decision();
        let b = any_decision();
        let c = any_decision();
        assert_eq!(a.meet(b).meet(c), a.meet(b.meet(c)));
    }

    #[kani::proof]
    fn prove_lattice_identity_absorption_and_monotonicity() {
        let a = any_decision();
        let b = any_decision();
        // Identity (Allow)
        assert_eq!(a.meet(Decision::Allow), a);
        // Absorption (Deny)
        assert_eq!(a.meet(Decision::Deny), Decision::Deny);
        // Monotonicity (fail-closed: never relaxes a restriction)
        let m = a.meet(b);
        assert!(m >= a);
        assert!(m >= b);
    }
}
