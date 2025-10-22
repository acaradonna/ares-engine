# Roadmap

## Milestone 0: Spikes
- Call ape_c from Rust; print version.
- wgpu + winit triangle.
- ECS loop scaffold.

## Milestone 1: Foundations
- Loop, ECS, logging.
- Rendering MVP with instancing; camera.
- Physics desktop integration; batch pose readback.
- Sync physics->render; debug overlay/lines.

## Milestone 2: Physics features
- Shapes (sphere/box/capsule), materials, events, queries.
- Sleep/awake; determinism harness.

## Milestone 3: Tooling
- Asset watcher, shader hot-reload, profiling, CI.

## Milestone 4: Web path exploration
- WASM viability for APE with threads+SIMD; decision doc.
