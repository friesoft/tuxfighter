use bevy::prelude::*;
use serde::{Deserialize, Serialize};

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
            DifficultyMode::Relaxed => 0.72,
            DifficultyMode::Standard => 1.0,
            DifficultyMode::RootMode => 1.32,
        }
    }

    pub fn enemy_speed_mult(self) -> f32 {
        match self {
            DifficultyMode::Relaxed => 0.80,
            DifficultyMode::Standard => 1.0,
            DifficultyMode::RootMode => 1.18,
        }
    }

    pub fn debuff_mult(self) -> f32 {
        match self {
            DifficultyMode::Relaxed => 0.55,
            DifficultyMode::Standard => 1.0,
            DifficultyMode::RootMode => 1.25,
        }
    }

    pub fn commits_mult(self) -> f32 {
        match self {
            DifficultyMode::Relaxed => 0.90,
            DifficultyMode::Standard => 1.0,
            DifficultyMode::RootMode => 1.35,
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

/// 2D XZ simulation position with previous-tick snapshot for smooth >60 FPS interpolation.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct SimPosition {
    pub current: Vec2,
    pub previous: Vec2,
}

impl SimPosition {
    pub fn new(pos: Vec2) -> Self {
        Self {
            current: pos,
            previous: pos,
        }
    }

    pub fn snapshot(&mut self) {
        self.previous = self.current;
    }

    pub fn interpolated(&self, alpha: f32) -> Vec2 {
        self.previous.lerp(self.current, alpha.clamp(0.0, 1.0))
    }
}

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct SimVelocity(pub Vec2);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Team {
    Friendly,
    Enemy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeroId {
    CuteTux,
    Ferris,
    Konqi,
    Gopher,
    Wilber,
    Beastie,
}

impl HeroId {
    pub const ALL: [HeroId; 6] = [
        HeroId::CuteTux,
        HeroId::Ferris,
        HeroId::Konqi,
        HeroId::Gopher,
        HeroId::Wilber,
        HeroId::Beastie,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            HeroId::CuteTux => "Cute Tux",
            HeroId::Ferris => "Ferris",
            HeroId::Konqi => "Konqi",
            HeroId::Gopher => "Gopher",
            HeroId::Wilber => "Wilber",
            HeroId::Beastie => "Beastie",
        }
    }

    pub fn unlock_cost(self) -> u32 {
        match self {
            HeroId::CuteTux | HeroId::Ferris => 0,
            HeroId::Konqi => 180,
            HeroId::Gopher => 240,
            HeroId::Wilber => 300,
            HeroId::Beastie => 420,
        }
    }
}

/// Distinct animated 3D mobile final-wave Boss archetypes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum BossKind {
    #[default]
    SpiderMech,
    DrmTitan,
    Root2ShellOverlord,
}

impl BossKind {
    pub fn display_name(self) -> &'static str {
        match self {
            BossKind::SpiderMech => "Crimson Spider-Mech",
            BossKind::DrmTitan => "DRM Padlock Titan",
            BossKind::Root2ShellOverlord => "Root2Shell Overlord",
        }
    }

    pub fn for_stage(stage_1based: usize) -> Self {
        match stage_1based % 3 {
            1 => BossKind::SpiderMech,
            2 => BossKind::DrmTitan,
            _ => BossKind::Root2ShellOverlord,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UnitKind {
    MiniTux,
    RollingTux,
    MiniFerris,
    CompiledTank,
    Champion(HeroId),
    TelemetryDrone,
    DrmLock,
    BloatwareCube,
    /// Towering mid-wave armored juggernaut that pushes relentlessly down the lane.
    KernelOgre,
    /// Animated mobile 3D Boss spawned on the final wave of every stage.
    Boss(BossKind),
    /// CVE-2026-145930: unprivileged `uid=1000` unit that escalates on gate/unhardened contact.
    DirtyWrapUnpriv,
    /// CVE-2026-145930: escalated `uid=0` armored brute.
    DirtyWrapRoot,
    /// CVE-2025-55182 / *2Shell family RCE hijacker elite.
    Root2ShellElite,
    /// CVE-2026-98432: fragile TCP Use-After-Free glitch echo.
    UafEcho,
}

#[derive(Component, Debug, Clone)]
pub struct SwarmUnit {
    pub team: Team,
    pub kind: UnitKind,
    pub hp: f32,
    pub max_hp: f32,
    pub dps: f32,
    pub speed: f32,
    pub radius: f32,
    /// Merged stack count when swarm cap compression kicks in.
    pub strength: u16,
    /// Granted by Livepatch/AppArmor gates, power-ups, or Rust-in-the-Kernel synergy.
    pub hardened: bool,
    /// Bitmask of gate IDs already crossed to guarantee idempotent multiplication.
    pub passed_gates: u64,
    /// Cooldown timer for elite CVE special attacks (e.g., Root2Shell hijack pulse).
    pub special_cooldown: f32,
    /// Remaining `-O3` speed pad boost duration in seconds.
    pub speed_boost_timer: f32,
    /// Visual bounce phase seed for smooth procedural waddle.
    pub anim_phase: f32,
    /// > 0.0 right after a Team-Up Champion fires or lunges, driving 3D attack animations.
    pub attack_anim_timer: f32,
    /// Optional active duration in seconds (> 0.0 for Team-Up Mates; 0.0 = unlimited).
    pub lifetime: f32,
    /// > 0.0 while chilled by Cryo Rounds perk (-50% movement speed).
    pub chill_timer: f32,
}

impl SwarmUnit {
    pub fn spawn_stats(team: Team, kind: UnitKind, hardened: bool, anim_phase: f32) -> Self {
        let (hp, dps, speed, radius) = match kind {
            UnitKind::MiniTux => (24.0, 14.0, 5.4, 0.36),
            UnitKind::RollingTux => (18.0, 15.0, 6.8, 0.32),
            UnitKind::MiniFerris => (28.0, 22.0, 5.8, 0.38),
            UnitKind::CompiledTank => (70.0, 20.0, 4.0, 0.50),
            UnitKind::Champion(_) => (320.0, 38.0, 5.4, 0.88),
            UnitKind::TelemetryDrone => (34.0, 14.0, 5.0, 0.35),
            UnitKind::DrmLock => (58.0, 18.0, 4.3, 0.42),
            UnitKind::BloatwareCube => (145.0, 26.0, 3.25, 0.58),
            UnitKind::KernelOgre => (285.0, 40.0, 2.45, 0.92),
            UnitKind::Boss(_) => (1650.0, 70.0, 1.05, 1.85),
            UnitKind::DirtyWrapUnpriv => (32.0, 12.0, 5.1, 0.32),
            UnitKind::DirtyWrapRoot => (230.0, 46.0, 3.6, 0.70),
            UnitKind::Root2ShellElite => (260.0, 36.0, 3.4, 0.74),
            UnitKind::UafEcho => (20.0, 14.0, 6.0, 0.28),
        };
        Self {
            team,
            kind,
            hp,
            max_hp: hp,
            dps,
            speed,
            radius,
            strength: 1,
            hardened,
            passed_gates: 0,
            special_cooldown: if matches!(kind, UnitKind::Champion(_)) {
                0.25
            } else {
                2.5
            },
            speed_boost_timer: 0.0,
            anim_phase,
            attack_anim_timer: 0.0,
            lifetime: if team == Team::Friendly && matches!(kind, UnitKind::Champion(_)) {
                14.0
            } else {
                0.0
            },
            chill_timer: 0.0,
        }
    }

    pub fn effective_dps(&self) -> f32 {
        self.dps * self.strength as f32
    }

    pub fn merge_power(&mut self, extra_strength: u16) {
        let add = extra_strength.max(1);
        let new_strength = self.strength.saturating_add(add).min(64);
        let delta = new_strength - self.strength;
        if delta > 0 {
            let per_unit_hp = self.max_hp / self.strength.max(1) as f32;
            self.strength = new_strength;
            self.max_hp += per_unit_hp * delta as f32;
            self.hp += per_unit_hp * delta as f32;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GateKind {
    Multiply(u16),
    Add(u16),
    Subtract(u16),
    Divide(u16),
    Livepatch,
    /// Disguised XZ Backdoor (`CVE-2024-3094`) gate; spawns backdoor enemies unless cleansed.
    TrojanXz {
        disguised_mult: u16,
        cleansed: bool,
    },
}

impl GateKind {
    pub fn label(self, repainted_friendly: bool) -> String {
        if repainted_friendly {
            return match self {
                GateKind::Subtract(n) => format!("+{n} CANVAS"),
                GateKind::Divide(n) => format!("x{n} CANVAS"),
                _ => self.label(false),
            };
        }
        match self {
            GateKind::Multiply(n) => format!("| fork x{n}"),
            GateKind::Add(n) => format!("--jobs +{n}"),
            GateKind::Subtract(n) => format!("rm -rf -{n}"),
            GateKind::Divide(n) => format!("OOM /{n}"),
            GateKind::Livepatch => "LIVEPATCH".to_string(),
            GateKind::TrojanXz {
                disguised_mult,
                cleansed,
            } => {
                if cleansed {
                    format!("PATCHED x{disguised_mult}")
                } else {
                    format!("| xz x{disguised_mult}?")
                }
            }
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct Gate {
    pub id: u8,
    pub kind: GateKind,
    pub half_width: f32,
    pub depth: f32,
    pub origin_x: f32,
    pub sway_amplitude: f32,
    pub sway_speed: f32,
    pub phase: f32,
    /// Downward vertical scroll speed (+Z units/sec). Set > 0 for scrolling lane runner gates.
    pub scroll_speed: f32,
    /// Damage accumulated from player plasma bolts (upgrades red/add gates & cleanses XZ gates).
    pub hit_accumulator: f32,
    /// Optional row pair group ID (> 0) so picking left/right gate cleanly vanishes its paired sibling.
    pub row_group: u16,
    /// > 0.0 when Cute Tux + Wilber's Open Canvas temporarily flips red gates friendly.
    pub repainted_timer: f32,
    /// Brief visual pulse timer when shot or triggered.
    pub pulse_timer: f32,
    /// Crossing counter used by the Endless `--mirror-gates` mutator to flip polarity.
    pub trigger_count: u16,
}

/// Mid-run weapons obtainable from scrolling Weapon Crates — from weak starter/ping drops
/// to devastating heavy Linux weaponry!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum WeaponKind {
    /// Weak rapid ping blaster — light per-bolt damage.
    PingPistol,
    /// Balanced default starter blaster.
    #[default]
    ShPeaShooter,
    /// Mid-tier 3-way fan shotgun (`grep -E`).
    GrepTriSpread,
    /// Mid-high piercing railgun (`gcc -O3`) punching through 3 enemies in a line!
    GccRailgun,
    /// Strong high-cadence twin rotary cannon (`systemd`).
    SystemdMinigun,
    /// Rare devastating explosive plasma cannon (`rm -rf`) with AoE splash damage!
    RmRfPlasma,
}

impl WeaponKind {
    pub fn tier(self) -> u8 {
        match self {
            WeaponKind::PingPistol => 0,
            WeaponKind::ShPeaShooter => 1,
            WeaponKind::GrepTriSpread => 2,
            WeaponKind::GccRailgun => 3,
            WeaponKind::SystemdMinigun => 4,
            WeaponKind::RmRfPlasma => 5,
        }
    }

    pub fn downgrade(self) -> Self {
        match self {
            WeaponKind::PingPistol => WeaponKind::PingPistol,
            WeaponKind::ShPeaShooter => WeaponKind::PingPistol,
            WeaponKind::GrepTriSpread => WeaponKind::ShPeaShooter,
            WeaponKind::GccRailgun => WeaponKind::GrepTriSpread,
            WeaponKind::SystemdMinigun => WeaponKind::GccRailgun,
            WeaponKind::RmRfPlasma => WeaponKind::SystemdMinigun,
        }
    }

    pub fn damage_mult(self) -> f32 {
        match self {
            WeaponKind::PingPistol => 0.62,
            WeaponKind::ShPeaShooter => 0.92,
            WeaponKind::GrepTriSpread => 0.85,
            WeaponKind::GccRailgun => 1.65,
            WeaponKind::SystemdMinigun => 1.08,
            WeaponKind::RmRfPlasma => 2.55,
        }
    }

    pub fn fire_rate_mult(self) -> f32 {
        match self {
            WeaponKind::PingPistol => 1.12,
            WeaponKind::ShPeaShooter => 1.0,
            WeaponKind::GrepTriSpread => 0.84,
            WeaponKind::GccRailgun => 0.68,
            WeaponKind::SystemdMinigun => 1.62,
            WeaponKind::RmRfPlasma => 0.52,
        }
    }

    /// Relative X velocity angles (units/sec sideways drift) for spread shots.
    pub fn spread_vx(self) -> &'static [f32] {
        match self {
            WeaponKind::GrepTriSpread => &[-6.8, 0.0, 6.8],
            WeaponKind::SystemdMinigun => &[-1.6, 1.6],
            _ => &[0.0],
        }
    }

    /// Number of extra enemies each bolt can pierce through after the first hit.
    pub fn pierce_count(self) -> u8 {
        match self {
            WeaponKind::GccRailgun => 2,
            _ => 0,
        }
    }

    /// Splash AoE damage radius on impact (> 0 for `rm -rf` Plasma Cannon).
    pub fn splash_radius(self) -> f32 {
        match self {
            WeaponKind::RmRfPlasma => 2.55,
            _ => 0.0,
        }
    }

    /// Short uppercase label rendered onto 3D overhead crate signboards.
    pub fn sign_label(self) -> &'static str {
        match self {
            WeaponKind::PingPistol => "PING PISTOL",
            WeaponKind::ShPeaShooter => "SH BLASTER",
            WeaponKind::GrepTriSpread => "GREP 3-WAY",
            WeaponKind::GccRailgun => "GCC -O3 RAIL",
            WeaponKind::SystemdMinigun => "SYSTEMD GUN",
            WeaponKind::RmRfPlasma => "RM-RF CANNON",
        }
    }

    /// Compact label displayed in the bottom HUD weapon pill (Hacker / Linux CLI mode).
    pub fn hud_label(self) -> &'static str {
        match self {
            WeaponKind::PingPistol => "ping Pistol (Weak)",
            WeaponKind::ShPeaShooter => "sh Blaster",
            WeaponKind::GrepTriSpread => "grep 3-Way",
            WeaponKind::GccRailgun => "gcc -O3 Railgun",
            WeaponKind::SystemdMinigun => "systemd Minigun",
            WeaponKind::RmRfPlasma => "rm -rf Plasma",
        }
    }

    /// Plain-language action label for Friendly Mode (approachable for non-technical players).
    pub fn friendly_hud_label(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (WeaponKind::PingPistol, true) => "Leicht-Blaster (ping)",
            (WeaponKind::PingPistol, false) => "Light Blaster (ping)",
            (WeaponKind::ShPeaShooter, true) => "Puls-Blaster (sh)",
            (WeaponKind::ShPeaShooter, false) => "Pulse Blaster (sh)",
            (WeaponKind::GrepTriSpread, true) => "3-Fach Laser (grep)",
            (WeaponKind::GrepTriSpread, false) => "3-Way Laser (grep)",
            (WeaponKind::GccRailgun, true) => "Durchschlag-Strahl (gcc)",
            (WeaponKind::GccRailgun, false) => "Pierce Beam (gcc)",
            (WeaponKind::SystemdMinigun, true) => "Schnellfeuer-MG (systemd)",
            (WeaponKind::SystemdMinigun, false) => "Rapid Minigun (systemd)",
            (WeaponKind::RmRfPlasma, true) => "Plasma-Bombe (rm -rf)",
            (WeaponKind::RmRfPlasma, false) => "Plasma Bomb (rm -rf)",
        }
    }

    pub const ALL: [WeaponKind; 6] = [
        WeaponKind::PingPistol,
        WeaponKind::ShPeaShooter,
        WeaponKind::GrepTriSpread,
        WeaponKind::GccRailgun,
        WeaponKind::SystemdMinigun,
        WeaponKind::RmRfPlasma,
    ];

    pub fn short_desc(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (WeaponKind::PingPistol, true) => "SCHWACH · Schnelle leichte Schüsse",
            (WeaponKind::PingPistol, false) => "WEAK · Rapid light energy shots",
            (WeaponKind::ShPeaShooter, true) => "STANDARD · Ausgewogener Starter-Blaster",
            (WeaponKind::ShPeaShooter, false) => "STARTER · Balanced energy blaster",
            (WeaponKind::GrepTriSpread, true) => "MITTEL · 3-Fach Fächer-Schuss gegen Schwärme",
            (WeaponKind::GrepTriSpread, false) => "MID-TIER · 3-way fan spread vs swarms",
            (WeaponKind::GccRailgun, true) => "STARK · Durchschlägt 3 Gegner in einer Linie!",
            (WeaponKind::GccRailgun, false) => "STRONG · Pierces 3 enemies in a line!",
            (WeaponKind::SystemdMinigun, true) => "SEHR STARK · Extrem hohe Feuerrate (Twin)",
            (WeaponKind::SystemdMinigun, false) => "VERY STRONG · Extreme twin fire rate",
            (WeaponKind::RmRfPlasma, true) => "EPISCH · Explosiver AoE-Plasma-Flächenschaden!",
            (WeaponKind::RmRfPlasma, false) => "EPIC · Explosive AoE plasma splash damage!",
        }
    }
}

/// Cursed Power-Down hazards scrolling down the lane — dodge them or shoot them down before contact!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PowerDownKind {
    /// -40% fire rate for 7 seconds.
    MemoryLeak,
    /// Downgrades active weapon by 1 tier (e.g. `gcc -O3` -> `grep 3-Way`, `sh` -> `ping`).
    DowngradeWeapon,
    /// -38% horizontal squad movement speed for 6.5 seconds.
    KernelLag,
    /// Instantly kills 3 Tuxes in the squad (`kill -15`).
    ForkShrink,
}

impl PowerDownKind {
    pub fn sign_label(self) -> &'static str {
        match self {
            PowerDownKind::MemoryLeak => "MEM LEAK!",
            PowerDownKind::DowngradeWeapon => "DOWNGRADE!",
            PowerDownKind::KernelLag => "SWAP LAG!",
            PowerDownKind::ForkShrink => "KILL -15!",
        }
    }

    pub fn friendly_sign_label(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (PowerDownKind::MemoryLeak, true) => "FEUER-STOPP!",
            (PowerDownKind::MemoryLeak, false) => "SLOW FIRE!",
            (PowerDownKind::DowngradeWeapon, true) => "WAFFE -1!",
            (PowerDownKind::DowngradeWeapon, false) => "WEAPON -1!",
            (PowerDownKind::KernelLag, true) => "BREMSE!",
            (PowerDownKind::KernelLag, false) => "SLOW TRAP!",
            (PowerDownKind::ForkShrink, true) => "-3 TUX!",
            (PowerDownKind::ForkShrink, false) => "-3 TUX!",
        }
    }

    pub fn advisory_label(self) -> &'static str {
        match self {
            PowerDownKind::MemoryLeak => "POWER-DOWN: Memory Leak (-40% Fire Rate!)",
            PowerDownKind::DowngradeWeapon => "POWER-DOWN: Weapon Downgraded!",
            PowerDownKind::KernelLag => "POWER-DOWN: Swap Thrash (-38% Move Speed!)",
            PowerDownKind::ForkShrink => "POWER-DOWN: SIGTERM (-3 Tuxes!)",
        }
    }
}

/// Glowing energy/packet munition bolt fired upward (-Z) by the player's Tux Squad.
#[derive(Component, Debug, Clone)]
pub struct Projectile {
    pub weapon: WeaponKind,
    pub damage: f32,
    pub radius: f32,
    pub speed: f32,
    pub hardened: bool,
    pub memory_safe: bool,
    pub giant: bool,
    pub ferris_bolt: bool,
    pub pierce_left: u8,
    pub splash_radius: f32,
    pub hit_entities: Vec<Entity>,
    pub lifetime: f32,
    pub from_teamup: bool,
    pub bounces_left: u8,
    pub cryo: bool,
    pub chain_lightning: bool,
    pub overdrive_rainbow: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PowerUpKind {
    NiceOverclock,
    TeeTwinStream,
    ChmodGiant,
    LivepatchDrop,
    IptablesFreeze,
    KillallPing,
}

impl PowerUpKind {
    pub fn label(self) -> &'static str {
        match self {
            PowerUpKind::NiceOverclock => "nice -n -20 (2x Fire)",
            PowerUpKind::TeeTwinStream => "| tee (Twin Stream)",
            PowerUpKind::ChmodGiant => "chmod +x (Giant Swarm)",
            PowerUpKind::LivepatchDrop => "Livepatch (All Shielded)",
            PowerUpKind::IptablesFreeze => "iptables DROP (Freeze)",
            PowerUpKind::KillallPing => "killall -9 (Orbital Strike)",
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct PowerUpCrate {
    pub kind: PowerUpKind,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
}

/// Scrolling Weapon Crate — collect by touching or shooting to equip a new mid-run weapon!
#[derive(Component, Debug, Clone)]
pub struct WeaponCrate {
    pub kind: WeaponKind,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
}

/// Scrolling Cursed Power-Down Crate — shoot it down cleanly for bonus Commits, or touching it
/// inflicts a nasty Linux debuff!
#[derive(Component, Debug, Clone)]
pub struct CursedCrate {
    pub kind: PowerDownKind,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
}

/// Multi-wave stage pacing & animated mobile Final Boss director (replaces the old static pillar).
#[derive(Resource, Debug, Clone)]
pub struct WaveDirector {
    pub active: bool,
    pub stage_index: usize,
    pub current_wave: u16,
    pub total_waves: u16,
    pub wave_duration: f32,
    pub wave_elapsed: f32,
    pub spawn_timer: f32,
    pub spawn_interval: f32,
    pub wave_size: u16,
    pub juggernaut_timer: f32,
    pub cve_timer: f32,
    pub cve_interval: f32,
    pub regresshion_timer: f32,
    pub regresshion_interval: f32,
    pub enemy_hp_scale: f32,
    pub boss_kind: BossKind,
    pub boss_modifier: BossModifier,
    pub boss_timer: f32,
    pub boss_spawned: bool,
    pub boss_defeated: bool,
    pub boss_hp: f32,
    pub boss_max_hp: f32,
    pub boss_shield_hp: f32,
    pub boss_shield_max: f32,
    pub boss_shield_timer: f32,
    pub boss_split_done: bool,
    pub loot_bug_spawned: bool,
    pub barrel_timer: f32,
}

impl Default for WaveDirector {
    fn default() -> Self {
        Self {
            active: false,
            stage_index: 1,
            current_wave: 1,
            total_waves: 6,
            wave_duration: 14.5,
            wave_elapsed: 0.0,
            spawn_timer: 0.9,
            spawn_interval: 3.4,
            wave_size: 4,
            juggernaut_timer: 10.5,
            cve_timer: 15.0,
            cve_interval: 17.0,
            regresshion_timer: 26.0,
            regresshion_interval: 28.0,
            enemy_hp_scale: 1.0,
            boss_kind: BossKind::SpiderMech,
            boss_modifier: BossModifier::None,
            boss_timer: 9.0,
            boss_spawned: false,
            boss_defeated: false,
            boss_hp: 0.0,
            boss_max_hp: 1.0,
            boss_shield_hp: 0.0,
            boss_shield_max: 0.0,
            boss_shield_timer: 7.0,
            boss_split_done: false,
            loot_bug_spawned: false,
            barrel_timer: 6.5,
        }
    }
}

impl WaveDirector {
    /// Returns overall stage progress `[0.0, 1.0]` during regular waves before the Boss spawns.
    pub fn wave_progress(&self) -> f32 {
        let total = self.total_waves.max(1) as f32;
        let done_waves = self.current_wave.saturating_sub(1) as f32;
        let cur_frac = (self.wave_elapsed / self.wave_duration.max(1.0)).clamp(0.0, 1.0);
        ((done_waves + cur_frac) / total).clamp(0.0, 1.0)
    }
}

/// Solid armored `iptables` barricade inside the lane: BLOCKS player shots (unlike translucent
/// pass-through Gates) and can be destroyed by focused fire with a live 3D HP bar & shatter VFX!
#[derive(Component, Debug, Clone)]
pub struct LaneObstacle {
    pub half_extents: Vec2,
    pub origin_x: f32,
    pub sway_amplitude: f32,
    pub sway_speed: f32,
    pub phase: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub hit_timer: f32,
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

/// Rotating `cron` gear obstacle that deflects passing swarms radially.
#[derive(Component, Debug, Clone)]
pub struct CronGear {
    pub radius: f32,
    pub spin_speed: f32,
    pub angle: f32,
}

/// `-O3` Overclock speed strip accelerating friendly units passing across it.
#[derive(Component, Debug, Clone)]
pub struct SpeedPad {
    pub half_extents: Vec2,
    pub boost_mult: f32,
}

/// Intermediate relay tower; capturing it converts it to spawn friendly Mini-Tux reinforcements.
#[derive(Component, Debug, Clone)]
pub struct CaptureRelay {
    pub owner: Team,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub spawn_timer: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BossModifier {
    #[default]
    None,
    /// CVE-2014-0160: leaks flanking enemy units from left/right memory-buffer edges.
    HeartbleedLeak,
    /// CVE-2021-44228: periodic `${jndi:...}` shockwave knocking back unhardened units.
    Log4ShellShockwave,
    /// Final Citadel: alternates Heartbleed leaks & Log4Shell shockwaves.
    MultiCveCitadel,
}

#[derive(Component, Debug, Clone)]
pub struct PlayerLauncher {
    pub x: f32,
    pub previous_x: f32,
    pub move_speed: f32,
    pub fire_cooldown: f32,
    pub base_fire_rate: f32,
    pub ultimate_charge: f32,
    pub ultimate_max: f32,
    pub recoil: f32,
}

impl Default for PlayerLauncher {
    fn default() -> Self {
        Self {
            x: 0.0,
            previous_x: 0.0,
            move_speed: 14.0,
            fire_cooldown: 0.0,
            base_fire_rate: 7.5,
            ultimate_charge: 0.0,
            ultimate_max: 100.0,
            recoil: 0.0,
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct EnemyBase {
    pub name: String,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub spawn_timer: f32,
    pub spawn_interval: f32,
    pub wave_size: u16,
    pub cve_timer: f32,
    pub cve_interval: f32,
    pub regresshion_timer: f32,
    pub regresshion_interval: f32,
    pub boss_modifier: BossModifier,
    pub boss_timer: f32,
}

/// Track match stats and soft currency earned during a stage.
#[derive(Resource, Debug, Clone, Default)]
pub struct MatchStats {
    pub level_index: usize,
    pub stage_name: String,
    pub friendly_spawned: u32,
    pub enemies_defeated: u32,
    pub cves_neutralized: u32,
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

/// Telegraphed dodgeable Boss attack zone on the deck — steer your Tux Squad out before detonation!
#[derive(Component, Debug, Clone)]
pub struct BossHazardZone {
    pub radius: f32,
    pub fuse_remaining: f32,
    pub max_fuse: f32,
}

/// Frontline Tux Defender Sentinel standing guard along the player's defense line.
/// Intercepts breaching enemies so a single leak takes down defenders instead of instant Game Over.
#[derive(Component, Debug, Clone)]
pub struct DefenderSentinel {
    pub slot_index: usize,
    pub hp: f32,
    pub max_hp: f32,
    /// > 0.0 while lunging forward to intercept an enemy.
    pub lunge_timer: f32,
    pub lunge_target: Vec2,
    /// > 0.0 right after deploying onto the defense line (triggers drop-in bounce anim).
    pub deploy_timer: f32,
    /// > 0.0 right after absorbing an enemy clash (triggers hit-recoil & spark flash).
    pub hit_timer: f32,
}

impl DefenderSentinel {
    pub fn new(slot_index: usize, deploy_anim: bool) -> Self {
        Self {
            slot_index,
            hp: 2.0,
            max_hp: 2.0,
            lunge_timer: 0.0,
            lunge_target: Vec2::ZERO,
            deploy_timer: if deploy_anim { 0.55 } else { 0.0 },
            hit_timer: 0.0,
        }
    }
}

/// Tracks the player's unified Cute Tux Squad (both fighters firing plasma bolts AND defenders
/// absorbing enemy attacks — growing from blue gates/power-ups and shrinking from enemies/red gates).
#[derive(Resource, Debug, Clone)]
pub struct DefenseGarrison {
    pub active_count: usize,
    pub max_slots: usize,
    pub max_visible_squad: usize,
    /// Currently equipped mid-run weapon fired by the Tux Squad.
    pub weapon: WeaponKind,
    /// > 0.0 when the entire Tux Squad is Livepatch-shielded (halves clash losses & blocks Root2Shell).
    pub hardened_timer: f32,
    pub reinforce_progress: u32,
    pub reinforce_threshold: u32,
    /// Periodic scrolling supply drop timer for rarer mid-match power-up crates.
    pub supply_drop_timer: f32,
    /// Periodic scrolling Weapon Crate timer for mid-run weapon drops (weak & strong).
    pub weapon_drop_timer: f32,
    /// Periodic scrolling Cursed Power-Down Crate timer.
    pub cursed_drop_timer: f32,
    /// Periodic scrolling gate wave timer (clean spacing, no barrier clutter).
    pub gate_wave_timer: f32,
    pub gate_wave_seq: u32,
}

impl Default for DefenseGarrison {
    fn default() -> Self {
        Self {
            active_count: 4,
            max_slots: 99,
            max_visible_squad: 24,
            weapon: WeaponKind::ShPeaShooter,
            hardened_timer: 0.0,
            reinforce_progress: 0,
            reinforce_threshold: 16,
            supply_drop_timer: 22.0,
            weapon_drop_timer: 13.0,
            cursed_drop_timer: 11.5,
            gate_wave_timer: 9.0,
            gate_wave_seq: 10,
        }
    }
}

impl DefenseGarrison {
    /// Computes the world XZ offset for a Tux Squad member in a tight organic circular/hex phalanx
    /// moving smoothly with the player's steered squad center.
    pub fn formation_offset(member_index: usize, total_visible: usize) -> Vec2 {
        if member_index == 0 {
            return Vec2::ZERO;
        }
        // Golden-angle Vogel spiral keeps any squad size (2..24) tightly & evenly packed!
        let n = member_index as f32;
        let max_n = total_visible.max(2) as f32;
        let spacing = if max_n > 14.0 { 0.78 } else { 0.88 };
        let radius = spacing * n.sqrt();
        let angle = n * 2.399_963_1; // golden angle in radians
        Vec2::new(angle.cos() * radius, angle.sin() * radius * 0.72)
    }

    /// Approximate outer collision radius of the unified Tux Squad for gate/enemy/crate contact.
    pub fn squad_collision_radius(&self) -> f32 {
        let vis = self.active_count.clamp(1, self.max_visible_squad) as f32;
        0.72 + (vis - 1.0).sqrt() * 0.36
    }

    /// Backwards-compatible guard slot position centered around `x = 0.0`.
    pub fn slot_position(slot_index: usize, max_slots: usize, config: &SimConfig) -> Vec2 {
        let offset = Self::formation_offset(slot_index, max_slots.min(24));
        Vec2::new(
            offset.x.clamp(
                -(config.lane_half_width - 1.0),
                config.lane_half_width - 1.0,
            ),
            config.player_z - 0.85 + offset.y,
        )
    }

    /// Picks the open slot index closest to the center of the formation.
    pub fn pick_open_slot(occupied: &[bool], max_slots: usize) -> Option<usize> {
        (0..max_slots).find(|&i| !occupied.get(i).copied().unwrap_or(false))
    }
}

/// Buffered simulation events consumed by `tuxfighter_app` for UI banners, VFX, and audio.
#[derive(Message, Debug, Clone)]
pub enum SimFeedback {
    UnitFired {
        pos: Vec2,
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
}

/// Explosive red barrel placed near enemy waves — shooting it triggers a massive chain-reaction blast!
#[derive(Component, Debug, Clone)]
pub struct ExplosiveBarrel {
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub blast_radius: f32,
    pub hit_timer: f32,
}

impl Default for ExplosiveBarrel {
    fn default() -> Self {
        Self {
            hp: 42.0,
            max_hp: 42.0,
            radius: 0.85,
            blast_radius: 4.8,
            hit_timer: 0.0,
        }
    }
}

/// Fast golden loot bug that zig-zags across the lane mid-stage — chase & blast it for bonus Commits + Weapon Upgrade!
#[derive(Component, Debug, Clone)]
pub struct GoldenLootBug {
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub ttl: f32,
    pub dir_x: f32,
    pub hit_timer: f32,
}

impl Default for GoldenLootBug {
    fn default() -> Self {
        Self {
            hp: 115.0,
            max_hp: 115.0,
            radius: 0.72,
            ttl: 8.5,
            dir_x: 1.0,
            hit_timer: 0.0,
        }
    }
}

/// Rolling spiked Boss bowling-ball bomb — dodge through the gaps or shoot it down for bonus Commits!
#[derive(Component, Debug, Clone)]
pub struct RollingBomb {
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub speed: f32,
}

impl Default for RollingBomb {
    fn default() -> Self {
        Self {
            hp: 55.0,
            max_hp: 55.0,
            radius: 0.82,
            speed: 7.4,
        }
    }
}

/// Stackable between-wave visual perk cards ("Pick 1 of 3") so every run feels wildly different!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RunPerkKind {
    RicochetShots,
    CryoRounds,
    OrbitDrones,
    ExplosiveCrits,
    GiantTuxSquad,
    ChainLightning,
    RapidOverclock,
    VampireShield,
}

impl RunPerkKind {
    pub const ALL: [RunPerkKind; 8] = [
        RunPerkKind::RicochetShots,
        RunPerkKind::CryoRounds,
        RunPerkKind::OrbitDrones,
        RunPerkKind::ExplosiveCrits,
        RunPerkKind::GiantTuxSquad,
        RunPerkKind::ChainLightning,
        RunPerkKind::RapidOverclock,
        RunPerkKind::VampireShield,
    ];

    pub fn title(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (RunPerkKind::RicochetShots, true) => "QUERSCHLÄGER",
            (RunPerkKind::RicochetShots, false) => "BOUNCING SHOTS",
            (RunPerkKind::CryoRounds, true) => "EIS-KUGELN",
            (RunPerkKind::CryoRounds, false) => "FREEZE BULLETS",
            (RunPerkKind::OrbitDrones, true) => "MINI-DROHNEN",
            (RunPerkKind::OrbitDrones, false) => "ORBIT DRONES",
            (RunPerkKind::ExplosiveCrits, true) => "BOOM-KRITS",
            (RunPerkKind::ExplosiveCrits, false) => "EXPLOSIVE CRITS",
            (RunPerkKind::GiantTuxSquad, true) => "MEGA-TUXE",
            (RunPerkKind::GiantTuxSquad, false) => "GIANT TUXES",
            (RunPerkKind::ChainLightning, true) => "KETTENBLITZ",
            (RunPerkKind::ChainLightning, false) => "TESLA ARC",
            (RunPerkKind::RapidOverclock, true) => "TURBO-FEUER",
            (RunPerkKind::RapidOverclock, false) => "TURBO TRIGGER",
            (RunPerkKind::VampireShield, true) => "SCHILD-VAMPIR",
            (RunPerkKind::VampireShield, false) => "VAMPIRE SHIELD",
        }
    }

    pub fn desc(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (RunPerkKind::RicochetShots, true) => "Schüsse prallen zum nächsten Gegner ab!",
            (RunPerkKind::RicochetShots, false) => "Shots bounce straight to another enemy!",
            (RunPerkKind::CryoRounds, true) => "Gegner werden 50% langsamer!",
            (RunPerkKind::CryoRounds, false) => "Chills & slows hit enemies by 50%!",
            (RunPerkKind::OrbitDrones, true) => "+2 kreisende Drohnen zappen Gegner!",
            (RunPerkKind::OrbitDrones, false) => "+2 orbiting mini-drones zap nearby foes!",
            (RunPerkKind::ExplosiveCrits, true) => "Jeder 4. Schuss explodiert riesig!",
            (RunPerkKind::ExplosiveCrits, false) => "Every 4th shot explodes in a big blast!",
            (RunPerkKind::GiantTuxSquad, true) => "+2 Tuxe, +25% Größe & +30% Schaden!",
            (RunPerkKind::GiantTuxSquad, false) => "+2 Tuxes, +25% size & +30% damage!",
            (RunPerkKind::ChainLightning, true) => "Blitze springen auf Nachbar-Gegner!",
            (RunPerkKind::ChainLightning, false) => "Hits arc lightning to a nearby foe!",
            (RunPerkKind::RapidOverclock, true) => "+32% schnelleres Dauerfeuer!",
            (RunPerkKind::RapidOverclock, false) => "+32% faster rapid-fire speed!",
            (RunPerkKind::VampireShield, true) => "Alle 6 Kills: +1 Tux & 4s Schild!",
            (RunPerkKind::VampireShield, false) => "Every 6 kills: +1 Tux & 4s shield!",
        }
    }

    pub fn card_rgb(self) -> (f32, f32, f32) {
        match self {
            RunPerkKind::RicochetShots => (0.14, 0.56, 0.88),
            RunPerkKind::CryoRounds => (0.12, 0.72, 0.86),
            RunPerkKind::OrbitDrones => (0.48, 0.28, 0.86),
            RunPerkKind::ExplosiveCrits => (0.88, 0.28, 0.16),
            RunPerkKind::GiantTuxSquad => (0.16, 0.68, 0.36),
            RunPerkKind::ChainLightning => (0.86, 0.64, 0.10),
            RunPerkKind::RapidOverclock => (0.82, 0.20, 0.56),
            RunPerkKind::VampireShield => (0.18, 0.54, 0.64),
        }
    }
}

/// Active stackable perks picked between waves during the current stage run.
#[derive(Resource, Debug, Clone)]
pub struct RunPerks {
    pub picked: Vec<RunPerkKind>,
    pub shot_counter: u32,
    pub orbit_angle: f32,
    pub drone_zap_timer: f32,
    pub vampire_kill_counter: u32,
    pub next_overdrive_streak: u32,
}

impl Default for RunPerks {
    fn default() -> Self {
        Self {
            picked: Vec::new(),
            shot_counter: 0,
            orbit_angle: 0.0,
            drone_zap_timer: 0.0,
            vampire_kill_counter: 0,
            next_overdrive_streak: 20,
        }
    }
}

impl RunPerks {
    pub fn reset(&mut self) {
        self.picked.clear();
        self.shot_counter = 0;
        self.orbit_angle = 0.0;
        self.drone_zap_timer = 0.0;
        self.vampire_kill_counter = 0;
        self.next_overdrive_streak = 20;
    }

    pub fn count(&self, kind: RunPerkKind) -> usize {
        self.picked.iter().filter(|&&k| k == kind).count()
    }

    pub fn fire_rate_mult(&self) -> f32 {
        1.0 + (self.count(RunPerkKind::RapidOverclock) as f32) * 0.32
    }

    pub fn damage_mult(&self) -> f32 {
        1.0 + (self.count(RunPerkKind::GiantTuxSquad) as f32) * 0.30
    }

    pub fn drone_count(&self) -> usize {
        (self.count(RunPerkKind::OrbitDrones) * 2).min(6)
    }
}

/// Pauses the simulation between waves to present 3 big visual perk cards!
#[derive(Resource, Debug, Clone)]
pub struct WavePerkDraft {
    pub active: bool,
    pub choices: [RunPerkKind; 3],
    pub wave_completed: u16,
}

impl Default for WavePerkDraft {
    fn default() -> Self {
        Self {
            active: false,
            choices: [
                RunPerkKind::RicochetShots,
                RunPerkKind::OrbitDrones,
                RunPerkKind::ExplosiveCrits,
            ],
            wave_completed: 0,
        }
    }
}

impl WavePerkDraft {
    pub fn open(&mut self, wave_completed: u16, choices: [RunPerkKind; 3]) {
        self.active = true;
        self.wave_completed = wave_completed;
        self.choices = choices;
    }

    pub fn close(&mut self) {
        self.active = false;
    }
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
