# Provisional architecture

```text
AI agents -> Rust MCP server -> PostgreSQL
```

The Rust application is intended to expose MCP operations to agents. MCP transport will parse requests and format responses; knowledge operations will validate requests and enforce revision rules; persistence will use parameterized SQL and transactions where changes must be atomic.

PostgreSQL is the proposed primary store for the MVP. Knowledge content should remain portable through an export format that does not depend on PostgreSQL internals. Configured agent labels will provide attribution, not verified identity.

This design is provisional. The MVP implementation and cross-agent tests will validate the boundaries and operational requirements. None of these components is implemented yet.
