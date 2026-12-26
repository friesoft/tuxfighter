use std::collections::HashMap;
use std::time::Duration;

use bevy::animation::transition::AnimationTransitions;
use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;
use tuxfighter_sim::components::{
    DefenderSentinel, MatchState, SimConfig, SimPosition, SwarmUnit, Team,
};

use super::gltf_assets::CachedAnimGraphs;

/// Marks a visual anchor waiting for its Blender `.glb` asset to finish loading so it can spawn
/// its `SceneRoot` cleanly without blocking startup.
#[derive(Component)]
pub struct GltfScenePending {
    pub gltf: Handle<Gltf>,
    pub scale: Vec3,
    pub offset: Vec3,
    pub initial_clip: &'static str,
    pub initial_speed: f32,
}

/// Attached to any entity hosting a spawned glTF scene whose skeletal `AnimationPlayer` should
/// crossfade between named clips (`Idle`, `Run`, `Move`, `Attack`, `Victory`).
#[derive(Component)]
pub struct GltfAnimController {
    pub gltf: Handle<Gltf>,
    pub desired_clip: &'static str,
    pub active_clip: &'static str,
    pub speed: f32,
    pub phase_offset: f32,
    pub player_entity: Option<Entity>,
    pub initialized: bool,
}

/// Spawns `SceneRoot` children as soon as each queued `.glb` finishes loading.
pub fn attach_loaded_gltf_scenes(
    mut commands: Commands,
    gltfs: Res<Assets<Gltf>>,
    pending_q: Query<(Entity, &GltfScenePending)>,
) {
    for (entity, pending) in &pending_q {
        let Some(gltf) = gltfs.get(&pending.gltf) else {
            continue;
        };
        let Some(scene_handle) = gltf.scenes.first() else {
            commands.entity(entity).try_remove::<GltfScenePending>();
            continue;
        };

        commands
            .entity(entity)
            .try_remove::<GltfScenePending>()
            .try_insert(GltfAnimController {
                gltf: pending.gltf.clone(),
                desired_clip: pending.initial_clip,
                active_clip: "",
                speed: pending.initial_speed,
                phase_offset: ((entity.to_bits() & 0xFFFF) as f32 * 0.37).rem_euclid(1.2),
                player_entity: None,
                initialized: false,
            })
            .with_children(|p| {
                p.spawn((
                    WorldAssetRoot(scene_handle.clone()),
                    Transform::from_translation(pending.offset).with_scale(pending.scale),
                ));
            });
    }
}

/// Softens overly glossy specular / clearcoat / metallic values on every loaded glTF material at
/// runtime so characters, weapons, and props share a crisp satin-matte look across all backends.
pub fn tame_gltf_materials(
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut events: MessageReader<AssetEvent<StandardMaterial>>,
) {
    for ev in events.read() {
        let id = match *ev {
            AssetEvent::Added { id } | AssetEvent::LoadedWithDependencies { id } => id,
            _ => continue,
        };
        if let Some(mut mat) = materials.get_mut(id) {
            mat.clearcoat = 0.0;
            mat.clearcoat_perceptual_roughness = 1.0;
            mat.reflectance = mat.reflectance.min(0.24);
            let emissive_sum = mat.emissive.red + mat.emissive.green + mat.emissive.blue;
            if emissive_sum < 0.8 {
                mat.perceptual_roughness = mat.perceptual_roughness.max(0.62);
                mat.metallic = mat.metallic.min(0.50);
            }
        }
    }
}

/// Builds/reuses cached `AnimationGraph`s and drives smooth looping skeletal clip crossfades!
pub fn drive_gltf_animations(
    mut commands: Commands,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut cache: ResMut<CachedAnimGraphs>,
    children_q: Query<&Children>,
    mut players_q: Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
    mut controllers_q: Query<(Entity, &mut GltfAnimController)>,
) {
    for (root, mut ctrl) in &mut controllers_q {
        let Some(gltf) = gltfs.get(&ctrl.gltf) else {
            continue;
        };
        if gltf.named_animations.is_empty() {
            continue;
        }

        // 1. Lazily locate the spawned `AnimationPlayer` inside the glTF scene subtree.
        let player_ent = match ctrl.player_entity {
            Some(e) if players_q.contains(e) => e,
            _ => {
                let Some(found) = find_anim_player(root, &children_q, &players_q) else {
                    continue;
                };
                ctrl.player_entity = Some(found);
                found
            }
        };

        // 2. Build or fetch the shared cached `AnimationGraph` for this `.glb`.
        let asset_id = ctrl.gltf.id();
        let (graph_handle, clip_map) = cache.graphs.entry(asset_id).or_insert_with(|| {
            let mut graph = AnimationGraph::new();
            let mut map = HashMap::new();
            for (name, clip_handle) in &gltf.named_animations {
                let idx = graph.add_clip(clip_handle.clone(), 1.0, graph.root);
                map.insert(name.to_string(), idx);
            }
            (graphs.add(graph), map)
        });

        let target_idx = clip_map
            .get(ctrl.desired_clip)
            .or_else(|| clip_map.values().next())
            .copied();
        let Some(node_idx) = target_idx else {
            continue;
        };

        // 3. Attach graph + transitions once, then crossfade cleanly whenever `desired_clip` changes.
        if let Ok((mut player, transitions_opt)) = players_q.get_mut(player_ent) {
            if !ctrl.initialized {
                let mut transitions = AnimationTransitions::new();
                transitions
                    .play(&mut player, node_idx, Duration::ZERO)
                    .set_speed(ctrl.speed)
                    .seek_to(ctrl.phase_offset)
                    .repeat();
                commands
                    .entity(player_ent)
                    .try_insert((AnimationGraphHandle(graph_handle.clone()), transitions));
                ctrl.active_clip = ctrl.desired_clip;
                ctrl.initialized = true;
            } else if let Some(mut transitions) = transitions_opt {
                if ctrl.active_clip != ctrl.desired_clip {
                    transitions
                        .play(&mut player, node_idx, Duration::from_millis(160))
                        .set_speed(ctrl.speed)
                        .repeat();
                    ctrl.active_clip = ctrl.desired_clip;
                } else if let Some(active) = player.animation_mut(node_idx) {
                    active.set_speed(ctrl.speed);
                }
            }
        }
    }
}

fn find_anim_player(
    root: Entity,
    children_q: &Query<&Children>,
    players_q: &Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
) -> Option<Entity> {
    if players_q.contains(root) {
        return Some(root);
    }
    let mut stack = vec![root];
    while let Some(ent) = stack.pop() {
        if let Ok(kids) = children_q.get(ent) {
            for kid in kids.iter() {
                if players_q.contains(kid) {
                    return Some(kid);
                }
                stack.push(kid);
            }
        }
    }
    None
}

/// Continuously selects the right skeletal animation clip (`Idle`/`Run`/`Move`/`Attack`/`Victory`)
/// from live simulation state.
pub fn sync_character_animation_states(
    state: Res<State<MatchState>>,
    config: Res<SimConfig>,
    mut defenders_q: Query<(&DefenderSentinel, &mut GltfAnimController), Without<SwarmUnit>>,
    mut units_q: Query<
        (&SwarmUnit, &SimPosition, &mut GltfAnimController),
        Without<DefenderSentinel>,
    >,
) {
    let match_state = *state.get();
    for (member, mut ctrl) in &mut defenders_q {
        let cadence = 1.12 + ((member.slot_index % 5) as f32 - 2.0) * 0.045;
        let (clip, spd) = match match_state {
            MatchState::Title => ("Idle", 1.0),
            MatchState::Victory => ("Victory", 1.15),
            _ if member.lunge_timer > 0.0 => ("Attack", 1.65),
            _ => ("Run", cadence),
        };
        ctrl.desired_clip = clip;
        ctrl.speed = spd;
    }

    for (unit, pos, mut ctrl) in &mut units_q {
        if unit.team == Team::Friendly {
            if unit.attack_anim_timer > 0.0 {
                ctrl.desired_clip = "Attack";
                ctrl.speed = 1.6;
            } else {
                ctrl.desired_clip = "Run";
                ctrl.speed = 1.15;
            }
        } else {
            let chill_mult = if unit.chill_timer > 0.0 { 0.52 } else { 1.0 };
            if unit.attack_anim_timer > 0.0 || pos.current.y > config.player_z - 5.2 {
                ctrl.desired_clip = "Attack";
                ctrl.speed = 1.28 * chill_mult;
            } else {
                ctrl.desired_clip = "Move";
                ctrl.speed = (unit.speed / 3.8).clamp(0.75, 1.85) * chill_mult;
            }
        }
    }
}
