# SLICE-009 — Completion report

**Slice** SLICE-009  
**Status** complete  
**Commit/revision** No commit created. The workspace has no Git metadata.

## Files changed

- `engine/engine_world_api/` defines stable entity operations, hierarchy, typed queries, dynamic schemas and portable snapshots.
- `providers/provider-world-hecs/` implements the world provider with private hecs handles and a dynamic component sidecar.
- `engine/engine_project/` adds versioned scene and prefab JSON files, validation, atomic saves and prefab ID remapping.
- `engine/engine_conformance/` adds reusable world checks. Provider tests cover scene files, prefab references and invalid documents.
- The benchmark, dependency inventory, [world storage guide](../WORLD_STORAGE.md), slice index and dependency notes were added or updated.

## Providers and versions

The production world provider uses hecs 0.10.5. Shipyard 0.7.8 is a benchmark-only development dependency. Both use MIT or Apache-2.0 licenses. Verification ran on Windows x64 with Rust 1.100.1.

## Commands run

```powershell
cargo fmt --all -- --check
cargo test --workspace --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo run -p provider-world-hecs --example world_conformance --locked --offline
cargo run --release -p provider-world-hecs --example world_benchmark --locked --offline -- 50000 30 3
python scripts/check_boundaries.py
python -m unittest discover -s scripts/tests -v
python scripts/update_dependency_inventory.py --offline --check
```

## Tests and outputs

Workspace tests, formatting, Clippy, dependency boundaries and four Python tests passed. The [world conformance report](SLICE-009-conformance.json) records three passing cases. Integration tests exercised real scene file replacement, stable IDs, transient exclusion, prefab reference remapping and invalid document rejection.

The [release benchmark](SLICE-009-benchmark.json) used 50,000 entities, 30 frames and three repeats. Half the entities had velocity and half had renderables. Each workload produced the same checksum. Median times across repeats follow.

| Storage | Spawn | 30 frames |
|---|---:|---:|
| hecs | 8.221 ms | 4.733 ms |
| Shipyard | 10.627 ms | 18.303 ms |
| hecs provider | 84.229 ms | 34.241 ms |

The raw ECS comparison favored hecs for this single-threaded workload. The provider measurement includes stable-ID mapping and transform validation. Dynamic sidecar performance and multithreaded scheduling were outside the benchmark.

## Acceptance criteria

| Criterion | Result | Evidence |
|---|---|---|
| Save/load preserves IDs, hierarchy and component schemas | Pass | Scene file round-trip and prefab integration tests. |
| Dynamic components can be inspected without recompilation | Pass | Runtime schema registration, validation, defaults and inspection tests. |
| World provider passes conformance | Pass | All three shared world cases passed. |

## Known limitations and portability notes

Format version 1 is supported. Unknown versions are rejected and schema migrations remain future work. Restoring a scene replaces the world and drops transient data. Mutable visitors validate each change individually, so earlier changes remain if a later change fails. Other operating systems remain unverified.

## Out-of-scope work

Runtime composition, physics integration and AI editing remain in later slices. SLICE-007 and SLICE-014 remain skipped.
