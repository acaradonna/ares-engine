# Performance

Targets:
- Physics: 1k active rigid bodies <= 2.0 ms.
- Render: 1k instanced crates <= 2.0 ms.
- Overhead: <= 0.5 ms.

Checklist: batch FFI, SoA transforms, prealloc arenas, minimize state changes, profile regularly.
