# Provider conformance

`engine_conformance` contains reusable test probes, deterministic fixtures and checks for renderers, physics, audio, platform hosts and world storage. The probes use engine-owned values. The world suite exercises the production `WorldBackend` contract directly.

## Run the mock suites

```text
cargo test -p mock-providers --test conformance --locked
```

The tests write JSON reports to `target/conformance-reports/`. Each case records the provider descriptor and capabilities, its outcome, and any failed step with expected and actual values. `broken_renderer.json` intentionally records a failure to verify that the harness detects it.

## Test a provider

In the provider crate's integration tests, implement the appropriate probe for a small adapter around the provider. Delegate operations to the actual backend and translate its inputs, handles, results and errors into the fixture types. The platform probe includes test hooks for normalized input and a controlled clock. Keep those hooks in the test adapter or headless test host.

```rust
use engine_conformance::run_renderer_suite;

// MyRendererProbe implements RendererProbe and owns the backend under test.
let report = run_renderer_suite(MyRendererProbe::new);
report.assert_passed();
```

The factory creates a fresh provider for each case. The harness calls `shutdown` after each case, including failures. Adapters should exercise the underlying provider operations and report their results faithfully.

World providers can be tested with `run_world_suite`. The suite checks hierarchy, typed queries, dynamic schemas, transient exclusion and atomic replacement. It clears the world after each case.

## Results and tolerances

The baseline renderer and physics cases require mesh rendering and rigid bodies respectively. Ray queries, snapshots and spatial audio are checked when declared. An undeclared optional capability produces a recorded skip. `passed()` accepts such skips, and `fully_exercised()` requires every case to run.

Floating-point observations use an absolute or relative tolerance of `1e-5`. Non-finite values fail comparisons. The physics fixture uses zero gravity to keep the expected motion independent of solver integration choices.

The probe contracts distinguish uninitialized operations with `runtime`, invalid input with `invalid_input`, and missing or stale resources with `resource` errors. Shutdown is idempotent and invalidates existing handles.
