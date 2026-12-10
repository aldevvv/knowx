# Knowx

Knowx is a small persistent knowledge server for AI agents. It exposes Markdown documents through MCP and stores them in PostgreSQL.

Agents currently lose useful context between sessions or keep separate copies that drift apart. Knowx aims to provide one place to store, find, and revise knowledge while preserving its history.

## Status

The first functional slice supports creating, retrieving, and listing documents. It records a configured agent label and a database-generated creation time. Search, updates, deletion, revision history, and export remain planned in the [v0.1 roadmap](roadmap/v0.1.md).

## Intended architecture

```text
AI agents -> Rust MCP server -> PostgreSQL
```

The server separates MCP transport, knowledge validation, and PostgreSQL persistence. The [architecture note](docs/architecture.md) describes the current boundaries and limits.

## Develop locally

Install Rust using the checked-in [toolchain file](rust-toolchain.toml) and provide a PostgreSQL database with TLS. Supabase's session pooler can run migrations. Its transaction pooler can serve ordinary requests. Other PostgreSQL providers can use the same URL settings. Copy [.env.example](.env.example) as a reference, then export the values into the process environment. Knowx does not load `.env` files automatically.

- `DATABASE_URL` : Runtime PostgreSQL URL, including `sslmode=require` or stronger for a remote host. The server pool uses at most four connections. Loopback development may use `sslmode=disable`. `require` encrypts traffic without verifying the server hostname. Use `sslmode=verify-full` for hostname verification when the server certificate and trusted CA are configured.
- `MIGRATION_DATABASE_URL` : Optional migration URL. If absent, migrations use `DATABASE_URL`. Use a session connection when your provider separates session and transaction pooling.
- `KNOWX_AGENT_ID` : Required for `serve`. Use 1-64 characters, starting with a lowercase letter, followed by lowercase letters, digits, `_`, or `-`.

Run migrations explicitly, then start the stdio MCP server.

```sh
cargo build
cargo run -- migrate
cargo run -- serve
```

`serve` waits for an MCP client to initialize it. MCP protocol messages go to stdout, while startup errors go to stderr. Migrations are versioned in `migrations/` and may be rerun safely. Run them before deploying a new server binary.

Register the built binary in an MCP client using its local configuration format. For clients with `mcpServers` configuration, use this shape.

```json
{
  "mcpServers": {
    "knowx": {
      "command": "/absolute/path/to/knowx/target/debug/knowx",
      "args": ["serve"],
      "env": {
        "DATABASE_URL": "postgresql://USER:PASSWORD@HOST:5432/DB?sslmode=require",
        "KNOWX_AGENT_ID": "codex"
      }
    }
  }
}
```

For two independent clients, register the same database URL in each client and give each installation a different `KNOWX_AGENT_ID`. Each client starts its own Knowx process. Both read the same documents. The agent label is configuration, not cryptographically verified identity. MCP itself does not authenticate clients.

Available tools are `create_document` (`title`, `content`), `get_document` (`id`), and `list_documents` (optional `limit` 1-100, `offset` 0-10000). Results are structured JSON. Create and get return a full document with UUID, title, Markdown content, agent label, and UTC `created_at`. List returns summaries with the same fields except `content`. The list defaults to 20 records and returns `has_more`. Errors return `isError` with a code and safe message. A missing ID returns `not_found`.

Validate locally.

```sh
cargo build
cargo run
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The PostgreSQL integration test requires an explicitly supplied disposable test database URL. See [CONTRIBUTING.md](CONTRIBUTING.md). CI runs the database-free checks.

Source code lives in `src/`. Versioned SQL migrations live in `migrations/`, maintained integration tests in `tests/`, CI in `.github/workflows/`, design notes in `docs/`, and planned milestones in `roadmap/`.

See the [roadmap](roadmap/README.md), [contribution guide](CONTRIBUTING.md), and [security policy](SECURITY.md).

## License

Knowx is licensed under the [MIT License](LICENSE).
