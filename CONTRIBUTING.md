# Contributing

Knowx is at the repository foundation stage. Check the [v0.1 roadmap](roadmap/v0.1.md) before proposing MVP work, and keep changes focused on verified requirements. Follow [AGENTS.md](AGENTS.md) for engineering and repository conventions.

Use stable Rust and run these checks before submitting a change:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build
```

Include focused tests for behavior, regressions, and security-sensitive changes. Keep generated files, local configuration, and credentials out of commits. Update relevant documentation when behavior or public interfaces change. Use Conventional Commits for commit subjects and explain compatibility or migration effects when applicable.
