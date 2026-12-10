# Contributing

Check the [v0.1 roadmap](roadmap/v0.1.md) before proposing MVP work, and keep changes focused on verified requirements. Follow [AGENTS.md](AGENTS.md) for engineering and repository conventions.

Use stable Rust and run these checks before submitting a change.

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build
```

Include focused tests for behavior, regressions, and security-sensitive changes. Keep generated files, local configuration, and credentials out of commits. Update relevant documentation when behavior or public interfaces change. Use Conventional Commits for commit subjects and explain compatibility or migration effects when applicable.

Database integration tests are ignored by default. Run them only against a disposable PostgreSQL database that you control.

```sh
export KNOWX_TEST_DATABASE_URL='postgresql://USER:PASSWORD@HOST:5432/TEST_DB?sslmode=require'
# Optional : use a separate transaction pooler URL for server processes.
export KNOWX_TEST_RUNTIME_URL='postgresql://USER:PASSWORD@HOST:6543/TEST_DB?sslmode=require'
cargo test --test mcp_integration -- --ignored
```

The test runs the versioned migrations, creates synthetic documents, launches independent MCP processes, and reads the records after a process restart. It does not delete existing data. Do not point this variable at a production database.
