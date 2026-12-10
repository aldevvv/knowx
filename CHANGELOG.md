# Changelog

All notable user-visible changes will be recorded here. This project follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial Rust project foundation, development guidance, and CI checks.
- MIT license.
- PostgreSQL-backed MCP tools to create, retrieve, and list Markdown knowledge documents.

### Changed

- Breaking pre-1.0 MCP response change : `list_documents` now returns metadata summaries without `content`. Clients that need Markdown must call `get_document` for each ID. The package version remains `0.1.0` because no release is being published in this batch.
