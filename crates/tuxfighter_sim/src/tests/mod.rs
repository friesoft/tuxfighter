use super::*;
use crate::components::{
    BossModifier, CaptureRelay, CronGear, CursedCrate, EnemyBase, Gate, GateKind, HeroId,
    LauncherKind, PlayerLauncher, PowerDownKind, PowerUpCrate, PowerUpKind, Projectile,
    SimPosition, SimVelocity, SpeedPad, SwarmUnit, Team, UnitKind, WeaponCrate, WeaponKind,
};
use crate::heroes::TeamUpKind;
use crate::level::{LevelDef, spawn_level};

mod combat_tests;
mod meta_tests;
mod waves_tests;

pub(super) fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::state::app::StatesPlugin,
        TuxFighterSimPlugin,
    ));
    app.world_mut()
        .resource_mut::<NextState<MatchState>>()
        .set(MatchState::Playing);
    app.update();
    app
}

pub(super) fn step_fixed(app: &mut App) {
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(std::time::Duration::from_secs_f64(1.0 / 60.0));
    app.world_mut().run_schedule(FixedUpdate);
}
