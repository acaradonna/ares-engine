# Architecture

- Runtime: fixed/variable loop, scheduler, plugins.
- ECS: bevy_ecs.
- Rendering: wgpu PBR-lite, instancing, debug draw.
- Physics: APE via C ABI; batched FFI.
- Assets: glTF2; desktop watcher.
- Input/UI: winit, egui overlay.
- Observability: tracing, frame timings, capture/replay.

Timing model: fixed 60Hz physics; render as fast as possible with interpolation.
