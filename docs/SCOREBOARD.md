# latticelatch v0.1.0 — Verification Scoreboard

Measured on `2026-12-10` (WSL2 Linux, Rust `1.100.0`, `Kani 0.68.0` / `CBMC 6.11.0`).

## 1. Symbolic Model Checking (`cargo kani`)

| Harness | Properties proved | CBMC assertions | Result |
| --- | --- | ---: | --- |
| `kani_proofs::prove_lattice_commutativity_and_idempotence` | `a.meet(b) == b.meet(a)` and `a.meet(a) == a` | `0` of `18` failed | **VERIFIED** |
| `kani_proofs::prove_lattice_associativity` | `(a.meet(b)).meet(c) == a.meet(b.meet(c))` | `0` of `17` failed | **VERIFIED** |
| `kani_proofs::prove_lattice_identity_absorption_and_monotonicity` | Identity (`Allow`), absorption (`Deny`), monotonicity (`m >= a && m >= b`) | `0` of `48` failed | **VERIFIED** |

## 2. Static, Memory & Supply-Chain Gates

- **Unit + doctests (`cargo test`):** `5/5` passed.
- **Miri (`cargo +nightly miri test --lib`):** `4/4` passed (`0.44s`; zero UB).
- **Supply-chain (`cargo deny check`):** `advisories ok, bans ok, licenses ok, sources ok` (`0` external deps).
- **Linting:** `#![no_std]`, `#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`, `clippy::{unwrap_used, expect_used, panic} = "deny"`.
