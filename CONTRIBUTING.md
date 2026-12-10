# Contributing

Check the [v0.1 roadmap](roadmap/v0.1.md) before proposing MVP work, and keep changes focused on verified requirements. Follow [AGENTS.md](AGENTS.md) for engineering and repository conventions.

For substantive work, open a GitHub Issue, create a dedicated branch, and open a linked Draft PR while implementation is incomplete. Use `feat/`, `fix/`, `refactor/`, `docs/`, `chore/`, or `test/` followed by a short topic. Including the issue number helps trace the change. Trivial typo fixes and emergency administrative changes may skip an issue.

The normal path is Issue → Branch → Draft PR → CI → Review → Maintainer Approval → Squash Merge. Move a Draft PR to ready for review after local checks pass and the change is complete. Keep commits focused with Conventional Commit subjects. Explain the change, validation, compatibility or migration impact, and relevant security considerations in the PR. Link the Issue. Only the maintainer decides when to merge, after required CI passes and review conversations are resolved.

Use stable Rust and run these checks before submitting a change.

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build
```

Include focused tests for behavior, regressions, and security-sensitive changes. Keep generated files, local configuration, and credentials out of commits. Update relevant documentation when behavior or public interfaces change.

Report suspected vulnerabilities through the channel in [SECURITY.md](SECURITY.md). Do not put exploit details, credentials, or sensitive data in a public Issue.

Database integration tests are ignored by default. Run them only against a disposable PostgreSQL database that you control.

```sh
export KNOWX_TEST_DATABASE_URL='postgresql://USER:PASSWORD@HOST:5432/TEST_DB?sslmode=require'
# Optional : use a separate transaction pooler URL for server processes.
export KNOWX_TEST_RUNTIME_URL='postgresql://USER:PASSWORD@HOST:6543/TEST_DB?sslmode=require'
export KNOWX_TEST_DISPOSABLE=yes
cargo test --test mcp_integration -- --ignored
```

Set `KNOWX_TEST_DISPOSABLE=yes` only after confirming both URLs target the same disposable database. The migration role needs DDL privileges, and the runtime test role needs `SELECT`, `INSERT`, and `DELETE` on the test table. The test checks the connected database name, runs the versioned migrations, creates synthetic documents, and verifies independent MCP processes and restart persistence. It deletes only IDs returned by its own create calls, with title and agent checks. Cleanup also runs after assertion failures when the test process unwinds. A process crash, lost create response, or database outage during cleanup can still leave synthetic records, so use a disposable database. Never point either URL at production.
