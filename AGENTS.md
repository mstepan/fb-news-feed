# Service map

| Service | Directory |
| --- | --- |
| Authentication | [auth-service/](auth-service/) |
| User connections | [relations-service/](relations-service/) |
| Posts | [post-service/](post-service/) |
| News feed | [feed-service/](feed-service/) |

# Conventions

Use HTTPie (`http`) for all HTTP requests in shell scripts and command-line examples.

# Agentic flow

1. Build each changed service with `cargo build -p <service-name>`.
2. Format the workspace with `cargo fmt --all`.
3. Run `cargo clippy --workspace --all-targets`.
4. Build and run all available unit and integration tests with `cargo nextest run --workspace --no-tests warn`.

# Git flow

1. Work directly on `main`.
2. Run `plannotator review` only for large refactors or changes that add significant new functionality. Skip review for other small and medium changes. When required, review all pending changes after checks pass and before committing or pushing to `main`. Wait for the review to finish, address feedback, and rerun checks after any edits.
3. Create a dedicated commit for each change.
4. Push to `origin/main` with `git push origin main`.
