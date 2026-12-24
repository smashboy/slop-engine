# ADR-004: Use oxijolt for the Jolt physics adapter

- **Status:** Accepted
- **Date:** 2026-12-24

## Context

Slice 0.3 needs a Jolt integration behind an engine-owned API. The integration must support the Windows MSVC development target, expose rigid-body simulation and explicit stepping, and avoid letting backend IDs and math types leak into game systems.

## Decision

Use `oxijolt` 2.0.1, which wraps Jolt Physics 5.7, only inside `engine_physics`.

## Rationale

- It exposes a safe Rust API for worlds, shapes, bodies, transforms, and explicit timestep updates.
- Its current release documents Windows MSVC support and runs CI on Windows, Linux, and Apple silicon.
- Its default `prebuilt` feature supplies verified native archives for x86_64 Windows MSVC, avoiding a local Jolt C++ build on the primary development platform. It can also build from pinned sources with CMake where a matching archive is unavailable.
- It uses Rust 1.88+, matching the workspace MSRV established for Raylib.
- The older `rolt` binding documents Jolt 5.0 and describes its safe wrapper as best-effort; the selected binding documents Jolt 5.7 and a broader checked API.

## Consequences

- Jolt's native implementation is a third-party prebuilt dependency on supported targets; the package verifies release archive hashes.
- Public engine APIs must translate engine-owned vectors, transforms, body handles, layers, and errors. `oxijolt` types stay private to `engine_physics`.
- Jolt's documented positions use metres and Y-up coordinates; simulation time is seconds. The engine uses the same axis and unit convention.
- Physics worlds are mutated through exclusive access and are safe to share for reads according to the binding contract. The engine wrapper keeps mutation explicit and does not promise cross-platform bitwise determinism.

## References

- [oxijolt API and build status](https://docs.rs/oxijolt/latest/oxijolt/)
- [oxijolt project status and supported platforms](https://github.com/pockerhead/oxijolt)
- [Older rolt binding status](https://docs.rs/rolt/latest/rolt/)
