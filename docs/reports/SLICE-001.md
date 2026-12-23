# SLICE-001 — Completion report

**Slice** SLICE-001  
**Status** complete  
**Commit/revision** No commit created. The workspace has no Git metadata.

## Files changed

- `engine/engine_core/src/` adds persistent IDs, runtime handles, math, units, provider metadata and errors.
- `engine/engine_core/tests/values.rs` covers file persistence, math and provider metadata.
- `Cargo.toml`, `engine/engine_core/Cargo.toml` and `Cargo.lock` add serialization and UUID dependencies.
- `docs/ENGINE_VALUES.md`, `docs/DEPENDENCIES.md` and `docs/DEPENDENCY_INVENTORY.md` record formats and dependencies.
- `README.md`, `docs/SLICES_INDEX.md` and this report record progress.

## Providers and versions

No native game providers were added. Core uses Serde 1.0.230 and UUID 1.26.1. Tests use serde_json 1.0.157. Exact transitive versions are in `Cargo.lock`.

## Commands run

```text
cargo fmt --all -- --check
python scripts/check_boundaries.py
python -m unittest discover -s scripts/tests -v
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo check -p engine_host --no-default-features --locked
cargo check -p engine_host --all-features --locked
```

## Tests and outputs

All commands passed on Windows x64 with Rust 1.100.1. Core passed seven unit and integration tests and two compile-fail documentation tests. The headless host test and three Python boundary tests passed.

## Acceptance criteria

- **Pass** — All six persistent ID types survived a JSON file save/load round-trip.
- **Pass** — Compile-fail tests confirm runtime handles implement neither serialization nor deserialization. Runtime tests cover stale, foreign and exhausted handles.
- **Pass** — Public math fields use engine-owned types and `f32` values. Round-trip and invalid-bounds tests passed.

## Known limitations and portability notes

The coordinate convention is right-handed, Y-up and negative-Z forward. Provider versions represent major/minor/patch releases. The declared Rust 1.85 minimum and Linux CI remain unverified locally.

## Out-of-scope work intentionally not done

Provider registration, provider selection, subsystem implementations and project schemas remain for later slices.
