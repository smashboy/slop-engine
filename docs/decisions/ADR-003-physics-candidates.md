# ADR-003 — Jolt Physics as Initial Physics Engine

**Status:** Accepted for v0.4; binding verification is a required implementation gate  
**Date:** 22 December 2026

## Context

The engine needs a standalone physics engine with rigid bodies, collision queries, character controllers and vehicle simulation for a dense urban game. Physics must remain replaceable through `PhysicsBackend`.

## Decision

Use **Jolt Physics** as the initial physics engine. The first Rust binding candidate is `oxijolt` (documented as a safe Rust API over Jolt Physics 5.7 and the `joltc` C interface). Use it only inside `provider-physics-jolt`.

## Required gate

Before the provider is marked production-ready, compile and run a proof on every initial target OS/architecture; verify native build/link requirements, licenses, body and shape lifetime, contacts, queries, character controller, vehicles, snapshots, deterministic mode configuration, error handling and process-global initialization/teardown. If `oxijolt` fails, evaluate another Jolt wrapper or implement the JoltC bridge inside this adapter. Do not change the engine-owned physics contract.

## Consequences

Positive: Jolt provides a rich feature set, including characters, vehicles, constraints, contacts and state capture. It is a good match for an urban game with vehicles and many dynamic objects.

Negative: Rust integration depends on a wrapper over native Jolt/C API; native toolchain and platform support must be verified. Provider-specific state will not all be portable.

## Future portability

Keep Rapier as the planned second physics provider for contract testing. Engine snapshots preserve common body descriptors, stable entity IDs, pose and velocity; contact caches, warm-start state and nonportable constraints may be dropped with an explicit migration report.
