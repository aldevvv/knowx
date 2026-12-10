# Provisional architecture

```text
AI agents -> Rust MCP server -> PostgreSQL
```

The Rust binary exposes three MCP tools over stdio. `mcp.rs` handles tool schemas and responses, `knowledge.rs` validates requests, and `db.rs` owns parameterized PostgreSQL queries. One insert is atomic by itself. The server runs against a bounded connection pool and performs no schema changes at startup.

The first migration creates one documents table with UUID identifiers, Markdown text, an agent label, and a PostgreSQL-generated `timestamptz`. Responses format that instant in UTC. Versioned migrations run through `knowx migrate` on a session connection. A runtime role can be limited to schema usage and table `SELECT` and `INSERT`. Migration roles need DDL rights. Supabase is the current integration target, but the queries use ordinary PostgreSQL features.

Configured agent labels are not verified identity. The stdio transport assumes a trusted local MCP client and does not provide authorization. TLS `require` encrypts transport but does not verify the server hostname. `verify-ca` checks the certificate chain, while `verify-full` also checks the hostname. Deployments needing server identity assurance should move to `sslmode=verify-full` after configuring a trusted CA and validating the provider certificate. Keeping `require` available preserves existing Supabase and other PostgreSQL configurations. Connection URLs are never included in tool results or application logs.

`list_documents` selects only identifiers, titles, agent labels, and timestamps. It does not read Markdown bodies. `get_document` remains the full-content operation. Database failures return a stable `database_error` tool result. Safe operation names and SQLSTATE codes, when available, go to stderr for diagnosis.

The boundaries are provisional. Revision history, concurrency control, search, soft deletion, and portable export remain to be designed and validated during MVP development. The current table can gain those capabilities through additive migrations.

Listing uses bounded offset pagination. Concurrent inserts can change which records appear on later pages. A stable cursor may be added if a verified use case requires one.
