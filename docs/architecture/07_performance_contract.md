# 07 — Performance Contract and City Benchmark

## Reference hardware

The product target is 60 FPS on a modest gaming PC. Before performance sign-off, select an exact reference PC profile (CPU, GPU, VRAM, RAM, OS, resolution, graphics preset, driver, power mode). Do not infer this from a phrase like “modest PC.”

## Workload categories

Report independently:

- loaded entities and active/awake entities;
- fully simulated actors, reduced-frequency actors and dormant entities;
- render instances, visible instances, batches, draw submissions and triangles;
- active rigid bodies, static colliders, broadphase pairs and contacts;
- animation instances and bones updated;
- audio voices and streaming channels;
- asset bytes read/uploaded and memory by category;
- CPU frame time, GPU frame time, system/provider time and allocator activity.

## Benchmark scenes

1. Baseline intersection: buildings, roads, street props, vehicles, small pedestrian group.
2. Dense block: repeated props, vehicles, many pedestrians, mixed static/skinned meshes, lights and audio.
3. Stress block: peak object density, streaming and camera motion.

Each scene uses deterministic placement seeds and known assets. The benchmark runs a fixed camera/route and records captures.

## Acceptance metrics

Primary target: 16.67 ms frame budget. Report p50, p95 and p99 frame time, worst sustained windows, CPU/GPU split, hitch count and memory. A release target should set an explicit p95 threshold after reference hardware and scene density are frozen. Average FPS alone is not an acceptance criterion.

## AI-readable output

Capture format is versioned, JSON metadata plus binary/columnar payload only where needed. The AI can query top N expensive systems, compare revisions, find frames exceeding threshold, compare provider versions and attach evidence to a bug record.
