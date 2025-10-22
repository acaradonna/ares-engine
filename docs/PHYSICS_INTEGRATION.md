# Physics integration (APE)

- FFI via ape_sys (bindgen on physics/include/ape/ape.h).
- Build APE via cmake in build.rs; link ape_c.
- Opaque handle newtypes; RAII; no allocation across FFI.
- Batched APIs: poses, contacts, raycasts.
- Coordinate system: RH, Y-up.
- Determinism: fixed step, stable ordering, seeded randomness.
