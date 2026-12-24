# AI Observability, Diagnostics, and CLI

## Goal

An AI coding agent or developer should be able to inspect engine state through documented queries instead of reverse-engineering the entire codebase or reading raw memory dumps.

## CLI concept

A future `engine-cli` may expose commands such as:

```bash
engine-cli project validate
engine-cli world inspect --district downtown
engine-cli world inspect --cell 0,1
engine-cli world list-buildings
engine-cli npc list
engine-cli npc inspect npc.blacksmith_01
engine-cli npc explain npc.blacksmith_01
engine-cli npc simulate --hours 24 --seed 42
engine-cli story inspect quest.main_01
engine-cli save inspect slot_01
engine-cli perf capture
engine-cli perf report
```

These are target commands, not existing functionality. Implement only commands required by a slice.

## Human-readable output

Default CLI output should be concise Markdown or plain text. Add TOML output for machine-readable structured snapshots where useful. Avoid making verbose JSON the only machine interface.

## Required diagnostics by subsystem

### World/streaming

- Loaded/requested/unloaded cell counts.
- Pending requests and failures.
- Cell bounds and residency state.
- LOD distribution.
- Active mesh and draw counts where available.

### NPC simulation

- Registered/active/simplified/abstract NPC counts.
- NPC current activity and destination.
- Schedule interval and next transition.
- Reason for simulation-level choice.
- Failed route/path requests.
- State transitions and event trace.

### Story (later)

- Active quests.
- Current quest node/objectives.
- Last event/condition evaluation.
- Branch chosen and reason.

### Performance

- Frame time and simulation tick time.
- Per-system timing.
- Memory and resource residency.
- Streaming work and queues.
- Physics and navigation timing.

## Profiling

Use structured tracing spans/events for domain and system diagnostics. Use a dedicated profiler such as Tracy for detailed frame/system timing where appropriate. A profile trace answers performance questions; an NPC explain trace answers behavior questions. They are complementary.

## Diagnostic design rule

Every state transition that matters should carry a reason or enough context to explain it. Avoid opaque state changes that cannot be inspected after the fact.
