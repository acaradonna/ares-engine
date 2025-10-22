# ECS

- Components: Transform, Renderable, Camera, RigidBody, Collider, MaterialTag, InputTag.
- Systems (fixed): physics step, sync physics->transform, events.
- Systems (variable): input, camera, culling, render submission.
- Events: collisions, triggers, raycasts; batched delivery.
