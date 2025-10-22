pub use bevy_ecs as ecs;
use ecs::prelude::*;

#[derive(Resource, Default, Clone, Copy)]
pub struct TimeStep {
    pub fixed_dt: f32,
    pub accumulator: f32,
}

pub struct FixedSchedule(pub Schedule);
pub struct RenderSchedule(pub Schedule);

pub struct App {
    world: World,
    fixed: FixedSchedule,
    variable: RenderSchedule,
    timestep: TimeStep,
}

impl App {
    pub fn new(fixed_hz: f32) -> Self {
        let mut world = World::default();
        world.insert_resource(TimeStep { fixed_dt: 1.0 / fixed_hz, accumulator: 0.0 });
        Self {
            world,
            fixed: FixedSchedule(Schedule::new()),
            variable: RenderSchedule(Schedule::new()),
            timestep: TimeStep { fixed_dt: 1.0 / fixed_hz, accumulator: 0.0 },
        }
    }
    pub fn add_fixed_systems(&mut self, systems: impl IntoSystemConfigs<()>) { self.fixed.0.add_systems(systems); }
    pub fn add_variable_systems(&mut self, systems: impl IntoSystemConfigs<()>) { self.variable.0.add_systems(systems); }
    pub fn world_mut(&mut self) -> &mut World { &mut self.world }
    pub fn run_frame(&mut self, dt: f32) {
        // Fixed-step accumulator
        self.timestep.accumulator += dt;
        while self.timestep.accumulator >= self.timestep.fixed_dt {
            self.fixed.0.run(&mut self.world);
            self.timestep.accumulator -= self.timestep.fixed_dt;
        }
        // Variable/update & render
        self.variable.0.run(&mut self.world);
    }
}
