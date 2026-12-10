# Knowx

Knowx is a planned persistent knowledge layer for AI agents. Its goal is to let agents share durable knowledge through an MCP server backed by PostgreSQL.

Agents currently lose useful context between sessions or keep separate copies that drift apart. Knowx aims to provide one place to store, find, and revise knowledge while preserving its history.

## Status

This repository currently contains a minimal Rust binary and project documentation. The binary prints a development status message. It does not serve MCP requests or connect to PostgreSQL. The [v0.1 roadmap](roadmap/v0.1.md) describes the proposed MVP.

## Intended architecture

```text
AI agents -> Rust MCP server -> PostgreSQL
```

The planned server will separate MCP transport, knowledge operations, and persistence. See the [architecture note](docs/architecture.md) for the provisional design.

## Develop locally

Install stable Rust with Cargo, rustfmt, and Clippy. The checked-in [toolchain file](rust-toolchain.toml) selects these components. A PostgreSQL server is not needed for the current build.

```sh
cargo build
cargo run
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Source code lives in `src/`; CI lives in `.github/workflows/`; design notes live in `docs/`; and planned milestones live in `roadmap/`.

See the [roadmap](roadmap/README.md), [contribution guide](CONTRIBUTING.md), and [security policy](SECURITY.md).

## License

No license has been selected yet. Until the maintainer adds one, this repository does not grant an open-source license for reuse or redistribution.
