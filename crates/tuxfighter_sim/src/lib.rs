pub mod achievements;
pub mod combat;
pub mod components;
pub mod crowd;
pub mod cve;
pub mod endless;
pub mod enemy_ai;
pub mod gates;
pub mod heroes;
pub mod level;
pub mod powerups;
pub mod seasons;
pub mod spatial_hash;
pub mod tutorial;
pub mod waves;

use bevy::prelude::*;

use crate::components::{
    DefenseGarrison, ImpactJuice, MatchState, MatchStats, PlayerInputState, RepositoryUpgrades,
    RunPerks, ShowcasePause, SimConfig, SimFeedback, TutorialState, WaveDirector, WavePerkDraft,
};
use crate::endless::EndlessRunState;
use crate::gates::SimRng;
use crate::heroes::HeroLoadout;
use crate::level::CampaignCatalog;
use crate::powerups::ActivePowerUps;
use crate::seasons::ActiveSeason;
use crate::spatial_hash::SpatialHashGrid;

fn showcase_and_draft_not_active(
    showcase: Res<ShowcasePause>,
    perk_draft: Res<WavePerkDraft>,
) -> bool {
    !showcase.active && !perk_draft.active
}

/// Headless simulation plugin. Can be tested with `MinimalPlugins` without any window or GPU.
pub struct TuxFighterSimPlugin;

impl Plugin for TuxFighterSimPlugin {
    fn build(&self, app: &mut App) {
        let config = SimConfig::default();
        let fixed_hz = config.fixed_hz;

        app.init_state::<MatchState>()
            .insert_resource(config)
            .insert_resource(Time::<Fixed>::from_hz(fixed_hz))
            .init_resource::<CampaignCatalog>()
            .init_resource::<ActiveSeason>()
            .init_resource::<EndlessRunState>()
            .init_resource::<PlayerInputState>()
            .init_resource::<HeroLoadout>()
            .init_resource::<RepositoryUpgrades>()
            .init_resource::<ActivePowerUps>()
            .init_resource::<DefenseGarrison>()
            .init_resource::<WaveDirector>()
            .init_resource::<crate::components::CivilianCarDirector>()
            .init_resource::<ShowcasePause>()
            .init_resource::<RunPerks>()
            .init_resource::<WavePerkDraft>()
            .init_resource::<TutorialState>()
            .init_resource::<ImpactJuice>()
            .init_resource::<SpatialHashGrid>()
            .init_resource::<SimRng>()
            .init_resource::<MatchStats>()
            .add_message::<SimFeedback>()
            .add_systems(
                FixedUpdate,
                (
                    (
                        powerups::tick_powerups,
                        powerups::step_active_shield,
                        powerups::step_tactical_fork_bombs,
                        powerups::step_civilian_cars,
                        crowd::update_launcher,
                        heroes::handle_ultimate_trigger,
                        tutorial::run_tutorial_director,
                        gates::update_gates,
                        crowd::update_obstacles,
                        crowd::update_arena_hazards_and_drones,
                        waves::spawn_enemy_waves,
                        waves::tick_boss_hazard_zones,
                    )
                        .chain(),
                    (
                        enemy_ai::step_enemy_ai_and_counterfire,
                        enemy_ai::step_enemy_projectiles,
                        crowd::step_crowd_physics,
                        gates::process_gate_crossings,
                        powerups::resolve_powerup_crates,
                        powerups::resolve_weapon_and_cursed_crates,
                        cve::run_cve_behaviors,
                        combat::resolve_barrels_bugs_and_bombs,
                        combat::resolve_combat_and_victory,
                    )
                        .chain(),
                )
                    .chain()
                    .run_if(in_state(MatchState::Playing))
                    .run_if(showcase_and_draft_not_active),
            );
    }
}

#[cfg(test)]
mod tests;
