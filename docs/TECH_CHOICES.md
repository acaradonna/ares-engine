# Tech choices

- Language: Rust.
- Rendering: wgpu (WGSL).
- ECS: bevy_ecs.
- Physics: APE via C ABI (cmake+bindgen).
- Window/Input: winit.
- UI: egui.
- Math: glam.
- Assets: glTF2.

Rationale: performance, safety, portability, community support.
