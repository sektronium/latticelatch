# latticelatch

[![CI](https://github.com/sektronium/latticelatch/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sektronium/latticelatch/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/latticelatch.svg)](https://crates.io/crates/latticelatch)
[![docs.rs](https://docs.rs/latticelatch/badge.svg)](https://docs.rs/latticelatch)
[![Release v0.1.0](https://img.shields.io/github/v/release/sektronium/latticelatch?label=release)](https://github.com/sektronium/latticelatch/releases/tag/v0.1.0)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![MSRV: Rust 1.88](https://img.shields.io/badge/MSRV-Rust%201.88-orange.svg)](Cargo.toml)
[![no_std](https://img.shields.io/badge/no__std-alloc-informational.svg)](src/lib.rs)
[![Unsafe: Forbidden](https://img.shields.io/badge/unsafe-forbid-brightgreen.svg)](src/lib.rs)

**Fail-closed, monotonic policy lattice evaluator with structured diagnostics for Rust — `#![no_std]` (`alloc`), zero external dependencies, and `#![forbid(unsafe_code)]`.** Composition is the lattice **join** (supremum/maximum under `Allow < RequireApproval < Deny`), covered by exhaustive tests over all 9/9 pairs and 27/27 triples of the 3-value `Decision` enum; 3 optional Kani harnesses check the same 9–27 combinations symbolically and add no coverage beyond that enumeration.

Composition is `Decision::join`; `Decision::meet` remains only as a `#[deprecated]` alias with identical behaviour (it always computed the join/supremum, never the meet) and should not be used in new code.

Part of the `latch` infrastructure-first primitive family alongside [`netlatch`](https://github.com/sektronium/netlatch) and [`jsonlatch`](https://github.com/sektronium/jsonlatch). Designed for runtime policy gates, CI/CD verification, and deterministic feedback loops in automated policy synthesis.

---

## Verification scoreboard (`2026-12-10`)
> **Sandbox divergence (2026-12-11, unpublished).** This tree carries local
> sandbox corrections that are **not** in the published `v0.1.0` crates.io
> release and have not been committed, pushed, or published; the commit each
> published `0.1.0` artifact was built from is not recorded in this repo.
> Sandbox change: `meet` renamed to `join` with `meet` as a deprecated alias; the published `0.1.0` exposes only `meet`. Kani/Miri/`cargo-deny` figures below are historical local runs
> (2026-12-10), not CI gates proven on a runner; any CI job prepared for
> them is likewise not proven on a runner.


| Layer | Evidence & Command | Measured Result |
| --- | --- | --- |
| **Exhaustive enumeration (join laws)** | `cargo test` (`join_exhaustive_table_and_laws`: 3×3 table = max 9/9, associativity 27/27, commutativity/monotonicity 9/9, idempotence/identity/absorbing-`Deny` 3/3) | **9/9 pairs, 27/27 triples** |
| **Symbolic model checking (same join laws)** | `cargo kani` — 3 harnesses over the same 9–27 combinations of the 3-value enum; no coverage beyond the exhaustive tests above | Historical local run: **3/3 VERIFIED** on 2026-12-10 (`0/48`, `0/17`, `0/18` CBMC checks failed); not a CI gate proven on a runner |
| **Unit & doctests** | `cargo test` | **6/6 passed** (`5` unit + `1` doctest) |
| **Memory / UB** | `cargo +nightly miri test --lib` | Historical local run: **4/4 passed** (`0.44s`; zero UB); not CI-proven on a runner |
| **Compiler & lint discipline** | `cargo clippy --all-targets -- -D warnings` & `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | `#![no_std]`, `#![forbid(unsafe_code)]`, `unwrap`/`expect`/`panic` denied, `0` warnings |
| **Supply-chain audit** | `cargo deny check` | Historical local run: `advisories ok, bans ok, licenses ok, sources ok` (`0` external deps); not a CI gate proven on a runner |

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
| [`docs/SCOREBOARD.md`](docs/SCOREBOARD.md) | Exhaustive join-law tests, Kani/CBMC harnesses (same 9–27 combinations), Miri, and verification commands |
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
