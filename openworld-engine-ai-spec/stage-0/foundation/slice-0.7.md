# Slice 0.7 — CLI, Logging, and Profiling Skeleton

**Status:** Complete
**Stage:** Stage 0  
**Goal:** Create a basic developer entry point and structured diagnostics infrastructure.

## Dependencies

0.1, 0.5

## Scope and implementation tasks

1. Create `engine-cli` or a binary target with a help command and project validation command.
2. Integrate structured logging/tracing with useful subsystem fields.
3. Add a minimal profiler integration point or scoped timing utility.
4. Define a machine-readable but human-friendly diagnostic output convention; default to concise text/Markdown or TOML.
5. Add a minimal performance report for frame/fixed-tick timing when the runtime is running.

## Acceptance criteria

- [ ] CLI displays help and validates the example project.
- [ ] Logs include subsystem/context fields.
- [ ] At least one measured scope can be reported.
- [ ] No subsystem has to print directly to stdout as its only diagnostic mechanism.

## Explicitly out of scope

- Full Tracy integration, comprehensive in-game debug UI, or all final CLI commands.

## Completion record

### Implemented

- Added the `engine-cli` binary with help, `project validate <project.toml>`, and `perf report` commands.
- Added structured tracing output with subsystem, operation, path, project ID, asset count, and measured elapsed-time fields for project validation.
- Added reusable `ScopeTimer` and frame/fixed-tick `RuntimePerformance` sample aggregation in `engine_runtime`.
- `perf report` explains the available frame/fixed-tick recording API and that this CLI does not compose or start the game runtime. Project validation reports a real measured scope.
- CLI errors are emitted through structured diagnostics and return a failing process exit code.

### Files changed

- `Cargo.toml` and `Cargo.lock`
- `crates/engine_cli/Cargo.toml`
- `crates/engine_cli/src/main.rs`
- `crates/engine_cli/tests/cli.rs`
- `crates/engine_runtime/src/lib.rs`
- `crates/engine_runtime/tests/performance_report.rs`
- `crates/engine_runtime/README.md`
- Root `README.md`
- This slice status record

### Verification

- `cargo fmt --all` — passed
- `cargo test -p engine_assets -p engine_runtime -p engine_cli` — passed; 15 tests passed across those packages.
- `cargo check -p engine_assets -p engine_runtime -p engine_cli --all-targets` — passed.
- `cargo clippy -p engine_assets -p engine_runtime -p engine_cli --all-targets` — passed without warnings.
- `cargo fmt --all -- --check` and `git diff --check` — passed.
- CLI integration tests invoked `engine-cli --help`, validated the checked-in example project, verified structured log fields, and checked the performance report boundary.

Full-workspace `cargo check --workspace --all-targets` and `cargo test --workspace` were attempted but could not build the existing Raylib/Jolt native dependencies in this environment: CMake is unavailable, and the Jolt build could not fetch its native source because network DNS was unavailable. The slice-specific package tests and checks above do not build those native backends.

### Acceptance criteria

- [x] CLI help lists commands and project validation succeeds on the checked-in example.
- [x] Logs include subsystem and operation context.
- [x] A named validation scope is measured and reported; runtime API records and summarizes frame and fixed-tick timings.
- [x] Diagnostics are available through `tracing` in addition to concise CLI output.

### Known limitations

- The CLI is a developer entry point, not a running game host. `perf report` does not claim to show live game timings; hosts record frame and fixed-tick samples through `RuntimePerformance` once the runtime loop is composed.
- Profiling is a lightweight wall-clock timing interface; detailed tracing spans, Tracy integration, and per-system reporting are deferred.

### Recommended next slice

- Stage 0 is complete. Proceed to the first Stage 1 slice when ready.
