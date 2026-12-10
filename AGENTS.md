# AGENTS.md

## Project Identity

Knowx is a lightweight, open-source persistent knowledge layer for AI agents, built with Rust, MCP, and PostgreSQL.

The project prioritizes simplicity, reliability, security, portability, and maintainability.

## 1. Engineering Principles

1. Prefer the simplest implementation that fully satisfies a verified requirement.
2. Follow established Rust conventions and use stable, maintained dependencies.
3. Avoid premature abstractions, speculative features, and unnecessary dependencies.
4. Keep the codebase modular without introducing artificial architectural layers.
5. Prefer PostgreSQL-native capabilities over custom infrastructure when appropriate.
6. Treat user knowledge as durable data. Preserve integrity and prevent silent data loss.
7. Never introduce breaking changes without evaluating compatibility and migration requirements.
8. Document meaningful architectural decisions and operational limitations.

## 2. Repository Hygiene

1. Every tracked file must serve a clear purpose.
2. Do not create directories without an established architectural or documentation need.
3. Inspect and reuse existing modules and directories before introducing new ones.
4. Do not create duplicate implementations, documentation, configurations, or utility modules.
5. Never commit generated build artifacts, caches, temporary files, local databases, logs, coverage reports, or editor state.
6. Never commit credentials, tokens, private keys, or environment-specific configuration.
7. Keep tests as maintained source code. Exclude test outputs and temporary fixtures generated during execution.
8. Remove obsolete files when replacing implementations, unless backward compatibility requires retaining them.
9. Do not introduce placeholder directories or speculative scaffolding.
10. Keep the repository reproducible from a fresh clone.
11. Treat Rust code, maintained tests, versioned migrations, documentation, configuration templates, and CI workflows as source. Keep generated test results and runtime state untracked.

## 3. Architecture

1. Maintain one Rust application crate unless a concrete requirement justifies a workspace.
2. Keep MCP transport logic separate from knowledge operations and persistence logic.
3. Use PostgreSQL as the primary database for the MVP.
4. Keep knowledge content portable and independent of proprietary database features.
5. Use database transactions for operations that must remain atomic.
6. Use optimistic concurrency control to prevent silent overwrites.
7. Do not introduce additional databases, message queues, caching services, or background workers without demonstrated necessity.

## 4. Security

1. Never expose database credentials through MCP tool responses or logs.
2. Validate all externally supplied inputs.
3. Use parameterized SQL queries.
4. Apply least-privilege database credentials wherever practical.
5. Record agent attribution without representing configurable identities as cryptographically verified identities.
6. Do not permanently delete user knowledge without an explicit, documented operation.
7. Never silently discard revisions or overwrite concurrent changes.
8. Do not claim security guarantees that have not been implemented and tested.

## 5. Versioning

Follow Semantic Versioning using `MAJOR.MINOR.PATCH`.

### MAJOR

Increment for incompatible public API, MCP tool contract, configuration, or data compatibility changes after reaching v1.0.0.

### MINOR

Increment for backward-compatible features, new MCP tools, and substantial compatible functionality.

### PATCH

Increment for backward-compatible bug fixes, security fixes, and minor maintenance corrections.

### Pre-1.0 Development

Versions beginning with `0.x.y` are considered unstable.

During pre-1.0 development:

- Increment MINOR for significant feature milestones or intentional breaking changes.
- Increment PATCH for compatible fixes and maintenance.
- Clearly document breaking changes even when the version remains below 1.0.

Do not automatically release a new version for every commit.

## 6. Git Conventions

Use Conventional Commits.

Examples:

- `feat(mcp): add knowledge search tool`
- `fix(db): prevent concurrent revision overwrite`
- `docs: clarify PostgreSQL configuration`
- `test: cover document revision history`
- `refactor(core): simplify knowledge validation`
- `chore(ci): update Rust toolchain`

Commit messages must describe actual changes.

Do not add unauthorized attribution, promotional trailers, or unrelated metadata.

For this repository, create Issues and PRs through the authenticated maintainer GitHub CLI, not an app connector that adds assistant provenance. Verify the published Issue or PR has no assistant app attribution. Inspect each commit object for unwanted trailers before pushing, then verify the pushed commit. Use the configured owner identity for commits.

Never force-push protected branches or rewrite published release history.

Substantive development work needs a GitHub Issue, a dedicated branch using `feat/`, `fix/`, `refactor/`, `docs/`, `chore/`, or `test/`, and a linked pull request. Use Draft PRs while work is incomplete. Trivial typo fixes and emergency administrative changes may omit an issue. Merge only after CI succeeds and the maintainer explicitly approves. Prefer squash merges.

## 7. Release Management

1. Use annotated Git tags in the format `vMAJOR.MINOR.PATCH`.
2. Every published release must correspond to a specific immutable source revision.
3. Maintain `CHANGELOG.md` with user-visible changes.
4. Run formatting, linting, tests, and build verification before release.
5. Ensure database migrations are compatible with the documented upgrade path.
6. Publish release notes describing changes, fixes, and breaking changes.
7. Do not publish releases automatically from ordinary development commits.
8. Release publication requires explicit maintainer authorization.
9. Never modify or replace published release artifacts silently.
10. Future binary releases must include checksums and reproducible validation results tied to their immutable source revision.
11. Do not publish a release tag, GitHub Release, official installer, or public binary before the maintainer explicitly approves v0.1.0 readiness. Development progress alone does not change the package version.

## 8. Testing and Quality

1. Add tests for meaningful behavior, regressions, and security-sensitive operations.
2. Prefer focused tests over excessive test scaffolding.
3. Use isolated test environments and synthetic data.
4. Never run destructive tests against production databases.
5. Keep test source files tracked and generated test artifacts untracked.
6. Run relevant tests before considering implementation complete.
7. Do not claim tests passed unless they were executed successfully.
8. Integration tests require an explicitly approved disposable database and synthetic data. Cleanup may affect only resources created by that test run.
9. Distinguish measured or executed results from assumptions, documented claims, and untested behavior.

## 9. Documentation

1. Keep `README.md` focused on installation, quick start, and essential usage.
2. Keep implementation documentation in `docs/`.
3. Keep future plans in `roadmap/`.
4. Update documentation when behavior, configuration, or public interfaces change.
5. Do not duplicate the same authoritative information across multiple documents.
6. Avoid creating documentation files that merely restate existing content.
7. Distinguish implemented features from planned features.

## 10. Change Discipline

Before making changes:

1. Inspect the relevant existing implementation.
2. Identify the smallest necessary modification.
3. Check for existing functionality that can be reused.
4. Assess compatibility and data integrity implications.

After making changes:

1. Review the diff for unintended modifications.
2. Remove temporary or obsolete artifacts.
3. Run applicable validation.
4. Verify repository hygiene.
5. Summarize the actual changes and any remaining limitations.

Do not introduce unrelated refactors or features while completing a scoped task.

## 11. Writing Style

1. Avoid semicolons and em dashes in human-readable text, including documentation, comments, changelogs, and commit descriptions. Prefer short sentences.
2. For a colon used as prose punctuation, put a space before and after it. Example : `Note : detail`.
3. Apply this style to new or modified text. Preserve syntax required by Rust, SQL, JSON, URLs, Markdown links, and unmodified license text.
4. Conventional Commit subjects keep the required `type(scope): description` separator. Apply the prose style to the descriptive text after that separator.

## 12. Database Migration Discipline

1. Keep migrations version-controlled and run them explicitly. Never silently edit an already-applied migration.
2. Prefer additive changes that preserve user data and follow the documented upgrade path.
3. Test migrations against disposable databases. Never run destructive schema tests against production data.
4. Destructive operations against production data require specific authorization and an appropriate recovery plan.

## 13. Engineering Integrity

1. Challenge instructions, including maintainer instructions, that materially risk security, data integrity, compatibility, reliability, maintainability, repository integrity, or release discipline.
2. Proceed when a scoped change is safe and consistent with project principles. Warn when it introduces a meaningful trade-off, compatibility impact, or technical debt, and propose the simplest safer option. Block actions that expose credentials, cause uncontrolled data loss, bypass security controls, fabricate validation, or cross explicit authorization boundaries. Explain the blocker instead of silently proceeding.
3. Engineering conventions can change through explicit maintainer decisions. Document the rationale and compatibility assessment for material exceptions. Approval never justifies fabricated results, exposed secrets, or bypassed mandatory security controls. Ordinary style choices remain adjustable.
4. Keep changes focused and reviewable. Do not add unrequested features, speculative abstractions, unnecessary dependencies or infrastructure, duplicate modules, or unrelated refactors.
