# latticelatch

[![CI](https://github.com/sektronium/latticelatch/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sektronium/latticelatch/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/latticelatch.svg)](https://crates.io/crates/latticelatch)
[![docs.rs](https://docs.rs/latticelatch/badge.svg)](https://docs.rs/latticelatch)
[![Release v0.1.0](https://img.shields.io/github/v/release/sektronium/latticelatch?label=release)](https://github.com/sektronium/latticelatch/releases/tag/v0.1.0)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![MSRV: Rust 1.88](https://img.shields.io/badge/MSRV-Rust%201.88-orange.svg)](Cargo.toml)
[![no_std](https://img.shields.io/badge/no__std-alloc-informational.svg)](src/lib.rs)
[![Unsafe: Forbidden](https://img.shields.io/badge/unsafe-forbid-brightgreen.svg)](src/lib.rs)

**Fail-closed, monotonic policy lattice evaluator with structured diagnostics for Rust — `#![no_std]` (`alloc`), zero external dependencies, `#![forbid(unsafe_code)]`, and Kani-verified lattice laws.**

Part of the `latch` infrastructure-first primitive family alongside [`netlatch`](https://github.com/sektronium/netlatch) and [`jsonlatch`](https://github.com/sektronium/jsonlatch). Designed for runtime policy gates, CI/CD verification, and deterministic feedback loops in automated policy synthesis.

---

## Verification scoreboard (`2026-12-10`)

| Layer | Evidence & Command | Measured Result |
| --- | --- | --- |
| **Symbolic model checking (Lattice laws)** | `cargo kani` (commutativity, idempotence, associativity, identity, absorption, monotonicity) | **3/3 VERIFIED** (`0/48`, `0/17`, `0/18` CBMC checks failed) |
| **Unit & doctests** | `cargo test` | **5/5 passed** (`4` unit + `1` doctest) |
| **Memory / UB** | `cargo +nightly miri test --lib` | **4/4 passed** (`0.44s`; zero UB) |
| **Compiler & lint discipline** | `cargo clippy --all-targets -- -D warnings` & `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | `#![no_std]`, `#![forbid(unsafe_code)]`, `unwrap`/`expect`/`panic` denied, `0` warnings |
| **Supply-chain audit** | `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` (`0` external deps) |

---

## Quickstart

```toml
[dependencies]
latticelatch = "0.1.0"
```

```rust
use latticelatch::{Decision, Evaluation, RuleOutcome};

let eval = Evaluation::from_outcomes([
    RuleOutcome::allow("net.public_only"),
    RuleOutcome::require_approval("tool.write_file", "writes to workspace"),
    RuleOutcome::deny("net.metadata_imds", "169.254.169.254 is forbidden"),
]);

assert_eq!(eval.decision(), Decision::Deny);
assert!(!eval.is_allowed());
assert_eq!(eval.violations().len(), 2);
```

---

## Documentation map

| Document | Contents |
| --- | --- |
| [`docs/THREAT_MODEL.md`](docs/THREAT_MODEL.md) | Threat mapping (policy relaxation, empty-policy fail-open, silent drops) |
| [`docs/SCOREBOARD.md`](docs/SCOREBOARD.md) | Kani/CBMC lattice proofs, Miri, and verification commands |
| [`docs/LIMITS.md`](docs/LIMITS.md) | Explicit technical limits, non-goals, and trade-offs |
| [`ROADMAP.md`](ROADMAP.md) | Path from `v0.1.0` to `v1.0.0` SemVer freeze |
| [`CHANGELOG.md`](CHANGELOG.md) | Release history |
| [`SECURITY.md`](SECURITY.md) | Vulnerability disclosure policy |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Contributor workflow and local verification gates |
| [`NOTICE`](NOTICE) | Attribution notice |


---

<!-- ECOSYSTEM:START -->
## Ecosystem

| Component | Role | Crate / Artifact |
| --- | --- | --- |
| [`netlatch`](https://github.com/sektronium/netlatch) | SSRF defense, DNS pinning & `#![no_std]` IP/CIDR classification | [`netlatch`](https://crates.io/crates/netlatch) · [`netlatch-ip`](https://crates.io/crates/netlatch-ip) (`v0.1.0`) |
| [`jsonlatch`](https://github.com/sektronium/jsonlatch) | Strict RFC 8259 parser, zero-DOM SWAR `JsonTape` & RFC 8785 JCS | [`jsonlatch`](https://crates.io/crates/jsonlatch) (`v0.1.0`) |
| [`latticelatch`](https://github.com/sektronium/latticelatch) | Fail-closed monotonic policy lattice (`Allow < RequireApproval < Deny`) | [`latticelatch`](https://crates.io/crates/latticelatch) (`v0.1.0`) |
| [`selektron`](https://github.com/sektronium/selektron) | Policy engine, MCP governance & verification orchestrator | [GitHub Releases](https://github.com/sektronium/selektron/releases) (`v0.1.0`) |
<!-- ECOSYSTEM:END -->
---

## License & attribution

Dual-licensed under either of **MIT** ([`LICENSE-MIT`](LICENSE-MIT)) or **Apache-2.0** ([`LICENSE-APACHE`](LICENSE-APACHE)), at your option. Copyright (c) 2026 João Víctor Oliveira Santos (`sektronium`).
