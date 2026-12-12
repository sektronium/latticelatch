# latticelatch v0.1.0 — Verification Scoreboard

Measured on `2026-12-10` (WSL2 Linux, Rust `1.100.0`, `Kani 0.68.0` / `CBMC 6.11.0`),
except where noted. Calibration (LAT-01): `Decision` has 3 values, so the join
laws span only 9 pairs / 27 triples. The exhaustive unit test
`join_exhaustive_table_and_laws` covers all of them (table = max 9/9,
associativity 27/27); the 3 Kani harnesses below check the same 9–27
combinations symbolically and add no coverage beyond that enumeration. They
are not a broader formal verification of this crate. (The operation was
renamed `meet` → `join` after this measurement — it always computed the
supremum/maximum; `meet` remains only as a deprecated alias. Harness names
below are the current ones; the measured CBMC counts are unchanged because
the semantics did not change.)

## 1. Symbolic Model Checking (`cargo kani`)

| Harness | Properties proved | CBMC assertions | Result |
| --- | --- | ---: | --- |
| `kani_proofs::prove_lattice_commutativity_and_idempotence` | `a.join(b) == b.join(a)` and `a.join(a) == a` | `0` of `18` failed | **VERIFIED** |
| `kani_proofs::prove_lattice_associativity` | `(a.join(b)).join(c) == a.join(b.join(c))` | `0` of `17` failed | **VERIFIED** |
| `kani_proofs::prove_lattice_identity_absorbing_element_and_monotonicity` | Identity element (`Allow`), absorbing element (`Deny` — not the lattice absorption law, which needs a meet this crate does not expose), monotonicity (`m >= a && m >= b`) | `0` of `48` failed | **VERIFIED** |

## 2. Static, Memory & Supply-Chain Gates

- **Unit + doctests (`cargo test`):** `5/5` passed at measurement time; `6/6` after the LAT-01 exhaustive join test was added.
- **Miri (`cargo +nightly miri test --lib`):** `4/4` passed (`0.44s`; zero UB).
- **Supply-chain (`cargo deny check`):** `advisories ok, bans ok, licenses ok, sources ok` (`0` external deps).
- **Linting:** `#![no_std]`, `#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`, `clippy::{unwrap_used, expect_used, panic} = "deny"`.
