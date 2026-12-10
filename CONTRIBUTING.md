# Contributing to latticelatch

Every pull request must preserve `#![no_std]`, `#![forbid(unsafe_code)]`, zero production
panics (`unwrap`/`expect`/`panic` denied), MSRV `1.88`, and pass all local gates:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
cargo deny check
cargo +nightly miri test --lib
cargo kani
```

Contributions are dual-licensed under `MIT OR Apache-2.0`.
