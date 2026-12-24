# Slice 0.7 — CLI, Logging, and Profiling Skeleton

**Status:** Not started  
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

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
