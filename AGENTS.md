# Service map

| Service | Directory |
| --- | --- |
| Authentication | [auth-service/](auth-service/) |
| User connections | [relations-service/](relations-service/) |
| Posts | [post-service/](post-service/) |
| News feed | [feed-service/](feed-service/) |

# Agentic flow

1. Build each changed service with `cargo build -p <service-name>`.
2. Format the workspace with `cargo fmt --all`.
3. Run `cargo clippy --workspace --all-targets`.
4. Build and run all available unit and integration tests with `cargo nextest run --workspace --no-tests warn`.

# Git flow

1. Work directly on `main`. Once the checks pass, create a dedicated commit for each change.
2. Push to `origin/main` with `git push origin main`.
