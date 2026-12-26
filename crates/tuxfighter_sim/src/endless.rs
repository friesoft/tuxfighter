use bevy::prelude::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::components::{BossModifier, GateKind, PowerUpKind};
use crate::level::{
    CronGearSpec, GateSpec, LevelDef, ObstacleSpec, PowerUpCrateSpec, RelaySpec, SpeedPadSpec,
};
use crate::seasons::SeasonId;

/// Visual distro biome rotated across Endless stages (and campaign atmosphere) so arenas stay fresh.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ArenaBiome {
    #[default]
    KernelForge,
    ArcticGlacier,
    NeonWayland,
    ContainerDock,
    MainframeCitadel,
    QuantumBus,
}

impl ArenaBiome {
    pub const ALL: [ArenaBiome; 6] = [
        ArenaBiome::KernelForge,
        ArenaBiome::ArcticGlacier,
        ArenaBiome::NeonWayland,
        ArenaBiome::ContainerDock,
        ArenaBiome::MainframeCitadel,
        ArenaBiome::QuantumBus,
    ];

    pub fn for_stage(stage_1based: usize) -> Self {
        if stage_1based <= 15 {
            match stage_1based {
                1..=2 => ArenaBiome::KernelForge,
                3..=4 => ArenaBiome::ArcticGlacier,
                5..=6 => ArenaBiome::NeonWayland,
                7..=8 => ArenaBiome::ContainerDock,
                9..=10 => ArenaBiome::MainframeCitadel,
                11..=12 => ArenaBiome::QuantumBus,
                13..=14 => ArenaBiome::MainframeCitadel,
                _ => ArenaBiome::QuantumBus,
            }
        } else {
            let endless_idx = (stage_1based - 16) / 2;
            Self::ALL[endless_idx % Self::ALL.len()]
        }
    }

    pub fn default_obstacle_kind(self) -> crate::components::ObstacleKind {
        use crate::components::ObstacleKind;
        match self {
            ArenaBiome::KernelForge => ObstacleKind::FirewallBarricade,
            ArenaBiome::ArcticGlacier => ObstacleKind::CryoCoolerRack,
            ArenaBiome::NeonWayland => ObstacleKind::LaserPrismWall,
            ArenaBiome::ContainerDock => ObstacleKind::ContainerBulkhead,
            ArenaBiome::MainframeCitadel | ArenaBiome::QuantumBus => {
                ObstacleKind::QuantumCipherPylon
            }
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            ArenaBiome::KernelForge => "Kernel Forge",
            ArenaBiome::ArcticGlacier => "Arctic Glacier",
            ArenaBiome::NeonWayland => "Neon Wayland",
            ArenaBiome::ContainerDock => "Container Dock",
            ArenaBiome::MainframeCitadel => "Mainframe Citadel",
            ArenaBiome::QuantumBus => "Quantum Bus",
        }
    }
}

/// Gameplay-changing mutator flags ("Kernel Flags") rolled per Endless stage to prevent monotony.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StageMutator {
    /// CVEs spawn 40% faster, and neutralizing CVE elites awards 2x Commits.
    ZeroDayStorm,
    /// +35% fire rate, +25% unit speed, and -20% enemy wave interval.
    Overclock,
    /// Gates invert polarity (`Subtract` <-> `Add`, `Divide` <-> `Multiply`) every 8 triggers.
    MirrorGates,
    /// Team-Up Ultimates charge 1.8x faster!
    TeamUpFrenzy,
    /// Extra Capture Relays spawn and captured relays reinforce 45% faster.
    RelayRush,
    /// Monolith has +30% HP & stronger boss attacks, with +40% Commits payout.
    HeavyMonolith,
}

impl StageMutator {
    pub const ALL: [StageMutator; 6] = [
        StageMutator::ZeroDayStorm,
        StageMutator::Overclock,
        StageMutator::MirrorGates,
        StageMutator::TeamUpFrenzy,
        StageMutator::RelayRush,
        StageMutator::HeavyMonolith,
    ];

    pub fn flag_name(self) -> &'static str {
        match self {
            StageMutator::ZeroDayStorm => "--zero-day-storm",
            StageMutator::Overclock => "--overclock",
            StageMutator::MirrorGates => "--mirror-gates",
            StageMutator::TeamUpFrenzy => "--teamup-frenzy",
            StageMutator::RelayRush => "--relay-rush",
            StageMutator::HeavyMonolith => "--heavy-monolith",
        }
    }

    pub fn short_desc(self) -> &'static str {
        match self {
            StageMutator::ZeroDayStorm => "Fast CVEs, 2x Patch Commits",
            StageMutator::Overclock => "Hyper Fire Rate & Speed",
            StageMutator::MirrorGates => "Gates Flip Polarity on Use",
            StageMutator::TeamUpFrenzy => "1.8x Team-Up Charge",
            StageMutator::RelayRush => "Bonus Rapid Capture Relays",
            StageMutator::HeavyMonolith => "+30% Boss HP, +40% Commits",
        }
    }
}

/// Temporary run-only roguelike perks ("Kernel Modules") drafted between Endless stages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KernelModule {
    /// +1 extra side Tux projectile per volley.
    ForkPipe,
    /// Auto-patches the first 2 Root2Shell hijack or XZ Backdoor hits per stage.
    EbpfShield,
    /// Friendly swarm gains +35% Max HP & +15% DPS.
    BorrowChecker,
    /// Team-Up Ultimates also fire an extra Rolling Tux squad & shockwave.
    DoubleSudo,
    /// Friendly speed +22% and `-O3` speed pad boosts last 2x longer.
    ZeroCopyCache,
    /// Every 3rd spawned friendly Tux starts Hardened (CVE-immune).
    LivepatchKernel,
    /// Multiplier & Add gates spawn +1 bonus clone per crossing.
    OvercommitAlloc,
    /// Power-Up durations +40% and Team-Up charge +30%.
    CronTurbo,
}

impl KernelModule {
    pub const ALL: [KernelModule; 8] = [
        KernelModule::ForkPipe,
        KernelModule::EbpfShield,
        KernelModule::BorrowChecker,
        KernelModule::DoubleSudo,
        KernelModule::ZeroCopyCache,
        KernelModule::LivepatchKernel,
        KernelModule::OvercommitAlloc,
        KernelModule::CronTurbo,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            KernelModule::ForkPipe => "mod: fork_pipe",
            KernelModule::EbpfShield => "mod: ebpf_shield",
            KernelModule::BorrowChecker => "mod: borrow_check",
            KernelModule::DoubleSudo => "mod: double_sudo",
            KernelModule::ZeroCopyCache => "mod: zero_copy",
            KernelModule::LivepatchKernel => "mod: hot_livepatch",
            KernelModule::OvercommitAlloc => "mod: overcommit",
            KernelModule::CronTurbo => "mod: cron_turbo",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            KernelModule::ForkPipe => "+1 extra Tux per volley",
            KernelModule::EbpfShield => "Auto-patch 2 CVE hits/stage",
            KernelModule::BorrowChecker => "+35% Swarm HP & +15% DPS",
            KernelModule::DoubleSudo => "Twin Team-Up shockwave + squad",
            KernelModule::ZeroCopyCache => "+22% Speed & 2x -O3 Pads",
            KernelModule::LivepatchKernel => "Every 3rd Tux spawns Hardened",
            KernelModule::OvercommitAlloc => "+1 bonus clone at positive gates",
            KernelModule::CronTurbo => "+40% Power-Up & +30% Charge",
        }
    }
}

/// Active Endless / Daily Build state (persists across consecutive stages inside a run).
#[derive(Resource, Debug, Clone, Default)]
pub struct EndlessRunState {
    pub active: bool,
    pub daily_mode: bool,
    pub seed: u64,
    /// 1-based depth inside Endless (1 == Stage 16, 5 == Stage 20 Mega-Boss, ...).
    pub depth: u32,
    pub biome: ArenaBiome,
    pub mutators: Vec<StageMutator>,
    pub loaded_modules: Vec<KernelModule>,
    /// 3 roguelike module choices offered on Endless Victory before launching the next stage.
    pub pending_draft: Option<[KernelModule; 3]>,
    /// Remaining eBPF auto-patch shield charges for the current stage.
    pub ebpf_shields_remaining: u8,
}

impl EndlessRunState {
    pub fn reset_campaign(&mut self, stage_1based: usize) {
        self.active = false;
        self.daily_mode = false;
        self.depth = 0;
        self.biome = ArenaBiome::for_stage(stage_1based);
        self.mutators.clear();
        self.loaded_modules.clear();
        self.pending_draft = None;
        self.ebpf_shields_remaining = 0;
    }

    pub fn start_run(&mut self, seed: u64, daily_mode: bool) {
        self.active = true;
        self.daily_mode = daily_mode;
        self.seed = seed;
        self.depth = 1;
        self.loaded_modules.clear();
        self.pending_draft = None;
        self.refresh_stage_shields();
    }

    pub fn module_count(&self, module: KernelModule) -> u32 {
        if !self.active {
            return 0;
        }
        self.loaded_modules.iter().filter(|&&m| m == module).count() as u32
    }

    pub fn has_mutator(&self, mutator: StageMutator) -> bool {
        self.active && self.mutators.contains(&mutator)
    }

    pub fn refresh_stage_shields(&mut self) {
        let stacks = self.module_count(KernelModule::EbpfShield);
        self.ebpf_shields_remaining = (stacks * 2).min(12) as u8;
    }

    pub fn fire_rate_mult(&self) -> f32 {
        if self.has_mutator(StageMutator::Overclock) {
            1.35
        } else {
            1.0
        }
    }

    pub fn speed_mult(&self) -> f32 {
        let mut mult = 1.0;
        if self.has_mutator(StageMutator::Overclock) {
            mult *= 1.25;
        }
        let zc = self.module_count(KernelModule::ZeroCopyCache);
        if zc > 0 {
            mult *= 1.0 + 0.22 * (zc as f32).min(3.0);
        }
        mult
    }

    pub fn hp_mult(&self) -> f32 {
        let bc = self.module_count(KernelModule::BorrowChecker);
        1.0 + 0.35 * (bc as f32).min(4.0)
    }

    pub fn dps_mult(&self) -> f32 {
        let bc = self.module_count(KernelModule::BorrowChecker);
        1.0 + 0.15 * (bc as f32).min(4.0)
    }

    pub fn charge_mult(&self) -> f32 {
        let mut mult = 1.0;
        if self.has_mutator(StageMutator::TeamUpFrenzy) {
            mult *= 1.8;
        }
        let ct = self.module_count(KernelModule::CronTurbo);
        if ct > 0 {
            mult *= 1.0 + 0.30 * (ct as f32).min(3.0);
        }
        mult
    }

    pub fn powerup_duration_mult(&self) -> f32 {
        let ct = self.module_count(KernelModule::CronTurbo);
        1.0 + 0.40 * (ct as f32).min(3.0)
    }

    pub fn extra_volley_projectiles(&self) -> usize {
        self.module_count(KernelModule::ForkPipe).min(3) as usize
    }

    pub fn bonus_gate_clones(&self) -> usize {
        self.module_count(KernelModule::OvercommitAlloc).min(3) as usize
    }

    pub fn commits_mult(&self) -> f32 {
        if self.has_mutator(StageMutator::HeavyMonolith) {
            1.40
        } else {
            1.0
        }
    }

    pub fn cve_commit_mult(&self) -> u32 {
        if self.has_mutator(StageMutator::ZeroDayStorm) {
            2
        } else {
            1
        }
    }

    /// Rolls 3 distinct Kernel Modules for the player to draft after an Endless Victory.
    pub fn roll_module_draft(&mut self) -> [KernelModule; 3] {
        let mix = self.seed ^ ((self.depth as u64).wrapping_mul(0x517C_C1B7_2722_0A95));
        let mut rng = ChaCha8Rng::seed_from_u64(mix);
        let mut pool = KernelModule::ALL.to_vec();
        let mut picks = [
            KernelModule::ForkPipe,
            KernelModule::EbpfShield,
            KernelModule::BorrowChecker,
        ];
        for slot in &mut picks {
            let idx = rng.random_range(0..pool.len());
            *slot = pool.swap_remove(idx);
        }
        self.pending_draft = Some(picks);
        picks
    }

    pub fn accept_draft_choice(&mut self, choice_idx: usize) -> Option<KernelModule> {
        let picks = self.pending_draft.take()?;
        let picked = picks[choice_idx.min(2)];
        self.loaded_modules.push(picked);
        Some(picked)
    }
}

/// Generated Endless stage bundle (level geometry + biome + rolled mutators).
#[derive(Debug, Clone)]
pub struct GeneratedEndlessStage {
    pub level: LevelDef,
    pub biome: ArenaBiome,
    pub mutators: Vec<StageMutator>,
    pub is_milestone_boss: bool,
}

/// Deterministically generates an Endless "Rolling Release" stage (`stage_1based >= 11`) with
/// rotating biomes, Kernel Flag mutators, milestone Mega-Bosses every 5th stage, and balanced
/// lane hazards/gates/relays/power-ups.
pub fn generate_endless_stage(
    stage_1based: usize,
    seed: u64,
    daily_mode: bool,
    season: SeasonId,
) -> GeneratedEndlessStage {
    let depth = stage_1based.saturating_sub(15).max(1);
    let stage_seed = seed
        ^ (depth as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ if daily_mode { 0xD411_0000_2026 } else { 0 };
    let mut rng = ChaCha8Rng::seed_from_u64(stage_seed);

    let biome = ArenaBiome::for_stage(stage_1based);
    let is_milestone_boss = depth.is_multiple_of(5);

    // Roll 1 mutator for depths 1..=3, 2 distinct mutators for depth >= 4.
    let mut mutator_pool = StageMutator::ALL.to_vec();
    let mutator_count = if depth >= 4 { 2 } else { 1 };
    let mut mutators = Vec::with_capacity(mutator_count);
    for _ in 0..mutator_count {
        let idx = rng.random_range(0..mutator_pool.len());
        mutators.push(mutator_pool.swap_remove(idx));
    }

    let has_zero_day = mutators.contains(&StageMutator::ZeroDayStorm);
    let has_overclock = mutators.contains(&StageMutator::Overclock);
    let has_relay_rush = mutators.contains(&StageMutator::RelayRush);
    let has_heavy = mutators.contains(&StageMutator::HeavyMonolith);

    let mut base_hp = 2400.0 + (depth as f32) * 320.0 + (depth as f32).powf(1.22) * 55.0;
    if is_milestone_boss {
        base_hp *= 1.35;
    }
    if has_heavy {
        base_hp *= 1.30;
    }

    let mut wave_interval = (3.4 - (depth as f32) * 0.05).clamp(1.75, 3.4);
    if has_overclock {
        wave_interval *= 0.80;
    }
    let wave_size = (5 + (depth / 3)).min(11) as u16;

    let mut cve_interval = (12.0 - (depth as f32) * 0.18).clamp(5.8, 12.0);
    if has_zero_day {
        cve_interval *= 0.60;
    }
    let regresshion_interval = (24.0 - (depth as f32) * 0.25).clamp(12.5, 24.0);

    let boss_modifier = if is_milestone_boss {
        BossModifier::MultiCveCitadel
    } else if has_heavy || depth.is_multiple_of(3) {
        if rng.random_bool(0.5) {
            BossModifier::HeartbleedLeak
        } else {
            BossModifier::Log4ShellShockwave
        }
    } else {
        BossModifier::None
    };

    // Build 3 gate bands from near-player (+Z) to near-base (-Z) with clear lanes.
    let mut gates = Vec::with_capacity(6);
    let mut next_gate_id: u8 = 0;

    // Band 1 (z ~ 7.0): starter multiplier + add/livepatch choice.
    let left_mult = rng.random_range(2..=3);
    let right_add = rng.random_range(3..=5);
    gates.push(GateSpec {
        id: next_gate_id,
        kind: GateKind::Multiply(left_mult),
        pos: [-3.1, 7.2],
        half_width: 2.35,
        sway_amplitude: if depth >= 3 { 0.85 } else { 0.0 },
        sway_speed: 1.0,
        phase: 0.0,
    });
    next_gate_id += 1;
    gates.push(GateSpec {
        id: next_gate_id,
        kind: if rng.random_bool(0.45) {
            GateKind::Livepatch
        } else {
            GateKind::Add(right_add)
        },
        pos: [3.1, 7.2],
        half_width: 2.35,
        sway_amplitude: if depth >= 3 { 0.85 } else { 0.0 },
        sway_speed: 1.0,
        phase: std::f32::consts::PI,
    });
    next_gate_id += 1;

    // Band 2 (z ~ 0.0): risk-reward Trojan XZ or hazard vs high multiplier.
    let hazard_left = rng.random_bool(0.5);
    let hazard_kind = if rng.random_bool(0.5) {
        GateKind::TrojanXz {
            disguised_mult: 3,
            cleansed: false,
        }
    } else if rng.random_bool(0.5) {
        GateKind::Subtract(rng.random_range(2..=4))
    } else {
        GateKind::Divide(2)
    };
    let reward_kind = GateKind::Multiply(rng.random_range(2..=4));
    gates.push(GateSpec {
        id: next_gate_id,
        kind: if hazard_left {
            hazard_kind
        } else {
            reward_kind
        },
        pos: [-3.2, 0.2],
        half_width: 2.3,
        sway_amplitude: 1.15,
        sway_speed: 1.25,
        phase: 0.4,
    });
    next_gate_id += 1;
    gates.push(GateSpec {
        id: next_gate_id,
        kind: if hazard_left {
            reward_kind
        } else {
            hazard_kind
        },
        pos: [3.2, 0.2],
        half_width: 2.3,
        sway_amplitude: 1.15,
        sway_speed: 1.25,
        phase: 3.5,
    });
    next_gate_id += 1;

    // Band 3 (z ~ -7.2): Livepatch + high multiplier near enemy base.
    gates.push(GateSpec {
        id: next_gate_id,
        kind: GateKind::Livepatch,
        pos: [-2.8, -7.2],
        half_width: 2.1,
        sway_amplitude: 1.3,
        sway_speed: 1.4,
        phase: 1.2,
    });
    next_gate_id += 1;
    gates.push(GateSpec {
        id: next_gate_id,
        kind: GateKind::Multiply(if is_milestone_boss { 4 } else { 3 }),
        pos: [2.8, -7.2],
        half_width: 2.1,
        sway_amplitude: 1.3,
        sway_speed: 1.4,
        phase: 4.3,
    });

    // Sliding iptables obstacles.
    let mut obstacles = Vec::new();
    let obs_count = if depth >= 4 { 2 } else { 1 };
    for i in 0..obs_count {
        let z = if i == 0 { 3.6 } else { -3.8 };
        let x = if i == 0 { 0.0 } else { -1.4 };
        obstacles.push(ObstacleSpec {
            kind: biome.default_obstacle_kind(),
            pos: [x, z],
            half_extents: [1.35, 0.42],
            sway_amplitude: 2.4,
            sway_speed: 1.1 + (i as f32) * 0.35,
            phase: (i as f32) * 2.1,
        });
    }

    // Rotating cron gears.
    let mut cron_gears = Vec::new();
    let gear_count = if depth >= 2 { 2 } else { 1 };
    for i in 0..gear_count {
        let side = if i == 0 { -3.4 } else { 3.4 };
        cron_gears.push(CronGearSpec {
            pos: [side, -3.4],
            radius: 1.15,
            spin_speed: if i == 0 { 2.4 } else { -2.4 },
        });
    }

    // `-O3` speed pads.
    let speed_pads = vec![
        SpeedPadSpec {
            pos: [if rng.random_bool(0.5) { -2.4 } else { 2.4 }, 3.8],
            half_extents: [1.4, 1.3],
            boost_mult: 1.55,
        },
        SpeedPadSpec {
            pos: [0.0, -3.2],
            half_extents: [1.5, 1.3],
            boost_mult: 1.6,
        },
    ];

    // Capture Relays (extra relay during --relay-rush).
    let mut relays = vec![RelaySpec {
        pos: [if rng.random_bool(0.5) { -3.8 } else { 3.8 }, -1.2],
        max_hp: 150.0 + (depth as f32) * 18.0,
    }];
    if has_relay_rush || is_milestone_boss {
        let other_x = -relays[0].pos[0];
        relays.push(RelaySpec {
            pos: [other_x, -5.2],
            max_hp: 165.0 + (depth as f32) * 18.0,
        });
    }

    // Power-Up crates (extra Golden Egg crate during Easter event!).
    let all_powerups = [
        PowerUpKind::NiceOverclock,
        PowerUpKind::TeeTwinStream,
        PowerUpKind::ChmodGiant,
        PowerUpKind::LivepatchDrop,
        PowerUpKind::IptablesFreeze,
        PowerUpKind::KillallPing,
    ];
    let mut crates = vec![
        PowerUpCrateSpec {
            kind: all_powerups[rng.random_range(0..all_powerups.len())],
            pos: [-4.4, 4.2],
            hp: 46.0 + (depth as f32) * 3.0,
        },
        PowerUpCrateSpec {
            kind: all_powerups[rng.random_range(0..all_powerups.len())],
            pos: [4.4, -2.6],
            hp: 52.0 + (depth as f32) * 3.0,
        },
    ];
    if season == SeasonId::Easter {
        crates.push(PowerUpCrateSpec {
            kind: PowerUpKind::LivepatchDrop,
            pos: [0.0, 2.0],
            hp: 36.0,
        });
    }

    let prefix = if daily_mode {
        "Daily Build"
    } else if is_milestone_boss {
        "MEGA-BOSS Rolling"
    } else {
        "Rolling Release"
    };
    let flag_summary = mutators
        .iter()
        .map(|m| m.flag_name())
        .collect::<Vec<_>>()
        .join(" ");

    let level = LevelDef {
        name: format!(
            "Stage {:02} — {} #{} [{} | {}]",
            stage_1based,
            prefix,
            depth,
            biome.display_name(),
            flag_summary
        ),
        base_name: if is_milestone_boss {
            format!("Citadel Kernel v6.{}", 10 + depth)
        } else {
            format!("Monolith Node #{depth}")
        },
        base_hp,
        wave_interval,
        wave_size,
        cve_interval,
        regresshion_interval,
        boss_modifier,
        gates,
        obstacles,
        crates,
        cron_gears,
        speed_pads,
        relays,
    };

    GeneratedEndlessStage {
        level,
        biome,
        mutators,
        is_milestone_boss,
    }
}
