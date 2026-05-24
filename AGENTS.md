# AGENTS.md

## Commands
- Build: `just build` (or `cd integration-testing && cargo build`)
- Test all unit tests: `just test` (or `cd integration-testing && cargo test --test sdkman-steps`)
- Test single integration test: `cd integration-testing && cargo test --test sdkman-steps <test_name>`
- Docker image: `just build-image` (required before running tests)
- Run container: `just run`

## Architecture
- **dot_config/nushell/overlays/sdkman.nu**: Main Nushell overlay providing SDKMAN! support
- **integration-testing/**: Rust-based BDD tests using Cucumber framework
  - `src/`: Docker manager library for container operations
  - `tests/sdkman-steps.rs`: Cucumber step definitions
  - `tests/features/`: Gherkin feature files

## Code Style
- Rust 2024 edition, uses `anyhow` for error handling
- Cucumber BDD with async/await and `tokio` runtime
- Use `Result<T>` with `?` operator; avoid `unwrap()` in production code
- Tests run in Docker containers via `rexpect` for interactive shell testing
