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
export KNOWX_TEST_DISPOSABLE=yes
cargo test --test mcp_integration -- --ignored
```

Set `KNOWX_TEST_DISPOSABLE=yes` only after confirming both URLs target the same disposable database. The migration role needs DDL privileges, and the runtime test role needs `SELECT`, `INSERT`, and `DELETE` on the test table. The test checks the connected database name, runs the versioned migrations, creates synthetic documents, and verifies independent MCP processes and restart persistence. It deletes only IDs returned by its own create calls, with title and agent checks. Cleanup also runs after assertion failures when the test process unwinds. A process crash, lost create response, or database outage during cleanup can still leave synthetic records, so use a disposable database. Never point either URL at production.
