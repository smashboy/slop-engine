# engine_core

Foundational, backend-independent contracts shared across engine crates. Keep this crate free of domain and platform dependencies.

## Modules

- `error`: common recoverable `EngineError` and `EngineResult<T>` convention.

Add stable IDs, time primitives, math conventions, events, and diagnostics here only when their foundation slices define them.
