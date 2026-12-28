use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::perks::RunPerkKind;
use super::units::{BossKind, EnemyAttackKind, Team, UnitKind};
use super::weapons::{PowerDownKind, PowerUpKind, WeaponKind};

/// Gameplay state for an active battle lane.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MatchState {
    #[default]
    Title,
    Playing,
    Paused,
    Victory,
    KernelPanic,
}

/// Core lane dimensions and performance guardrails.
#[derive(Resource, Debug, Clone)]
pub struct SimConfig {
    /// Half-width of the playable lane along X (`[-lane_half_width, +lane_half_width]`).
    pub lane_half_width: f32,
    /// Z coordinate of the player defense line / launcher (`+Z` is bottom, closer to camera).
    pub player_z: f32,
    /// Z coordinate of the enemy monolith base (`-Z` is top, further up the lane).
    pub enemy_base_z: f32,
    /// Maximum rendered swarm entities per team before merging excess spawns into super-units.
    pub max_units_per_team: usize,
    /// Fixed simulation rate in Hz (render FPS runs independently at 60-240+ Hz via interpolation).
    pub fixed_hz: f64,
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            lane_half_width: 7.0,
            player_z: 14.0,
            enemy_base_z: -16.0,
            max_units_per_team: 450,
            fixed_hz: 60.0,
        }
    }
}

/// Unified player intent written by input adapters (touch, mouse, keyboard, gamepad).
#[derive(Resource, Debug, Default, Clone)]
pub struct PlayerInputState {
    /// Optional target X in world lane coordinates (e.g., from pointer/touch drag).
    pub pointer_target_x: Option<f32>,
    /// Horizontal axis `[-1.0, 1.0]` (e.g., keyboard A/D or gamepad stick).
    pub move_axis: f32,
    /// Whether the player is holding fire.
    pub firing: bool,
    /// One-shot trigger to unleash the Hero / Team-Up Ultimate when charged.
    pub trigger_ultimate: bool,
    /// One-shot trigger to raise the Active Energy Shield when off cooldown.
    pub trigger_shield: bool,
    /// Optional click/tap lane coordinate to launch a tactical Fork-Bomb.
    pub throw_bomb_target: Option<Vec2>,
    /// One-shot trigger to auto-throw a Fork-Bomb at the densest enemy cluster.
    pub throw_bomb_auto: bool,
    /// One-shot trigger to sideline and rescue an in-lane civilian car.
    pub rescue_car: bool,
}

/// Unlockable Package Manager Launchers with distinct firing profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum LauncherKind {
    #[default]
    AptCannon,
    PacmanBlaster,
    CargoCatapult,
    NixLauncher,
    FlatpakTwin,
}

impl LauncherKind {
    pub const ALL: [LauncherKind; 5] = [
        LauncherKind::AptCannon,
        LauncherKind::PacmanBlaster,
        LauncherKind::CargoCatapult,
        LauncherKind::NixLauncher,
        LauncherKind::FlatpakTwin,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            LauncherKind::AptCannon => "apt-cannon",
            LauncherKind::PacmanBlaster => "pacman-blaster",
            LauncherKind::CargoCatapult => "cargo-catapult",
            LauncherKind::NixLauncher => "nix-launcher",
            LauncherKind::FlatpakTwin => "flatpak-twin",
        }
    }

    pub fn unlock_cost(self) -> u32 {
        match self {
            LauncherKind::AptCannon => 0,
            LauncherKind::PacmanBlaster => 150,
            LauncherKind::CargoCatapult => 220,
            LauncherKind::NixLauncher => 280,
            LauncherKind::FlatpakTwin => 360,
        }
    }

    pub fn fire_rate_mult(self) -> f32 {
        match self {
            LauncherKind::AptCannon => 1.0,
            LauncherKind::PacmanBlaster => 1.38,
            LauncherKind::CargoCatapult => 0.78,
            LauncherKind::NixLauncher => 0.58,
            LauncherKind::FlatpakTwin => 0.85,
        }
    }

    pub fn hp_mult(self) -> f32 {
        match self {
            LauncherKind::CargoCatapult => 1.45,
            _ => 1.0,
        }
    }

    /// Relative X offsets per shot fired by this launcher.
    pub fn volley_offsets(self) -> &'static [f32] {
        match self {
            LauncherKind::AptCannon | LauncherKind::PacmanBlaster | LauncherKind::CargoCatapult => {
                &[0.0]
            }
            LauncherKind::NixLauncher => &[-0.55, 0.0, 0.55],
            LauncherKind::FlatpakTwin => &[-0.65, 0.65],
        }
    }
}

/// Choose your Linux Editor Path for distinct tactical playstyle bonuses!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum EditorPath {
    /// `:wq` Precision — +22% Weapon Damage & +1 extra Railgun pierce!
    Vim,
    /// `^X` Beginner-Friendly & Resilient — +2 Starting Tuxes & +30% Livepatch shield duration!
    #[default]
    Nano,
    /// `M-x` Extensible OS — +35% Power-Up duration & +25% Team-Up Ultimate charge!
    Emacs,
}

impl EditorPath {
    pub const ALL: [EditorPath; 3] = [EditorPath::Nano, EditorPath::Vim, EditorPath::Emacs];

    pub fn display_name(self) -> &'static str {
        match self {
            EditorPath::Vim => "Vim (:wq)",
            EditorPath::Nano => "Nano (^X)",
            EditorPath::Emacs => "Emacs (M-x)",
        }
    }

    pub fn bonus_desc(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (EditorPath::Vim, true) => "+22% Waffenschaden & +1 Pierce (Präzision)",
            (EditorPath::Vim, false) => "+22% Weapon Damage & +1 Pierce (Precision)",
            (EditorPath::Nano, true) => "+2 Start-Tux & +30% Livepatch-Schild (Robust)",
            (EditorPath::Nano, false) => "+2 Starting Tuxes & +30% Livepatch Shield",
            (EditorPath::Emacs, true) => "+35% Power-Up Dauer & +25% Team-Up Charge",
            (EditorPath::Emacs, false) => "+35% Power-Up Duration & +25% Team-Up Charge",
        }
    }
}

/// 6-Slice Linux Distro Chooser Wheel granting distinct run bonuses!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DistroKind {
    #[default]
    Ubuntu,
    Arch,
    Debian,
    Fedora,
    NixOs,
    Gentoo,
}

impl DistroKind {
    pub const ALL: [DistroKind; 6] = [
        DistroKind::Ubuntu,
        DistroKind::Arch,
        DistroKind::Debian,
        DistroKind::Fedora,
        DistroKind::NixOs,
        DistroKind::Gentoo,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            DistroKind::Ubuntu => "Ubuntu",
            DistroKind::Arch => "Arch Linux",
            DistroKind::Debian => "Debian",
            DistroKind::Fedora => "Fedora",
            DistroKind::NixOs => "NixOS",
            DistroKind::Gentoo => "Gentoo",
        }
    }

    pub fn accent_rgba(self) -> [u8; 4] {
        match self {
            DistroKind::Ubuntu => [233, 84, 32, 255],
            DistroKind::Arch => [23, 147, 209, 255],
            DistroKind::Debian => [215, 10, 83, 255],
            DistroKind::Fedora => [60, 110, 224, 255],
            DistroKind::NixOs => [126, 186, 228, 255],
            DistroKind::Gentoo => [138, 92, 214, 255],
        }
    }

    pub fn bonus_desc(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (DistroKind::Ubuntu, true) => "+20% Commits & schnellere Squad-Verstärkung",
            (DistroKind::Ubuntu, false) => "+20% Commits & faster Squad reinforcement",
            (DistroKind::Arch, true) => "+20% Feuerrate (Rolling Release Speed!)",
            (DistroKind::Arch, false) => "+20% Fire Rate (Rolling Release speed!)",
            (DistroKind::Debian, true) => "-35% Power-Down Dauer & +1 Start-Tux (Rock Solid)",
            (DistroKind::Debian, false) => "-35% Power-Down duration & +1 Starting Tux",
            (DistroKind::Fedora, true) => "+30% häufigere Weapon-Crates (Cutting Edge)",
            (DistroKind::Fedora, false) => "30% faster Weapon Crate drops (Cutting Edge)",
            (DistroKind::NixOs, true) => "+1 Extra-Tux an jedem blauen Gate (Reproducible)",
            (DistroKind::NixOs, false) => "+1 extra Tux on every blue gate (Reproducible)",
            (DistroKind::Gentoo, true) => "+15% Schaden & +18% Projektil-Speed (-O3)",
            (DistroKind::Gentoo, false) => "+15% Damage & +18% Bolt Speed (-O3 Compiled)",
        }
    }
}

/// Player-selectable difficulty tier for universal approachability (Relaxed -> Standard -> Root Mode).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DifficultyMode {
    /// Forgiving speed & enemy HP, gentle debuffs — ideal for casual or younger players.
    Relaxed,
    /// Balanced classic arcade challenge (default).
    #[default]
    Standard,
    /// Faster waves, tougher enemies, +35% Commits bonus for veterans!
    RootMode,
}

impl DifficultyMode {
    pub fn next(self) -> Self {
        match self {
            DifficultyMode::Relaxed => DifficultyMode::Standard,
            DifficultyMode::Standard => DifficultyMode::RootMode,
            DifficultyMode::RootMode => DifficultyMode::Relaxed,
        }
    }

    pub fn display_name(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (DifficultyMode::Relaxed, true) => "Entspannt",
            (DifficultyMode::Relaxed, false) => "Relaxed",
            (DifficultyMode::Standard, _) => "Standard",
            (DifficultyMode::RootMode, true) => "Root-Modus (Schwer)",
            (DifficultyMode::RootMode, false) => "Root Mode (Hard)",
        }
    }

    pub fn enemy_hp_mult(self) -> f32 {
        match self {
            DifficultyMode::Relaxed => 0.85,
            DifficultyMode::Standard => 1.35,
            DifficultyMode::RootMode => 2.15,
        }
    }

    pub fn enemy_speed_mult(self) -> f32 {
        match self {
            DifficultyMode::Relaxed => 0.88,
            DifficultyMode::Standard => 1.05,
            DifficultyMode::RootMode => 1.24,
        }
    }

    pub fn spawn_rate_mult(self) -> f32 {
        match self {
            DifficultyMode::Relaxed => 0.90,
            DifficultyMode::Standard => 1.25,
            DifficultyMode::RootMode => 1.60,
        }
    }

    pub fn counterfire_rate_mult(self) -> f32 {
        match self {
            DifficultyMode::Relaxed => 0.70,
            DifficultyMode::Standard => 1.0,
            DifficultyMode::RootMode => 1.45,
        }
    }

    pub fn debuff_mult(self) -> f32 {
        match self {
            DifficultyMode::Relaxed => 0.60,
            DifficultyMode::Standard => 1.0,
            DifficultyMode::RootMode => 1.35,
        }
    }

    pub fn commits_mult(self) -> f32 {
        match self {
            DifficultyMode::Relaxed => 0.90,
            DifficultyMode::Standard => 1.0,
            DifficultyMode::RootMode => 1.50,
        }
    }
}

fn default_level_one() -> u8 {
    1
}

/// Persistent Repository Upgrades + chosen Editor Path, Distro Wheel & Difficulty tier.
#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct RepositoryUpgrades {
    pub fire_rate_level: u8,
    pub unit_hp_level: u8,
    pub powerup_duration_level: u8,
    #[serde(default = "default_level_one")]
    pub garrison_level: u8,
    #[serde(default)]
    pub editor_path: EditorPath,
    #[serde(default)]
    pub active_distro: DistroKind,
    #[serde(default)]
    pub difficulty: DifficultyMode,
    pub selected_launcher: LauncherKind,
    pub unlocked_launchers: Vec<LauncherKind>,
}

impl Default for RepositoryUpgrades {
    fn default() -> Self {
        Self {
            fire_rate_level: 1,
            unit_hp_level: 1,
            powerup_duration_level: 1,
            garrison_level: 1,
            editor_path: EditorPath::Nano,
            active_distro: DistroKind::Ubuntu,
            difficulty: DifficultyMode::Standard,
            selected_launcher: LauncherKind::AptCannon,
            unlocked_launchers: vec![LauncherKind::AptCannon],
        }
    }
}

impl RepositoryUpgrades {
    pub fn fire_rate_mult(&self) -> f32 {
        let distro = if self.active_distro == DistroKind::Arch {
            1.20
        } else {
            1.0
        };
        (1.0 + (self.fire_rate_level.saturating_sub(1) as f32) * 0.12)
            * self.selected_launcher.fire_rate_mult()
            * distro
    }

    pub fn unit_hp_mult(&self) -> f32 {
        let editor = if self.editor_path == EditorPath::Vim {
            1.22
        } else {
            1.0
        };
        let distro = if self.active_distro == DistroKind::Gentoo {
            1.15
        } else {
            1.0
        };
        (1.0 + (self.unit_hp_level.saturating_sub(1) as f32) * 0.14)
            * self.selected_launcher.hp_mult()
            * editor
            * distro
    }

    pub fn powerup_duration_mult(&self) -> f32 {
        let editor = if self.editor_path == EditorPath::Emacs {
            1.35
        } else {
            1.0
        };
        (1.0 + (self.powerup_duration_level.saturating_sub(1) as f32) * 0.18) * editor
    }

    pub fn charge_rate_mult(&self) -> f32 {
        if self.editor_path == EditorPath::Emacs {
            1.25
        } else {
            1.0
        }
    }

    pub fn bolt_speed_mult(&self) -> f32 {
        if self.active_distro == DistroKind::Gentoo {
            1.18
        } else {
            1.0
        }
    }

    pub fn debuff_duration_mult(&self) -> f32 {
        let distro = if self.active_distro == DistroKind::Debian {
            0.65
        } else {
            1.0
        };
        distro * self.difficulty.debuff_mult()
    }

    pub fn weapon_drop_interval_mult(&self) -> f32 {
        if self.active_distro == DistroKind::Fedora {
            0.70
        } else {
            1.0
        }
    }

    pub fn commits_bonus_mult(&self) -> f32 {
        let distro = if self.active_distro == DistroKind::Ubuntu {
            1.20
        } else {
            1.0
        };
        distro * self.difficulty.commits_mult()
    }

    pub fn enemy_hp_mult(&self) -> f32 {
        self.difficulty.enemy_hp_mult()
    }

    pub fn enemy_speed_mult(&self) -> f32 {
        self.difficulty.enemy_speed_mult()
    }

    pub fn bonus_gate_tux(&self) -> usize {
        if self.active_distro == DistroKind::NixOs {
            1
        } else {
            0
        }
    }

    pub fn extra_pierce(&self) -> u8 {
        if self.editor_path == EditorPath::Vim {
            1
        } else {
            0
        }
    }

    pub fn shield_duration_mult(&self) -> f32 {
        if self.editor_path == EditorPath::Nano {
            1.30
        } else {
            1.0
        }
    }

    pub fn starting_defenders(&self) -> usize {
        let editor_bonus = if self.editor_path == EditorPath::Nano {
            2
        } else {
            0
        };
        let distro_bonus = if self.active_distro == DistroKind::Debian {
            1
        } else {
            0
        };
        (4 + self.garrison_level.saturating_sub(1) as usize + editor_bonus + distro_bonus).min(11)
    }

    pub fn upgrade_cost(current_level: u8) -> u32 {
        60 + (current_level as u32) * 45
    }
}

/// Content shown inside the centered coin-flip 5-second wave pause showcase popup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShowcaseKind {
    Weapon(WeaponKind),
    Boss(BossKind),
}

/// Temporarily pauses the simulation wave for 5 seconds when equipping a new weapon or facing
/// a Stage Boss, displaying a centered coin-flip zoom-in card with a circular countdown ring.
#[derive(Resource, Debug, Clone)]
pub struct ShowcasePause {
    pub active: bool,
    pub kind: Option<ShowcaseKind>,
    pub remaining: f32,
    pub duration: f32,
    pub age: f32,
}

impl Default for ShowcasePause {
    fn default() -> Self {
        Self {
            active: false,
            kind: None,
            remaining: 0.0,
            duration: 5.0,
            age: 0.0,
        }
    }
}

impl ShowcasePause {
    pub fn trigger(&mut self, kind: ShowcaseKind, duration: f32) {
        self.active = true;
        self.kind = Some(kind);
        self.duration = duration.max(1.0);
        self.remaining = self.duration;
        self.age = 0.0;
    }

    pub fn dismiss(&mut self) {
        self.active = false;
        self.remaining = 0.0;
    }
}

/// Track match stats and soft currency earned during a stage.
#[derive(Resource, Debug, Clone, Default)]
pub struct MatchStats {
    pub level_index: usize,
    pub stage_name: String,
    pub friendly_spawned: u32,
    pub enemies_defeated: u32,
    pub cves_neutralized: u32,
    pub civilians_rescued: u32,
    pub relays_captured: u32,
    pub crates_opened: u32,
    pub peak_friendly_swarm: u32,
    pub root2shell_hijacks: u32,
    pub boss_stage: bool,
    pub commits_earned: u32,
    pub powerdowns_hit: u32,
    pub stars_earned: u8,
    pub flow_streak: u32,
    pub teamup_damage_dealt: f32,
    pub teamup_kills: u32,
    pub teamup_activations: u32,
    pub elapsed_secs: f32,
    pub last_advisory: Option<String>,
    pub advisory_timer: f32,
    /// Distinct enemy & boss kinds encountered during the current stage for the post-stage mini showroom.
    pub stage_enemies: Vec<UnitKind>,
    /// Distinct weapons gathered during the current stage for the post-stage mini weapons bar.
    pub stage_weapons: Vec<WeaponKind>,
}

impl MatchStats {
    /// Active Flow Combo multiplier (1x -> 2x -> 3x -> 4x) from chaining kills & dodging Boss strikes!
    pub fn flow_mult(&self) -> u32 {
        if self.flow_streak >= 45 {
            4
        } else if self.flow_streak >= 25 {
            3
        } else if self.flow_streak >= 10 {
            2
        } else {
            1
        }
    }
}

/// Buffered simulation events consumed by `tuxfighter_app` for UI banners, VFX, and audio.
#[derive(Message, Debug, Clone)]
pub enum SimFeedback {
    UnitFired {
        pos: Vec2,
        weapon: WeaponKind,
    },
    EnemyFired {
        pos: Vec2,
        kind: EnemyAttackKind,
    },
    ProjectileHit {
        pos: Vec2,
        positive: bool,
    },
    GateTriggered {
        pos: Vec2,
        label: String,
        positive: bool,
    },
    PowerUpActivated {
        kind: PowerUpKind,
        pos: Vec2,
    },
    WeaponEquipped {
        kind: WeaponKind,
        pos: Vec2,
    },
    PowerDownHit {
        kind: PowerDownKind,
        pos: Vec2,
    },
    BossSpawned {
        kind: BossKind,
    },
    RelayCaptured {
        pos: Vec2,
    },
    TeamUpUnleashed {
        title: String,
        team_up: Option<crate::heroes::TeamUpKind>,
    },
    ShieldActivated {
        pos: Vec2,
    },
    CveAdvisory {
        cve_id: String,
        headline: String,
    },
    CveNeutralized {
        pos: Vec2,
    },
    UnitDefeated {
        pos: Vec2,
        team: Team,
        kind: UnitKind,
        weapon: Option<WeaponKind>,
    },
    DefenderClash {
        defender_pos: Vec2,
        enemy_pos: Vec2,
        defender_fell: bool,
    },
    DefenderDeployed {
        pos: Vec2,
    },
    BaseDamaged {
        remaining_hp: f32,
        max_hp: f32,
    },
    ObstacleDestroyed {
        pos: Vec2,
        half_extents: Vec2,
        kind: super::world::ObstacleKind,
    },
    BossDefeatedSlowMo {
        pos: Vec2,
    },
    BarrelExploded {
        pos: Vec2,
        radius: f32,
    },
    LootBugCaught {
        pos: Vec2,
        commits: u32,
    },
    OverdriveTriggered,
    BossShieldBroken {
        pos: Vec2,
    },
    GateUpgraded {
        pos: Vec2,
        label: String,
    },
    PerkPicked {
        kind: RunPerkKind,
    },
    ForkBombDetonated {
        pos: Vec2,
        radius: f32,
        secondary: bool,
    },
    BoltOverclocked {
        pos: Vec2,
    },
    CivilianCarRescued {
        pos: Vec2,
        passengers: u8,
        commits: u32,
    },
    RelayTurretFired {
        from: Vec2,
        to: Vec2,
    },
    RelaySupplyDrop {
        pos: Vec2,
        commits: u32,
    },
}

/// Interactive 45-second playable warm-up lane (Stage 0: First Boot) so new players learn
/// steering, blue gates, weapon crates, and firewall breaches by doing — zero text walls!
#[derive(Resource, Debug, Clone, Default)]
pub struct TutorialState {
    pub active: bool,
    /// 0 = Steer Tux left/right, 1 = Grab +3 Blue Gate, 2 = Grab 3-Way Weapon, 3 = Smash Wall, 4 = Done!
    pub step: u8,
    pub step_timer: f32,
    pub steered_distance: f32,
    pub spawned_for_step: bool,
    pub completed: bool,
}

impl TutorialState {
    pub fn start(&mut self) {
        self.active = true;
        self.step = 0;
        self.step_timer = 0.0;
        self.steered_distance = 0.0;
        self.spawned_for_step = false;
        self.completed = false;
    }

    pub fn stop(&mut self) {
        self.active = false;
        self.step = 0;
        self.step_timer = 0.0;
        self.steered_distance = 0.0;
        self.spawned_for_step = false;
        self.completed = false;
    }
}

/// Controls tactile combat juice: brief hitstop freeze-frames on heavy impacts and dramatic
/// Boss-defeat slow-motion before the Victory screen appears!
#[derive(Resource, Debug, Clone, Default)]
pub struct ImpactJuice {
    /// > 0.0 briefly freezes combat simulation (~25-35ms) for punchy heavy hits.
    pub hitstop_timer: f32,
    /// > 0.0 slows down simulation ticks after defeating the final Boss before Victory triggers.
    pub victory_slowmo_timer: f32,
    pub pending_victory: bool,
    pub slowmo_accumulator: f32,
}

impl ImpactJuice {
    pub fn reset(&mut self) {
        self.hitstop_timer = 0.0;
        self.victory_slowmo_timer = 0.0;
        self.pending_victory = false;
        self.slowmo_accumulator = 0.0;
    }
}
