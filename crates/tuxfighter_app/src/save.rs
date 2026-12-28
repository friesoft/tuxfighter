use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use tuxfighter_sim::achievements::AchievementProgress;
use tuxfighter_sim::components::{BossKind, HeroId, RepositoryUpgrades, UnitKind};

use crate::settings::AppSettings;

/// Cozy unlockable Tux Hero Scarf cosmetics earned naturally via Stage Stars (zero pay-to-win).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum TuxScarfStyle {
    #[default]
    CyberCyan,
    GoldenKernel,
    MintOpenSource,
    CrimsonRoot,
    RoyalArch,
}

impl TuxScarfStyle {
    pub const ALL: [TuxScarfStyle; 5] = [
        TuxScarfStyle::CyberCyan,
        TuxScarfStyle::GoldenKernel,
        TuxScarfStyle::MintOpenSource,
        TuxScarfStyle::CrimsonRoot,
        TuxScarfStyle::RoyalArch,
    ];

    pub fn required_stars(self) -> u32 {
        match self {
            TuxScarfStyle::CyberCyan => 0,
            TuxScarfStyle::GoldenKernel => 3,
            TuxScarfStyle::MintOpenSource => 6,
            TuxScarfStyle::CrimsonRoot => 12,
            TuxScarfStyle::RoyalArch => 18,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            TuxScarfStyle::CyberCyan => "Cyber Cyan",
            TuxScarfStyle::GoldenKernel => "Golden Kernel",
            TuxScarfStyle::MintOpenSource => "Mint FOSS",
            TuxScarfStyle::CrimsonRoot => "Crimson Root",
            TuxScarfStyle::RoyalArch => "Royal Arch",
        }
    }

    pub fn colors(self) -> (Color, LinearRgba) {
        match self {
            TuxScarfStyle::CyberCyan => (
                Color::srgb(0.24, 0.92, 1.0),
                LinearRgba::rgb(0.35, 1.55, 2.2),
            ),
            TuxScarfStyle::GoldenKernel => (
                Color::srgb(1.0, 0.84, 0.22),
                LinearRgba::rgb(2.2, 1.55, 0.24),
            ),
            TuxScarfStyle::MintOpenSource => (
                Color::srgb(0.26, 0.96, 0.62),
                LinearRgba::rgb(0.35, 1.85, 1.0),
            ),
            TuxScarfStyle::CrimsonRoot => (
                Color::srgb(1.0, 0.24, 0.36),
                LinearRgba::rgb(2.4, 0.35, 0.50),
            ),
            TuxScarfStyle::RoyalArch => (
                Color::srgb(0.72, 0.42, 1.0),
                LinearRgba::rgb(1.4, 0.55, 2.5),
            ),
        }
    }
}

/// Fun unlockable 3D Tux Hats & Gear earned quickly through gameplay milestones!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum TuxHatStyle {
    #[default]
    None,
    Sunglasses,
    WizardHat,
    VikingHelmet,
    Jetpack,
    Crown,
}

impl TuxHatStyle {
    pub const ALL: [TuxHatStyle; 6] = [
        TuxHatStyle::None,
        TuxHatStyle::Sunglasses,
        TuxHatStyle::WizardHat,
        TuxHatStyle::VikingHelmet,
        TuxHatStyle::Jetpack,
        TuxHatStyle::Crown,
    ];

    pub fn display_name(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (TuxHatStyle::None, true) => "Kein Hut",
            (TuxHatStyle::None, false) => "No Hat",
            (TuxHatStyle::Sunglasses, true) => "Coole Sonnenbrille",
            (TuxHatStyle::Sunglasses, false) => "Cool Shades",
            (TuxHatStyle::WizardHat, true) => "Zauberer-Hut",
            (TuxHatStyle::WizardHat, false) => "Wizard Hat",
            (TuxHatStyle::VikingHelmet, true) => "Wikinger-Helm",
            (TuxHatStyle::VikingHelmet, false) => "Viking Helmet",
            (TuxHatStyle::Jetpack, true) => "Turbo-Jetpack",
            (TuxHatStyle::Jetpack, false) => "Turbo Jetpack",
            (TuxHatStyle::Crown, true) => "Königs-Krone",
            (TuxHatStyle::Crown, false) => "Royal Crown",
        }
    }

    pub fn is_unlocked(self, profile: &SaveProfile) -> bool {
        match self {
            TuxHatStyle::None => true,
            TuxHatStyle::Sunglasses => profile.lifetime_enemies_defeated >= 15,
            TuxHatStyle::WizardHat => profile.total_stars() >= 1,
            TuxHatStyle::VikingHelmet => profile.lifetime_enemies_defeated >= 50,
            TuxHatStyle::Jetpack => profile.total_stars() >= 3,
            TuxHatStyle::Crown => profile.total_stars() >= 6,
        }
    }
}

/// All 21 inspectable Enemy & Stage Boss archetypes featured in the 3D Enemy Showroom.
pub const SHOWROOM_ENEMIES: [UnitKind; 21] = [
    UnitKind::TelemetryDrone,
    UnitKind::DrmLock,
    UnitKind::BloatwareCube,
    UnitKind::KernelOgre,
    UnitKind::DirtyWrapUnpriv,
    UnitKind::DirtyWrapRoot,
    UnitKind::Root2ShellElite,
    UnitKind::UafEcho,
    UnitKind::ForkBombImp,
    UnitKind::CryptoMinerRig,
    UnitKind::RansomwareWarden,
    UnitKind::PacketSiphonLeech,
    UnitKind::ZeroDaySpecter,
    UnitKind::BotnetHiveNode,
    UnitKind::BufferOverflowRam,
    UnitKind::DnsPoisonSpore,
    UnitKind::Boss(BossKind::SpiderMech),
    UnitKind::Boss(BossKind::DrmTitan),
    UnitKind::Boss(BossKind::Root2ShellOverlord),
    UnitKind::Boss(BossKind::KernelVortex),
    UnitKind::Boss(BossKind::CloudHydra),
];

pub struct EnemyShowroomInfo {
    pub kind: UnitKind,
    pub name_en: &'static str,
    pub name_de: &'static str,
    pub role_en: &'static str,
    pub role_de: &'static str,
    pub attack_en: &'static str,
    pub attack_de: &'static str,
    pub weakness_en: &'static str,
    pub weakness_de: &'static str,
    pub strength_en: &'static str,
    pub strength_de: &'static str,
    pub lore_en: &'static str,
    pub lore_de: &'static str,
    pub tip_en: &'static str,
    pub tip_de: &'static str,
    pub shield_breaker: bool,
    pub accent: Color,
    pub showroom_scale: f32,
}

impl EnemyShowroomInfo {
    pub fn name(&self, is_de: bool) -> &'static str {
        if is_de { self.name_de } else { self.name_en }
    }
    pub fn role(&self, is_de: bool) -> &'static str {
        if is_de { self.role_de } else { self.role_en }
    }
    pub fn attack(&self, is_de: bool) -> &'static str {
        if is_de {
            self.attack_de
        } else {
            self.attack_en
        }
    }
    pub fn weakness(&self, is_de: bool) -> &'static str {
        if is_de {
            self.weakness_de
        } else {
            self.weakness_en
        }
    }
    pub fn strength(&self, is_de: bool) -> &'static str {
        if is_de {
            self.strength_de
        } else {
            self.strength_en
        }
    }
    pub fn lore(&self, is_de: bool) -> &'static str {
        if is_de { self.lore_de } else { self.lore_en }
    }
    pub fn tip(&self, is_de: bool) -> &'static str {
        if is_de { self.tip_de } else { self.tip_en }
    }
}

pub fn enemy_showroom_info(kind: UnitKind) -> EnemyShowroomInfo {
    match kind {
        UnitKind::TelemetryDrone => EnemyShowroomInfo {
            kind,
            name_en: "Telemetry Spy-Drone",
            name_de: "Telemetry Spy-Drone",
            role_en: "FAST SCOUT",
            role_de: "SCHNELLER SCOUT",
            attack_en: "Orange Drone Laser bursts along the bus.",
            attack_de: "Orangene Drone-Laser-Salven über den Bus.",
            weakness_en: "3-Way Laser and rapid scatter fire.",
            weakness_de: "3-Fach Laser und schnelles Streufeuer.",
            strength_en: "High pack speed overwhelms single-target shots.",
            strength_de: "Hohes Schwarm-Tempo überfordert Einzelschüsse.",
            lore_en: "Spawned from silent beacon daemons, these wasps skim the data bus looking for unencrypted metrics to exfiltrate.",
            lore_de: "Aus stillen Beacon-Daemons geboren, gleiten diese Drohnen über den Datenbus und spähen unverschlüsselte Metriken aus.",
            tip_en: "Multiply your Tux squad early or grab a 3-Way Laser to sweep packs.",
            tip_de: "Vergrößere dein Tux-Team früh oder nutze den 3-Fach Laser gegen Schwärme.",
            shield_breaker: false,
            accent: Color::srgb(0.98, 0.34, 0.34),
            showroom_scale: 1.55,
        },
        UnitKind::DrmLock => EnemyShowroomInfo {
            kind,
            name_en: "DRM Padlock Bot",
            name_de: "DRM Padlock Bot",
            role_en: "ARMORED GUARD",
            role_de: "GEPANZERTER WÄCHTER",
            attack_en: "Heavy shackle ram; resists light pea shots.",
            attack_de: "Schwerer Rammstoß; widersteht leichten Schüssen.",
            weakness_en: "GCC Railgun (1.4x DMG) & Explosive Barrels.",
            weakness_de: "GCC Railgun (1,4x DMG) & Explosive Barrels.",
            strength_en: "Reinforced steel casing shrugs off Ping & Sh shots (0.8x).",
            strength_de: "Gehärtete Stahlhülle bremst Ping & Sh Schüsse (0,8x).",
            lore_en: "Forged to seal off open binaries behind proprietary keys, every Padlock Bot marches in rigid formation guarding the bus.",
            lore_de: "Erschaffen, um freie Binaries hinter proprietären Schlüsseln zu sperren, marschiert jeder Padlock Bot in starrer Formation.",
            tip_en: "Crack its shackle fast with Piercing Railgun slugs.",
            tip_de: "Knacke die Panzerung schnell mit der Piercing Railgun.",
            shield_breaker: false,
            accent: Color::srgb(0.96, 0.72, 0.20),
            showroom_scale: 1.48,
        },
        UnitKind::BloatwareCube => EnemyShowroomInfo {
            kind,
            name_en: "Bloatware Tank-Mech",
            name_de: "Bloatware Tank-Mech",
            role_en: "HEAVY TANK",
            role_de: "SCHWERER TANK",
            attack_en: "Crushing mass drains 2 Tuxes on impact.",
            attack_de: "Wuchtige Masse kostet 2 Tuxes beim Aufprall.",
            weakness_en: "rm -rf Plasma Cannon (1.4x DMG).",
            weakness_de: "rm -rf Plasma Cannon (1,4x DMG).",
            strength_en: "Dense filler layers reduce Systemd Minigun fire (0.82x).",
            strength_de: "Dichte Ballast-Schichten dämpfen Systemd Minigun (0,82x).",
            lore_en: "A swollen container of unwanted background installers radiating thermal waste across the cooling conduits.",
            lore_de: "Ein aufgeblähter Container voller unnötiger Hintergrund-Installer, der Abwärme über die Kühlkanäle abstrahlt.",
            tip_en: "Splash it with Plasma or chill it down with Cryo Cooler Racks.",
            tip_de: "Triff ihn mit Plasma-Splash oder friere ihn an Cryo Cooler Racks ein.",
            shield_breaker: false,
            accent: Color::srgb(0.98, 0.46, 0.18),
            showroom_scale: 1.28,
        },
        UnitKind::KernelOgre => EnemyShowroomInfo {
            kind,
            name_en: "Kernel Panic Ogre",
            name_de: "Kernel Panic Ogre",
            role_en: "MID-WAVE BRUTE",
            role_de: "WELLEN-KOLOSS",
            attack_en: "Relentless stomp crushing 3 Tuxes on contact.",
            attack_de: "Gnadenloser Stampfer kostet 3 Tuxes bei Kontakt.",
            weakness_en: "GCC Railgun (1.35x DMG) & focused squad fire.",
            weakness_de: "GCC Railgun (1,35x DMG) & konzentriertes Teamfeuer.",
            strength_en: "Thick ring-0 hide shrugs off Ping Pistol shots (0.78x).",
            strength_de: "Dicke Ring-0-Panzerung dämpft Ping Pistol (0,78x).",
            lore_en: "Whenever an unhandled exception spirals unchecked through ring-0 memory, it crystallizes into this hulking brute.",
            lore_de: "Wenn eine unbehandelte Exception durch den Ring-0-Speicher rast, verdichtet sie sich zu diesem gewaltigen Koloss.",
            tip_en: "Save your Team-Up Ultimate or pierce through escorts with Railgun.",
            tip_de: "Zünde dein Team-Up Ultimate oder durchschlage seine Eskorte mit Railgun.",
            shield_breaker: false,
            accent: Color::srgb(0.96, 0.22, 0.46),
            showroom_scale: 1.05,
        },
        UnitKind::DirtyWrapUnpriv => EnemyShowroomInfo {
            kind,
            name_en: "DirtyWrap (uid=1000)",
            name_de: "DirtyWrap (uid=1000)",
            role_en: "CVE-2026-145930",
            role_de: "CVE-2026-145930",
            attack_en: "Escalates into Root on gate or unhardened hit.",
            attack_de: "Eskaliert zu Root bei Gate- oder ungeschütztem Treffer.",
            weakness_en: "Fast scatter fire before it touches a gate.",
            weakness_de: "Schnelles Streufeuer bevor es ein Gate erreicht.",
            strength_en: "Tiny profile sneaks past slow heavy cannons.",
            strength_de: "Kleines Profil schlüpft an langsamen Kanonen vorbei.",
            lore_en: "Disguised as an ordinary user process (uid=1000), it waits for a single permission slip to hijack the bus.",
            lore_de: "Getarnt als normaler User-Prozess (uid=1000), wartet er auf eine Lücke, um volle Rechte am Bus zu übernehmen.",
            tip_en: "Neutralize it immediately before it crosses any lane gate.",
            tip_de: "Schalte ihn sofort aus, bevor er ein Gate überquert.",
            shield_breaker: false,
            accent: Color::srgb(0.42, 0.96, 0.28),
            showroom_scale: 1.55,
        },
        UnitKind::DirtyWrapRoot => EnemyShowroomInfo {
            kind,
            name_en: "DirtyWrap Root (uid=0)",
            name_de: "DirtyWrap Root (uid=0)",
            role_en: "ESCALATED ROOT",
            role_de: "ESKALIERTER ROOT",
            attack_en: "Superuser charge dealing 2 Tux clash damage.",
            attack_de: "Superuser-Ansturm mit 2 Tux Kontaktschaden.",
            weakness_en: "Livepatch shields & Memory-Safe hero hits.",
            weakness_de: "Livepatch-Schilde & Memory-Safe Hero-Treffer.",
            strength_en: "Massive HP boost gained after privilege escalation.",
            strength_de: "Massiver HP-Schub nach erfolgter Eskalation.",
            lore_en: "Once DirtyWrap reaches uid=0, its corrupted bio-casing swells with root permissions that tear down unsecured walls.",
            lore_de: "Erreicht DirtyWrap uid=0, schwillt seine korrumpierte Hülle mit vollen Root-Rechten an.",
            tip_en: "Trigger Ferris's Rust-in-the-Kernel or stay hardened with Livepatch.",
            tip_de: "Nutze Ferris' Rust-in-the-Kernel oder Livepatch-Schilde.",
            shield_breaker: false,
            accent: Color::srgb(0.68, 1.0, 0.22),
            showroom_scale: 1.22,
        },
        UnitKind::Root2ShellElite => EnemyShowroomInfo {
            kind,
            name_en: "Root2Shell Reaper",
            name_de: "Root2Shell Reaper",
            role_en: "CVE-2025-55182 RCE",
            role_de: "CVE-2025-55182 RCE",
            attack_en: "Glitch Spear bolts & hijack pulses on unhardened Tux.",
            attack_de: "Glitch-Spear-Bolzen & Hijack-Pulse gegen ungeschützte Tux.",
            weakness_en: "Hardened Livepatch armor & Overdrive Fever.",
            weakness_de: "Livepatch-Rüstung & Overdrive Fever.",
            strength_en: "Airborne flanking ignores ground obstacles.",
            strength_de: "Fliegt über Bodenhindernisse hinweg.",
            lore_en: "A remote-code-execution wraith forged in deserialized payloads, gliding over defenses with twin cyber scythes.",
            lore_de: "Ein Remote-Code-Execution-Geist aus manipulierten Payloads, der mit Zwillings-Sensen über Deckungen schwebt.",
            tip_en: "Keep Active Shield or Livepatch ready when Reapers arrive.",
            tip_de: "Halte Active Shield oder Livepatch bereit, sobald Reaper auftauchen.",
            shield_breaker: false,
            accent: Color::srgb(0.96, 0.24, 0.86),
            showroom_scale: 1.25,
        },
        UnitKind::UafEcho => EnemyShowroomInfo {
            kind,
            name_en: "UAF Glitch Echo",
            name_de: "UAF Glitch Echo",
            role_en: "CVE-2026-98432",
            role_de: "CVE-2026-98432",
            attack_en: "Ultra-fast dangling-pointer dash down the conduit.",
            attack_de: "Ultraschneller Dangling-Pointer-Sturm durch den Kanal.",
            weakness_en: "Orbit Drones, Chain Lightning & Memory-Safe bolts.",
            weakness_de: "Orbit Drones, Chain Lightning & Memory-Safe Bolzen.",
            strength_en: "Top sprint speed slips past wide slow volleys.",
            strength_de: "Extremes Tempo weicht langsamen Salven aus.",
            lore_en: "Residual ghosts left behind when memory is freed too early—flickering echoes that rush the player's core bus.",
            lore_de: "Geisterhafte Reste zu früh freigegebenen Speichers, die flackernd auf deinen Kernbus zurasen.",
            tip_en: "Clear them with Memory-Safe weapons to stop extra echo spawns.",
            tip_de: "Besiege Gegner mit Memory-Safe Waffen, um Echos zu verhindern.",
            shield_breaker: false,
            accent: Color::srgb(0.32, 0.92, 1.0),
            showroom_scale: 1.62,
        },
        UnitKind::ForkBombImp => EnemyShowroomInfo {
            kind,
            name_en: "Fork-Bomb Imp",
            name_de: "Fork-Bomb Imp",
            role_en: "SPLITTER SWARM",
            role_de: "SPLITTER-SCHWARM",
            attack_en: "Splits into 2 UAF Glitch Echoes on normal defeat.",
            attack_de: "Spaltet sich bei normaler Niederlage in 2 UAF Echoes.",
            weakness_en: "rm -rf Plasma (1.5x & no split!) & Cryo (1.5x & no split!).",
            weakness_de: "rm -rf Plasma (1,5x & kein Split!) & Cryo (1,5x & kein Split!).",
            strength_en: "Resists light Sh Pea Shooter fire (0.82x) and multiplies fast.",
            strength_de: "Widersteht Sh Pea Shooter (0,82x) und vervielfacht sich schnell.",
            lore_en: "Named after the classic :(){ :|:& };: recursion curse, each grinning imp carries two dormant child processes in its core.",
            lore_de: "Benannt nach dem berüchtigten :(){ :|:& };: Rekursions-Fluch trägt jeder Imp zwei schlafende Kindprozesse in sich.",
            tip_en: "Vaporize with Plasma or freeze with Cryo to prevent splitting!",
            tip_de: "Verdampfe ihn mit Plasma oder friere ihn ein, um den Split zu stoppen!",
            shield_breaker: false,
            accent: Color::srgb(0.56, 0.98, 0.24),
            showroom_scale: 1.50,
        },
        UnitKind::CryptoMinerRig => EnemyShowroomInfo {
            kind,
            name_en: "Crypto-Miner Rig",
            name_de: "Crypto-Miner Rig",
            role_en: "ARMORED ARTILLERY",
            role_de: "GEPANZERTE ARTILLERIE",
            attack_en: "Fires gold-crimson Shield Breaker hash lances.",
            attack_de: "Feuert gold-rote Shield-Breaker-Hash-Lanzen.",
            weakness_en: "Cryo Rounds (1.45x DMG) & GCC Railgun (1.35x DMG).",
            weakness_de: "Cryo Rounds (1,45x DMG) & GCC Railgun (1,35x DMG).",
            strength_en: "Heavy GPU chassis deflects Ping & Sh fire (0.75x).",
            strength_de: "Massives GPU-Chassis dämpft Ping & Sh Feuer (0,75x).",
            lore_en: "Stolen silicon blades welded to four hydraulic legs, draining power grids to forge overclocked shield-cracking lances.",
            lore_de: "Gekaperte Rechenblades auf vier Hydraulikbeinen, die Strom anzapfen, um Schildbrecher-Lanzen zu schmieden.",
            tip_en: "Thermal-shock it with Cryo or shatter its cooling fans with Railgun.",
            tip_de: "Überrasche es mit Cryo-Schock oder durchschlage es mit der Railgun.",
            shield_breaker: true,
            accent: Color::srgb(1.0, 0.72, 0.16),
            showroom_scale: 1.18,
        },
        UnitKind::RansomwareWarden => EnemyShowroomInfo {
            kind,
            name_en: "Ransomware Warden",
            name_de: "Ransomware Warden",
            role_en: "ELITE ENFORCER",
            role_de: "ELITE-VOLLSTRECKER",
            attack_en: "Cipher halberd & Shield Breaker bolts drain 2.5s shield.",
            attack_de: "Cipher-Hellebarde & Shield-Breaker saugen 2,5s Schild ab.",
            weakness_en: "GCC Railgun (1.4x DMG) & Memory-Safe bolts (1.25x).",
            weakness_de: "GCC Railgun (1,4x DMG) & Memory-Safe Bolzen (1,25x).",
            strength_en: "Cipher halo disperses Grep 3-Way spread (0.78x).",
            strength_de: "Cipher-Halo streut Grep 3-Fach Laser (0,78x).",
            lore_en: "Guardian of locked archives, carrying a spinning key-ring halo that encrypts active energy barriers on contact.",
            lore_de: "Wächter verschlüsselter Archive mit einem rotierenden Schlüssel-Halo, der Energieschilde bei Kontakt knackt.",
            tip_en: "Do not rely on shields alone—snipe it quickly with Railgun!",
            tip_de: "Verlass dich nicht nur auf Schilde — triff ihn mit der Railgun!",
            shield_breaker: true,
            accent: Color::srgb(0.98, 0.24, 0.42),
            showroom_scale: 1.12,
        },
        UnitKind::PacketSiphonLeech => EnemyShowroomInfo {
            kind,
            name_en: "Packet Siphon Leech",
            name_de: "Packet Siphon Leech",
            role_en: "REGEN PARASITE",
            role_de: "REGEN-PARASIT",
            attack_en: "Continuously regenerates HP by siphoning bus traffic.",
            attack_de: "Regeneriert laufend HP durch abgezweigten Bus-Traffic.",
            weakness_en: "Systemd Minigun (1.45x) & Ping Pistol (1.3x).",
            weakness_de: "Systemd Minigun (1,45x) & Ping Pistol (1,3x).",
            strength_en: "Flexible fiber shell cushions slow Plasma orbs (0.78x).",
            strength_de: "Flexible Faserhülle federt langsame Plasma-Orbs ab (0,78x).",
            lore_en: "Built like a glowing glass lamprey, it clamps onto optical waveguides to drink raw packets and knit wounds shut.",
            lore_de: "Gebaut wie ein leuchtendes Glas-Neunauge, saugt es Datenpakete aus Lichtwellenleitern, um sich zu heilen.",
            tip_en: "Pin it down with nonstop rapid fire so it cannot regenerate!",
            tip_de: "Halte Dauerfeuer drauf, damit es sich nicht regenerieren kann!",
            shield_breaker: false,
            accent: Color::srgb(0.24, 0.94, 0.88),
            showroom_scale: 1.42,
        },
        UnitKind::ZeroDaySpecter => EnemyShowroomInfo {
            kind,
            name_en: "Zero-Day Specter",
            name_de: "Zero-Day Specter",
            role_en: "PHASE ASSASSIN",
            role_de: "PHASEN-ASSASSINE",
            attack_en: "Phase-blinks sideways and launches Glitch Spears.",
            attack_de: "Teleportiert seitwärts und feuert Glitch-Spears.",
            weakness_en: "Memory-Safe fire (1.45x) & Grep 3-Way Spread (1.35x).",
            weakness_de: "Memory-Safe Feuer (1,45x) & Grep 3-Fach Laser (1,35x).",
            strength_en: "Phase shroud dodges slow rm -rf Plasma blasts (0.72x).",
            strength_de: "Phasenschleier dämpft langsame rm -rf Plasma-Orbs (0,72x).",
            lore_en: "Undocumented and unpatched, this fractured silhouette slips between CPU cycles leaving corrupted spear trails behind.",
            lore_de: "Undokumentiert und ungepatcht schlüpft diese zersplitterte Silhouette zwischen CPU-Zyklen hindurch.",
            tip_en: "Cover all lanes with 3-Way Spread or Memory-Safe heroes.",
            tip_de: "Decke alle Bahnen mit 3-Fach Laser oder Memory-Safe Helden ab.",
            shield_breaker: false,
            accent: Color::srgb(0.84, 0.34, 1.0),
            showroom_scale: 1.38,
        },
        UnitKind::BotnetHiveNode => EnemyShowroomInfo {
            kind,
            name_en: "Botnet Hive Node",
            name_de: "Botnet Hive Node",
            role_en: "DRONE CARRIER",
            role_de: "DROHNEN-TRÄGER",
            attack_en: "Periodically deploys Telemetry Drone flankers.",
            attack_de: "Entlässt regelmäßig Telemetry-Drone-Flankierer.",
            weakness_en: "rm -rf Plasma (1.4x) wipes both Node & drones.",
            weakness_de: "rm -rf Plasma (1,4x) zerstört Node & Drohnen zugleich.",
            strength_en: "Armored hex dome resists light rapid hits (0.80x).",
            strength_de: "Gepanzerte Hex-Kuppel dämpft leichte Treffer (0,80x).",
            lore_en: "A hovering hexagonal command-and-control relay broadcasting synchronized wake-up pings to captured IoT drones.",
            lore_de: "Ein schwebendes sechseckiges C2-Relais, das gekaperte IoT-Drohnen per Wecksignal ins Gefecht ruft.",
            tip_en: "Focus the Hive Node first before its drone escorts flood you!",
            tip_de: "Zerstöre den Hive Node zuerst, bevor seine Drohnen dich überrollen!",
            shield_breaker: false,
            accent: Color::srgb(1.0, 0.50, 0.18),
            showroom_scale: 1.15,
        },
        UnitKind::BufferOverflowRam => EnemyShowroomInfo {
            kind,
            name_en: "Buffer-Overflow Ram",
            name_de: "Buffer-Overflow Ram",
            role_en: "CHARGER BREAKER",
            role_de: "RAMMBOCK-BRECHER",
            attack_en: "Sprints rapidly near your line & breaks shields (3 Tux).",
            attack_de: "Sprintet nah an deiner Linie los & bricht Schilde (3 Tux).",
            weakness_en: "Cryo slows charge (1.4x) & Railgun pierces (1.35x).",
            weakness_de: "Cryo bremst den Sprint (1,4x) & Railgun durchbohrt (1,35x).",
            strength_en: "Sloped cowcatcher shrugs off Sh Pea Shooter (0.76x).",
            strength_de: "Schräger Rammbug bremst Sh Pea Shooter ab (0,76x).",
            lore_en: "Packing more bytes than any stack frame can hold, this bull-headed engine builds furious momentum on the final stretch.",
            lore_de: "Vollgestopft mit mehr Bytes als jeder Stack fassen kann, beschleunigt dieser Rammbock kurz vor der Linie extrem.",
            tip_en: "Steer clear of its lane or shatter it with Cryo & Railgun!",
            tip_de: "Weiche seiner Bahn aus oder stoppe ihn mit Cryo & Railgun!",
            shield_breaker: true,
            accent: Color::srgb(1.0, 0.36, 0.14),
            showroom_scale: 1.08,
        },
        UnitKind::DnsPoisonSpore => EnemyShowroomInfo {
            kind,
            name_en: "DNS-Poison Spore",
            name_de: "DNS-Poison Spore",
            role_en: "HAZARD CASTER",
            role_de: "GEFAHREN-WERFER",
            attack_en: "Drops telegraphed toxic hazard zones in your path.",
            attack_de: "Wirft markierte Gift-Zonen direkt vor dein Team.",
            weakness_en: "Systemd Minigun (1.35x) & Grep 3-Way Spread (1.35x).",
            weakness_de: "Systemd Minigun (1,35x) & Grep 3-Fach Laser (1,35x).",
            strength_en: "Floating spore sac shrugs off ground obstacles.",
            strength_de: "Schwebender Sporenkern ignoriert Bodenhindernisse.",
            lore_en: "Drift-sowing corrupted lookup records across the bus, each spore pod seeds glowing puddles that misroute defenders.",
            lore_de: "Sät verfälschte DNS-Einträge über den gesamten Bus und hinterlässt leuchtende Gefahrenzonen auf deiner Bahn.",
            tip_en: "Watch the inner fuse ring on the floor and strafe out cleanly.",
            tip_de: "Achte auf den wachsenden Zündkreis am Boden und weiche aus.",
            shield_breaker: false,
            accent: Color::srgb(0.36, 0.96, 0.52),
            showroom_scale: 1.38,
        },
        UnitKind::Boss(BossKind::SpiderMech) => EnemyShowroomInfo {
            kind,
            name_en: "Crimson Spider-Mech",
            name_de: "Crimson Spider-Mech",
            role_en: "STAGE BOSS · SHIELD",
            role_de: "STAGE BOSS · SCHILD",
            attack_en: "Twin rotary plasma cannons & regenerating Cyan Core.",
            attack_de: "Zwillings-Plasmakanonen & regenerierender Cyan-Kern.",
            weakness_en: "Shattering its Shield deals +160 stagger damage.",
            weakness_de: "Schildbruch verursacht +160 Stagger-Schaden.",
            strength_en: "Armored chassis absorbs 65% hit power while shielded.",
            strength_de: "Panzerung fängt 65% des Schadens bei aktivem Schild ab.",
            lore_en: "The first siege walker deployed to sever the Boot Bus, anchored by four servo legs and a pressurized shield generator.",
            lore_de: "Der erste Belagerungsläufer gegen den Boot Bus, verankert auf vier Servobeinen mit eigenem Schildgenerator.",
            tip_en: "Pour nonstop fire into its Cyan Shield Core for huge bursts!",
            tip_de: "Zerstöre seinen Cyan Shield Core für massiven Bonus-Schaden!",
            shield_breaker: false,
            accent: Color::srgb(1.0, 0.26, 0.34),
            showroom_scale: 0.78,
        },
        UnitKind::Boss(BossKind::DrmTitan) => EnemyShowroomInfo {
            kind,
            name_en: "DRM Padlock Titan",
            name_de: "DRM Padlock Titan",
            role_en: "STAGE BOSS · BOMBS",
            role_de: "STAGE BOSS · BOMBEN",
            attack_en: "Launches rolling Bowling Bombs & armored plasma orbs.",
            attack_de: "Rollt Bowling Bombs & gepanzerte Plasma-Orbs.",
            weakness_en: "GCC Railgun pierces bomb lines to hit the vault.",
            weakness_de: "GCC Railgun durchschlägt Bomben bis zum Titan.",
            strength_en: "Spinning shackle crown deflects stray edge fire.",
            strength_de: "Drehende Krone lenkt ungenaue Randtreffer ab.",
            lore_en: "An orbital vault monolith given legs and malice, rolling encrypted demolition spheres straight down the Cryo Cache.",
            lore_de: "Ein riesiger Tresor-Monolith auf Beinen, der verschlüsselte Sprengkugeln den Cryo Cache hinunterrollt.",
            tip_en: "Shoot or dodge Rolling Bombs while keeping steady fire up lane.",
            tip_de: "Weiche den Bowling Bombs aus oder schieße sie rechtzeitig ab!",
            shield_breaker: false,
            accent: Color::srgb(1.0, 0.78, 0.24),
            showroom_scale: 0.78,
        },
        UnitKind::Boss(BossKind::Root2ShellOverlord) => EnemyShowroomInfo {
            kind,
            name_en: "Root2Shell Overlord",
            name_de: "Root2Shell Overlord",
            role_en: "STAGE BOSS · SPLITTER",
            role_de: "STAGE BOSS · SPLITTER",
            attack_en: "Triple Glitch Spears & 50% HP Splitter Surge.",
            attack_de: "Dreifach-Glitch-Spears & 50%-HP Splitter Surge.",
            weakness_en: "Explosive Barrels & Team-Up Ultimates clear surge.",
            weakness_de: "Explosive Barrels & Team-Up Ultimates klären die Welle.",
            strength_en: "Flight speed & elite escorts crowd the Optic Spine.",
            strength_de: "Flugtempo & Elite-Eskorte überfluten die Optic Spine.",
            lore_en: "A winged apex exploit weaving malformed headers across fiber conduits to summon an army of hijacker wraiths.",
            lore_de: "Ein geflügelter Apex-Exploit, der manipulierte Header über Glasfasern sendet, um eine Armee zu rufen.",
            tip_en: "Hold your Ultimate until its 50% HP Splitter Surge starts!",
            tip_de: "Spare dein Ultimate für die 50%-HP Splitter Surge auf!",
            shield_breaker: false,
            accent: Color::srgb(0.96, 0.22, 0.90),
            showroom_scale: 0.74,
        },
        UnitKind::Boss(BossKind::KernelVortex) => EnemyShowroomInfo {
            kind,
            name_en: "Kernel Panic Vortex",
            name_de: "Kernel Panic Vortex",
            role_en: "BOSS · SHIELD BREAKER",
            role_de: "BOSS · SCHILDBRECHER",
            attack_en: "Spinning Shield Breaker volleys & gravity pulse rings.",
            attack_de: "Rotierende Shield-Breaker-Salven & Pulsringe.",
            weakness_en: "Cryo slows its spin; Railgun cracks the eye core.",
            weakness_de: "Cryo bremst den Wirbel; Railgun trifft den Kern.",
            strength_en: "Breaks player energy shields and hovers over walls.",
            strength_de: "Bricht Energieschilde und schwebt über Deckungen.",
            lore_en: "Born where runaway interrupts collide inside the Quantum Bus, this hovering gyroscope tears apart unstable barriers.",
            lore_de: "Entstanden, wo eskalierende Interrupts im Quantum Bus kollidieren, zerreißt dieses Gyroskop instabile Schilde.",
            tip_en: "Strafe between gold breaker lances and crack its eye with Railgun!",
            tip_de: "Weiche den goldenen Lanzen aus und triff das Auge mit der Railgun!",
            shield_breaker: true,
            accent: Color::srgb(0.30, 0.98, 0.80),
            showroom_scale: 0.72,
        },
        UnitKind::Boss(BossKind::CloudHydra) => EnemyShowroomInfo {
            kind,
            name_en: "Proprietary Cloud Hydra",
            name_de: "Proprietary Cloud Hydra",
            role_en: "APEX · SHIELD BREAKER",
            role_de: "APEX · SCHILDBRECHER",
            attack_en: "Multi-head breaker spreads, hazards & drone escorts.",
            attack_de: "Mehrkopf-Brecher-Salven, Giftzonen & Drohnen.",
            weakness_en: "rm -rf Plasma splashes heads; Livepatch blunts toxins.",
            weakness_de: "rm -rf Plasma trifft breit; Livepatch dämpft Schaden.",
            strength_en: "Massive armor pool & constant shield-breaker pressure.",
            strength_de: "Riesige Panzerung & permanenter Schildbrecher-Druck.",
            lore_en: "The three-headed sovereign of closed silos, descending over the Quantum Core to wrap open systems in endless lock-in.",
            lore_de: "Die dreiköpfige Herrscherin geschlossener Silos, die den Quantum Core in ewige Abhängigkeit sperren will.",
            tip_en: "Use Plasma + Overdrive Fever and stay moving between safe lanes!",
            tip_de: "Nutze Plasma + Overdrive Fever und wechsle ständig die Bahn!",
            shield_breaker: true,
            accent: Color::srgb(1.0, 0.84, 0.28),
            showroom_scale: 0.68,
        },
        _ => EnemyShowroomInfo {
            kind,
            name_en: "Unknown Threat",
            name_de: "Unbekannte Gefahr",
            role_en: "MALWARE",
            role_de: "MALWARE",
            attack_en: "Unknown anomaly signature.",
            attack_de: "Unbekannte Anomalie-Signatur.",
            weakness_en: "Focused squad fire.",
            weakness_de: "Konzentriertes Teamfeuer.",
            strength_en: "Unclassified armor.",
            strength_de: "Unklassifizierte Panzerung.",
            lore_en: "A mysterious rogue process detected along the system defense bus.",
            lore_de: "Ein geheimnisvoller Prozess entlang des System-Verteidigungsbusses.",
            tip_en: "Keep firing and multiplying your Tux squad!",
            tip_de: "Feuere weiter und vergrößere dein Tux-Team!",
            shield_breaker: false,
            accent: Color::srgb(0.60, 0.70, 0.85),
            showroom_scale: 1.25,
        },
    }
}

pub const MAX_RUN_HISTORY: usize = 100;
pub const MAX_PLAYER_NAME_LEN: usize = 20;

/// Recorded outcome of a single completed or lost run for the Ranking & Game History screen.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RunHistoryEntry {
    #[serde(default)]
    pub player_name: String,
    pub victory: bool,
    pub stage_index: usize,
    #[serde(default)]
    pub stage_name: String,
    #[serde(default)]
    pub endless: bool,
    #[serde(default)]
    pub daily: bool,
    pub score: u32,
    pub stars: u8,
    pub enemies_defeated: u32,
    pub commits_earned: u32,
    pub duration_secs: u32,
    pub timestamp: String,
    #[serde(default)]
    pub unix_secs: i64,
}

/// Deterministic run score combining combat performance, stars, stage depth, victory, and mode bonus.
pub fn compute_run_score(
    stats: &tuxfighter_sim::components::MatchStats,
    victory: bool,
    endless: bool,
) -> u32 {
    stats
        .enemies_defeated
        .saturating_mul(15)
        .saturating_add(stats.cves_neutralized.saturating_mul(25))
        .saturating_add(stats.civilians_rescued.saturating_mul(150))
        .saturating_add(stats.commits_earned.saturating_mul(5))
        .saturating_add(u32::from(stats.stars_earned).saturating_mul(350))
        .saturating_add((stats.level_index as u32).saturating_mul(120))
        .saturating_add(if victory { 600 } else { 0 })
        .saturating_add(if endless { 250 } else { 0 })
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct SaveProfile {
    pub schema_version: u32,
    pub total_commits: u32,
    pub current_stage: usize,
    pub highest_unlocked_stage: usize,
    #[serde(default)]
    pub highest_endless_stage: usize,
    #[serde(default)]
    pub daily_best_date: String,
    #[serde(default)]
    pub daily_best_depth: u32,
    pub unlocked_heroes: Vec<HeroId>,
    pub primary_hero: HeroId,
    pub partner_hero: Option<HeroId>,
    #[serde(default)]
    pub upgrades: RepositoryUpgrades,
    #[serde(default)]
    pub achievements: AchievementProgress,
    #[serde(default)]
    pub stage_stars: Vec<u8>,
    #[serde(default)]
    pub active_scarf: TuxScarfStyle,
    #[serde(default)]
    pub active_hat: TuxHatStyle,
    #[serde(default)]
    pub unlocked_hats: Vec<TuxHatStyle>,
    #[serde(default)]
    pub lifetime_enemies_defeated: u32,
    #[serde(default)]
    pub encountered_enemies: Vec<UnitKind>,
    #[serde(default)]
    pub intro_seen: bool,
    #[serde(default)]
    pub player_name: String,
    #[serde(default)]
    pub run_history: Vec<RunHistoryEntry>,
    pub settings: AppSettings,
}

impl SaveProfile {
    pub fn record_run(&mut self, entry: RunHistoryEntry) -> usize {
        self.run_history.push(entry);
        if self.run_history.len() > MAX_RUN_HISTORY {
            let excess = self.run_history.len() - MAX_RUN_HISTORY;
            self.run_history.drain(0..excess);
        }
        self.run_history.len() - 1
    }

    pub fn set_player_name(&mut self, name: &str, update_run_idx: Option<usize>) {
        let clamped: String = name.chars().take(MAX_PLAYER_NAME_LEN).collect();
        self.player_name = clamped.clone();
        if let Some(idx) = update_run_idx
            && let Some(entry) = self.run_history.get_mut(idx)
        {
            entry.player_name = clamped;
        }
    }

    pub fn ranked_runs(&self, limit: usize) -> Vec<&RunHistoryEntry> {
        let mut entries: Vec<&RunHistoryEntry> = self.run_history.iter().collect();
        entries.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| b.victory.cmp(&a.victory))
                .then_with(|| b.unix_secs.cmp(&a.unix_secs))
        });
        entries.truncate(limit);
        entries
    }

    pub fn recent_runs(&self, limit: usize) -> Vec<&RunHistoryEntry> {
        let mut entries: Vec<(usize, &RunHistoryEntry)> =
            self.run_history.iter().enumerate().collect();
        entries.sort_by(|(ia, a), (ib, b)| b.unix_secs.cmp(&a.unix_secs).then_with(|| ib.cmp(ia)));
        entries.into_iter().take(limit).map(|(_, e)| e).collect()
    }

    /// Resets campaign progress for a fresh New Game while preserving settings, player name,
    /// achievements, daily records, and full run history/rankings.
    pub fn reset_campaign_for_new_game(&mut self) {
        let preserved_difficulty = self.upgrades.difficulty;
        self.total_commits = 0;
        self.current_stage = 0;
        self.highest_unlocked_stage = 0;
        self.highest_endless_stage = 15;
        self.stage_stars.clear();
        self.unlocked_heroes = vec![HeroId::CuteTux, HeroId::Ferris];
        self.primary_hero = HeroId::CuteTux;
        self.partner_hero = Some(HeroId::Ferris);
        self.active_scarf = TuxScarfStyle::CyberCyan;
        self.active_hat = TuxHatStyle::None;
        self.unlocked_hats.clear();
        self.lifetime_enemies_defeated = 0;
        self.encountered_enemies.clear();
        self.intro_seen = true;
        self.upgrades = RepositoryUpgrades {
            difficulty: preserved_difficulty,
            ..RepositoryUpgrades::default()
        };
    }

    pub fn record_enemy_encounter(&mut self, kind: UnitKind) -> bool {
        if SHOWROOM_ENEMIES.contains(&kind) && !self.encountered_enemies.contains(&kind) {
            self.encountered_enemies.push(kind);
            true
        } else {
            false
        }
    }

    pub fn has_encountered_enemy(&self, kind: UnitKind) -> bool {
        if self.encountered_enemies.contains(&kind) {
            return true;
        }
        // Existing players who already cleared stages before the Showroom update get Stage 1 basics unlocked!
        if self.highest_unlocked_stage > 0
            && matches!(
                kind,
                UnitKind::TelemetryDrone | UnitKind::DrmLock | UnitKind::Boss(BossKind::SpiderMech)
            )
        {
            return true;
        }
        false
    }

    pub fn discovered_enemy_count(&self) -> usize {
        SHOWROOM_ENEMIES
            .iter()
            .filter(|&&k| self.has_encountered_enemy(k))
            .count()
    }

    pub fn stars_for_stage(&self, stage_idx: usize) -> u8 {
        self.stage_stars.get(stage_idx).copied().unwrap_or(0)
    }

    pub fn total_stars(&self) -> u32 {
        self.stage_stars.iter().map(|&s| s.min(3) as u32).sum()
    }

    pub fn record_stage_stars(&mut self, stage_idx: usize, stars: u8) {
        if self.stage_stars.len() <= stage_idx {
            self.stage_stars.resize(stage_idx + 1, 0);
        }
        let clamped = stars.min(3);
        if clamped > self.stage_stars[stage_idx] {
            self.stage_stars[stage_idx] = clamped;
        }
    }

    /// Checks all unlockable Tux Hats and auto-equips the newest unlocked hat!
    pub fn sync_hat_unlocks(&mut self) -> Vec<TuxHatStyle> {
        let mut newly = Vec::new();
        for &hat in &TuxHatStyle::ALL {
            if hat == TuxHatStyle::None {
                continue;
            }
            if hat.is_unlocked(self) && !self.unlocked_hats.contains(&hat) {
                self.unlocked_hats.push(hat);
                self.active_hat = hat;
                newly.push(hat);
            }
        }
        newly
    }

    /// Number of campaign stages (out of 15 Core Nodes) cleared with at least 1 star.
    pub fn nodes_liberated(&self) -> usize {
        (0..15).filter(|&i| self.stars_for_stage(i) > 0).count()
    }

    /// Returns a crisp, motivating "Next Goal" string spanning Hats, Campaign Acts, Scarves,
    /// Heroes, Endless Overdrive, and 45-Star mastery!
    pub fn next_unlock_goal(&self, is_de: bool) -> String {
        let kills = self.lifetime_enemies_defeated;
        let stars = self.total_stars();
        let liberated = self.nodes_liberated();
        let endless_depth = self.highest_endless_stage.saturating_sub(15);

        if kills < 15 {
            if is_de {
                format!("NÄCHSTE BELOHNUNG: Coole Sonnenbrille ({kills}/15 Gegner)")
            } else {
                format!("NEXT UNLOCK: Cool Shades Tux ({kills}/15 enemies)")
            }
        } else if stars < 1 {
            if is_de {
                "NÄCHSTE BELOHNUNG: Zauberer-Hut (Schaffe Stage 01!)".to_string()
            } else {
                "NEXT UNLOCK: Wizard Hat Tux (Clear Stage 01!)".to_string()
            }
        } else if kills < 50 {
            if is_de {
                format!("NÄCHSTE BELOHNUNG: Wikinger-Helm ({kills}/50 Gegner)")
            } else {
                format!("NEXT UNLOCK: Viking Helmet Tux ({kills}/50 enemies)")
            }
        } else if stars < 3 {
            if is_de {
                format!("NÄCHSTE BELOHNUNG: Turbo-Jetpack ({stars}/3 Sterne)")
            } else {
                format!("NEXT UNLOCK: Turbo Jetpack Tux ({stars}/3 Stars)")
            }
        } else if stars < 6 {
            if is_de {
                format!("NÄCHSTE BELOHNUNG: Königs-Krone ({stars}/6 Sterne)")
            } else {
                format!("NEXT UNLOCK: Royal Crown Tux ({stars}/6 Stars)")
            }
        } else if self.stars_for_stage(2) == 0 {
            if is_de {
                format!("AKT I ZIEL: Befreie S03 ({liberated}/15 Core Nodes)")
            } else {
                format!("ACT I GOAL: Liberate S03 ({liberated}/15 Core Nodes)")
            }
        } else if self.stars_for_stage(5) == 0 {
            if is_de {
                format!("AKT II ZIEL: Stoppe S06 ({liberated}/15 Core Nodes)")
            } else {
                format!("ACT II GOAL: Stop S06 Breach ({liberated}/15 Core Nodes)")
            }
        } else if stars < 12 {
            if is_de {
                format!("SCHAL-ZIEL: Crimson Root ({stars}/12 Sterne · {liberated}/15 Nodes)")
            } else {
                format!("SCARF GOAL: Crimson Root ({stars}/12 Stars · {liberated}/15 Nodes)")
            }
        } else if self.stars_for_stage(8) == 0 {
            if is_de {
                format!("AKT III ZIEL: Reinige S09 ({liberated}/15 Core Nodes)")
            } else {
                format!("ACT III GOAL: Purge S09 ({liberated}/15 Core Nodes)")
            }
        } else if self.unlocked_heroes.len() < 6 && self.total_commits < 1200 {
            let have = self.unlocked_heroes.len();
            if is_de {
                format!(
                    "TEAM-ZIEL: Neuer Hero ({have}/6 · {} Coins · {liberated}/15 Nodes)",
                    self.total_commits
                )
            } else {
                format!(
                    "SQUAD GOAL: Unlock Hero ({have}/6 · {} Coins · {liberated}/15 Nodes)",
                    self.total_commits
                )
            }
        } else if stars < 18 {
            if is_de {
                format!("SCHAL-ZIEL: Royal Arch ({stars}/18 Sterne · {liberated}/15 Nodes)")
            } else {
                format!("SCARF GOAL: Royal Arch ({stars}/18 Stars · {liberated}/15 Nodes)")
            }
        } else if self.stars_for_stage(11) == 0 {
            if is_de {
                format!("AKT IV ZIEL: Brich S12 ({liberated}/15 Core Nodes)")
            } else {
                format!("ACT IV GOAL: Shatter S12 ({liberated}/15 Core Nodes)")
            }
        } else if self.stars_for_stage(14) == 0 || liberated < 15 {
            if is_de {
                format!("FINALE: Besiege Cloud Hydra S15 ({liberated}/15 Core Nodes)")
            } else {
                format!("FINALE: Defeat Cloud Hydra S15 ({liberated}/15 Core Nodes)")
            }
        } else if endless_depth < 5 {
            if is_de {
                format!("ENDLESS ZIEL: Tiefe {endless_depth}/5 · {stars}/45 Sterne")
            } else {
                format!("ENDLESS GOAL: Depth {endless_depth}/5 · {stars}/45 Stars")
            }
        } else if endless_depth < 10 {
            if is_de {
                format!("ENDLESS ZIEL: Tiefe {endless_depth}/10 · {stars}/45 Sterne")
            } else {
                format!("ENDLESS GOAL: Depth {endless_depth}/10 · {stars}/45 Stars")
            }
        } else if endless_depth < 20 {
            if is_de {
                format!("APEX ZIEL: Endless Tiefe {endless_depth}/20 · {stars}/45 Sterne")
            } else {
                format!("APEX GOAL: Endless Depth {endless_depth}/20 · {stars}/45 Stars")
            }
        } else if stars < 45 {
            if is_de {
                format!("MEISTER-ZIEL: Gold-Sterne {stars}/45 · Tiefe {endless_depth}")
            } else {
                format!("MASTERY GOAL: Gold Stars {stars}/45 · Depth {endless_depth}")
            }
        } else if is_de {
            format!("SYSTEM FREI & GEMEISTERT! (45/45 Sterne · Endless {endless_depth})")
        } else {
            format!("SYSTEM FREE & MASTERED! (45/45 Stars · Endless {endless_depth})")
        }
    }
}

impl Default for SaveProfile {
    fn default() -> Self {
        Self {
            schema_version: 3,
            total_commits: 0,
            current_stage: 0,
            highest_unlocked_stage: 0,
            highest_endless_stage: 15,
            daily_best_date: String::new(),
            daily_best_depth: 0,
            unlocked_heroes: vec![HeroId::CuteTux, HeroId::Ferris],
            primary_hero: HeroId::CuteTux,
            partner_hero: Some(HeroId::Ferris),
            upgrades: RepositoryUpgrades::default(),
            achievements: AchievementProgress::default(),
            stage_stars: Vec::new(),
            active_scarf: TuxScarfStyle::CyberCyan,
            active_hat: TuxHatStyle::None,
            unlocked_hats: Vec::new(),
            lifetime_enemies_defeated: 0,
            encountered_enemies: Vec::new(),
            intro_seen: false,
            player_name: String::new(),
            run_history: Vec::new(),
            settings: AppSettings::default(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub fn load_profile() -> SaveProfile {
    let Some(window) = web_sys::window() else {
        return SaveProfile::default();
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return SaveProfile::default();
    };
    storage
        .get_item("tuxfighter_profile_v2")
        .ok()
        .flatten()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
pub fn save_profile(profile: &SaveProfile) {
    if let Some(window) = web_sys::window()
        && let Ok(Some(storage)) = window.local_storage()
        && let Ok(json) = serde_json::to_string(profile)
    {
        let _ = storage.set_item("tuxfighter_profile_v2", &json);
    }
}

#[cfg(not(target_arch = "wasm32"))]
static PLATFORM_SAVE_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

#[cfg(not(target_arch = "wasm32"))]
pub fn set_platform_save_dir(path: String) {
    if !path.is_empty() {
        let _ = PLATFORM_SAVE_DIR.set(std::path::PathBuf::from(path));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn resolve_save_dir() -> Option<std::path::PathBuf> {
    if let Some(dir) = PLATFORM_SAVE_DIR.get() {
        return Some(dir.clone());
    }
    directories::ProjectDirs::from("org", "friesoft", "tuxfighter")
        .map(|d| d.data_dir().to_path_buf())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_profile() -> SaveProfile {
    let Some(dir) = resolve_save_dir() else {
        return SaveProfile::default();
    };
    let path = dir.join("profile_v2.json");
    std::fs::read_to_string(path)
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_profile(profile: &SaveProfile) {
    let Some(dir) = resolve_save_dir() else {
        return;
    };
    if std::fs::create_dir_all(&dir).is_ok()
        && let Ok(json) = serde_json::to_string_pretty(profile)
    {
        let _ = std::fs::write(dir.join("profile_v2.json"), json);
    }
}

pub struct WeaponShowroomInfo {
    pub kind: tuxfighter_sim::components::WeaponKind,
    pub name_en: &'static str,
    pub name_de: &'static str,
    pub role_en: &'static str,
    pub role_de: &'static str,
    pub pattern_en: &'static str,
    pub pattern_de: &'static str,
    pub best_against_en: &'static str,
    pub best_against_de: &'static str,
    pub traits_en: &'static str,
    pub traits_de: &'static str,
    pub counter_tip_en: &'static str,
    pub counter_tip_de: &'static str,
    pub lore_en: &'static str,
    pub lore_de: &'static str,
    pub special_badge_en: &'static str,
    pub special_badge_de: &'static str,
    pub dmg_pct: f32,
    pub rof_pct: f32,
    pub spec_pct: f32,
    pub accent: Color,
    pub showroom_scale: f32,
}

impl WeaponShowroomInfo {
    pub fn name(&self, is_de: bool) -> &'static str {
        if is_de { self.name_de } else { self.name_en }
    }
    pub fn role(&self, is_de: bool) -> &'static str {
        if is_de { self.role_de } else { self.role_en }
    }
    pub fn pattern(&self, is_de: bool) -> &'static str {
        if is_de {
            self.pattern_de
        } else {
            self.pattern_en
        }
    }
    pub fn best_against(&self, is_de: bool) -> &'static str {
        if is_de {
            self.best_against_de
        } else {
            self.best_against_en
        }
    }
    pub fn traits(&self, is_de: bool) -> &'static str {
        if is_de {
            self.traits_de
        } else {
            self.traits_en
        }
    }
    pub fn tip(&self, is_de: bool) -> &'static str {
        if is_de {
            self.counter_tip_de
        } else {
            self.counter_tip_en
        }
    }
    pub fn lore(&self, is_de: bool) -> &'static str {
        if is_de { self.lore_de } else { self.lore_en }
    }
    pub fn special_badge(&self, is_de: bool) -> &'static str {
        if is_de {
            self.special_badge_de
        } else {
            self.special_badge_en
        }
    }
}

pub fn weapon_showroom_info(kind: tuxfighter_sim::components::WeaponKind) -> WeaponShowroomInfo {
    use tuxfighter_sim::components::WeaponKind;
    match kind {
        WeaponKind::PingPistol => WeaponShowroomInfo {
            kind,
            name_en: "ping Pistol",
            name_de: "ping Pistol",
            role_en: "TIER 0 · SIDEARM",
            role_de: "TIER 0 · SEITENWAFFE",
            pattern_en: "Single rapid cyan ICMP pulse straight forward.",
            pattern_de: "Schneller einzelner Cyan-ICMP-Impuls nach vorn.",
            best_against_en: "Packet Siphon Leeches & agile Scouts.",
            best_against_de: "Packet Siphon Leeches & schnelle Scouts.",
            traits_en: "Lightweight cadence, low per-shot punch.",
            traits_de: "Hohe Kadenz, aber geringe Schlagkraft pro Schuss.",
            counter_tip_en: "Shoot glowing blue Weapon Crates quickly to upgrade!",
            counter_tip_de: "Schieße blaue Waffenkisten ab, um schnell aufzurüsten!",
            lore_en: "Classic ICMP echo diagnostic tool pressed into frontline duty. Fast, reliable, and humble — ideal until heavier packages arrive.",
            lore_de: "Das klassische ICMP-Diagnosewerkzeug im Fronteinsatz. Schnell und zuverlässig, bis stärkere Pakete landen.",
            special_badge_en: "RAPID PING",
            special_badge_de: "SCHNELL-PING",
            dmg_pct: 24.0,
            rof_pct: 70.0,
            spec_pct: 25.0,
            accent: Color::srgb(0.28, 0.90, 1.0),
            showroom_scale: 1.55,
        },
        WeaponKind::ShPeaShooter => WeaponShowroomInfo {
            kind,
            name_en: "sh Pulse Blaster",
            name_de: "sh Pulse Blaster",
            role_en: "TIER 1 · CARBINE",
            role_de: "TIER 1 · KARABINER",
            pattern_en: "Balanced steady energy bolts down the center lane.",
            pattern_de: "Ausgewogene stabile Energiebolzen in der Spur.",
            best_against_en: "Early Telemetry Drones & unarmored flankers.",
            best_against_de: "Frühe Telemetry Drones & leichte Flanker.",
            traits_en: "Reliable recoil and solid gate-charging rhythm.",
            traits_de: "Zuverlässiges Tempo und solides Aufladen von Gates.",
            counter_tip_en: "Aim bolts through cyan street arrows for +38% Overclock power!",
            counter_tip_de: "Schieße durch Cyan-Straßenpfeile für +38% Overclock-Kraft!",
            lore_en: "Standard-issue POSIX shell carbine issued to every new Tux recruit. Nothing beats clean scripts and crisp trigger control.",
            lore_de: "Der Standard-POSIX-Karabiner jedes Tux-Rekruten. Nichts schlägt saubere Skripte und präzise Kontrolle.",
            special_badge_en: "BALANCED",
            special_badge_de: "AUSGEWOGEN",
            dmg_pct: 38.0,
            rof_pct: 62.0,
            spec_pct: 40.0,
            accent: Color::srgb(0.24, 0.88, 1.0),
            showroom_scale: 1.38,
        },
        WeaponKind::GrepTriSpread => WeaponShowroomInfo {
            kind,
            name_en: "grep 3-Way Spread",
            name_de: "grep 3-Way Spread",
            role_en: "TIER 2 · FAN SHOTGUN",
            role_de: "TIER 2 · FÄCHER-SCHROT",
            pattern_en: "Triple wide fan burst sweeping left, center, and right.",
            pattern_de: "Dreifach-Fächer deckt links, Mitte und rechts ab.",
            best_against_en: "Zero-Day Specters, DNS Spores & wide drone packs.",
            best_against_de: "Zero-Day Specter, DNS Spores & breite Schwärme.",
            traits_en: "Wide horizontal coverage shreds dodging flankers.",
            traits_de: "Breite Abdeckung trifft ausweichende Flanker mühelos.",
            counter_tip_en: "Push close to armored brutes so all 3 bolts connect!",
            counter_tip_de: "Geh nah an schwere Gegner heran, damit alle 3 Bolzen treffen!",
            lore_en: "Engineered from regex pattern-matching cores, grep's tri-barrel volley scans the entire highway and strips away sneaky flankers.",
            lore_de: "Aus Regex-Kernen gebaut: Die Dreifach-Salve durchkämmt die gesamte Spur und erwischt selbst flinke Flanker.",
            special_badge_en: "3-WAY FAN",
            special_badge_de: "3-FACH-FÄCHER",
            dmg_pct: 52.0,
            rof_pct: 52.0,
            spec_pct: 68.0,
            accent: Color::srgb(0.26, 0.98, 0.56),
            showroom_scale: 1.32,
        },
        WeaponKind::GccRailgun => WeaponShowroomInfo {
            kind,
            name_en: "gcc -O3 Railgun",
            name_de: "gcc -O3 Railgun",
            role_en: "TIER 3 · RAILGUN",
            role_de: "TIER 3 · RAILGUN",
            pattern_en: "High-velocity golden slug piercing 3 targets in a line.",
            pattern_de: "Ultraschnelles Gold-Projektil durchschlägt 3 Ziele.",
            best_against_en: "DRM Locks, Kernel Ogres, Crypto Miners & Wardens.",
            best_against_de: "DRM Locks, Kernel Ogres, Crypto Miner & Wardens.",
            traits_en: "Armor-shredding bonus damage + natural line pierce.",
            traits_de: "Rüstungsbrechender Schaden + natürliches Durchschlagen.",
            counter_tip_en: "Line up heavy rows or shoot through cyan arrows for pierce x4!",
            counter_tip_de: "Reihe schwere Gegner auf oder schieße durch Cyan-Pfeile für Pierce x4!",
            lore_en: "Compiled with aggressive -O3 optimizations, twin golden magnetic rails accelerate solid binary slugs straight through armored phalanxes.",
            lore_de: "Mit aggressiver -O3-Optimierung beschleunigen goldene Rails Binär-Geschosse direkt durch gepanzerte Reihen.",
            special_badge_en: "PIERCE x3",
            special_badge_de: "PIERCE x3",
            dmg_pct: 78.0,
            rof_pct: 42.0,
            spec_pct: 85.0,
            accent: Color::srgb(1.0, 0.85, 0.28),
            showroom_scale: 1.25,
        },
        WeaponKind::SystemdMinigun => WeaponShowroomInfo {
            kind,
            name_en: "systemd Minigun",
            name_de: "systemd Minigun",
            role_en: "TIER 4 · TWIN ROTARY",
            role_de: "TIER 4 · TWIN-ROTOR",
            pattern_en: "Blistering dual spinning violet barrel stream.",
            pattern_de: "Extrem schneller doppelter Violett-Kugelhagel.",
            best_against_en: "Packet Siphons, Boss shields & dense late waves.",
            best_against_de: "Packet Siphons, Boss-Schilde & späte Wellen.",
            traits_en: "Highest sustained fire rate and rapid Ultimate charge.",
            traits_de: "Höchste Dauerfeuerrate und blitzschnelles Ultimate-Charge.",
            counter_tip_en: "Keep dodging power-downs so you never lose your fire rate!",
            counter_tip_de: "Meide Power-Downs, um deine enorme Feuerrate zu behalten!",
            lore_en: "Spawning parallel worker threads at dizzying RPM, the twin systemd rotary cannon overwhelms regenerating threats and shatters Boss barriers.",
            lore_de: "Startet parallele Worker-Threads bei irrer Drehzahl: überwältigt Regeneratoren und bricht Boss-Schilde.",
            special_badge_en: "TWIN ROTARY",
            special_badge_de: "TWIN-ROTOR",
            dmg_pct: 72.0,
            rof_pct: 98.0,
            spec_pct: 76.0,
            accent: Color::srgb(0.82, 0.48, 1.0),
            showroom_scale: 1.32,
        },
        WeaponKind::RmRfPlasma => WeaponShowroomInfo {
            kind,
            name_en: "rm -rf Plasma",
            name_de: "rm -rf Plasma",
            role_en: "TIER 5 · EPIC CANNON",
            role_de: "TIER 5 · EPISCHE KANONE",
            pattern_en: "Colossal magenta plasma orb exploding on impact.",
            pattern_de: "Riesige Magenta-Plasmakugel mit Explosions-AoE.",
            best_against_en: "Fork Bomb Imps, Bloatware Cubes, Botnet Hives & Bosses.",
            best_against_de: "Fork Bomb Imps, Bloatware Cubes, Botnet Hives & Bosse.",
            traits_en: "Massive AoE splash stops Fork Bombs from splitting!",
            traits_de: "Riesiger Flächenschaden stoppt Fork-Bomb-Splits!",
            counter_tip_en: "Guard this weapon tightly — dodge red Weapon -1 traps!",
            counter_tip_de: "Beschütze diese Waffe — weiche roten Waffe-1-Fallen aus!",
            lore_en: "Handle with extreme respect. Its orbiting containment rings compress volatile root-level plasma capable of recursively erasing whole enemy squads.",
            lore_de: "Mit äußerstem Respekt behandeln: Die rotierenden Ringe komprimieren Plasma, das ganze Wellen rekursiv auslöscht.",
            special_badge_en: "AOE SPLASH",
            special_badge_de: "AOE-EXPLOSION",
            dmg_pct: 100.0,
            rof_pct: 36.0,
            spec_pct: 100.0,
            accent: Color::srgb(1.0, 0.34, 0.62),
            showroom_scale: 1.28,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tuxfighter_sim::components::MatchStats;

    fn sample_stats(level: usize, kills: u32, cves: u32, commits: u32, stars: u8) -> MatchStats {
        MatchStats {
            level_index: level,
            stage_name: format!("Stage {level:02}"),
            enemies_defeated: kills,
            cves_neutralized: cves,
            commits_earned: commits,
            stars_earned: stars,
            ..MatchStats::default()
        }
    }

    #[test]
    fn compute_run_score_rewards_victory_stars_and_endless() {
        let loss_stats = sample_stats(2, 10, 1, 20, 0);
        let win_stats = sample_stats(2, 10, 1, 20, 3);
        let loss_score = compute_run_score(&loss_stats, false, false);
        let win_score = compute_run_score(&win_stats, true, false);
        let endless_score = compute_run_score(&win_stats, true, true);
        assert_eq!(loss_score, 10 * 15 + 25 + 20 * 5 + 2 * 120);
        assert_eq!(win_score, loss_score + 3 * 350 + 600);
        assert_eq!(endless_score, win_score + 250);
    }

    #[test]
    fn record_run_caps_history_and_sorts_ranked_and_recent() {
        let mut profile = SaveProfile::default();
        for i in 0..(MAX_RUN_HISTORY + 5) {
            profile.record_run(RunHistoryEntry {
                player_name: format!("P{i}"),
                victory: i % 2 == 0,
                stage_index: 1 + (i % 10),
                stage_name: "Test".to_string(),
                endless: false,
                daily: false,
                score: (i as u32) * 10,
                stars: 1,
                enemies_defeated: i as u32,
                commits_earned: 5,
                duration_secs: 60,
                timestamp: format!("2026-12-27 12:{:02}", i % 60),
                unix_secs: 1000 + i as i64,
            });
        }
        assert_eq!(profile.run_history.len(), MAX_RUN_HISTORY);
        let top = profile.ranked_runs(3);
        assert_eq!(top.len(), 3);
        assert!(top[0].score >= top[1].score && top[1].score >= top[2].score);
        let recent = profile.recent_runs(2);
        assert_eq!(recent[0].unix_secs, 1000 + (MAX_RUN_HISTORY + 4) as i64);
        assert_eq!(recent[1].unix_secs, 1000 + (MAX_RUN_HISTORY + 3) as i64);
    }

    #[test]
    fn reset_campaign_preserves_history_name_and_settings() {
        let mut profile = SaveProfile {
            total_commits: 999,
            current_stage: 5,
            highest_unlocked_stage: 6,
            stage_stars: vec![3, 2, 1],
            lifetime_enemies_defeated: 123,
            ..SaveProfile::default()
        };
        profile.unlocked_heroes.push(HeroId::Konqi);
        profile.upgrades.fire_rate_level = 4;
        profile.settings.show_fps = true;
        profile.set_player_name("Alice", None);
        let idx = profile.record_run(RunHistoryEntry {
            player_name: "Alice".to_string(),
            victory: true,
            stage_index: 5,
            stage_name: "Optic Spine".to_string(),
            endless: false,
            daily: false,
            score: 2400,
            stars: 3,
            enemies_defeated: 40,
            commits_earned: 80,
            duration_secs: 95,
            timestamp: "2026-12-27 20:00 UTC".to_string(),
            unix_secs: 1_798_401_600,
        });
        profile.set_player_name("Bob", Some(idx));
        profile.reset_campaign_for_new_game();

        assert_eq!(profile.total_commits, 0);
        assert_eq!(profile.current_stage, 0);
        assert_eq!(profile.highest_unlocked_stage, 0);
        assert!(profile.stage_stars.is_empty());
        assert_eq!(profile.lifetime_enemies_defeated, 0);
        assert_eq!(profile.upgrades.fire_rate_level, 1);
        assert_eq!(
            profile.unlocked_heroes,
            vec![HeroId::CuteTux, HeroId::Ferris]
        );
        assert!(profile.intro_seen);
        assert!(profile.settings.show_fps);
        assert_eq!(profile.player_name, "Bob");
        assert_eq!(profile.run_history.len(), 1);
        assert_eq!(profile.run_history[0].player_name, "Bob");
    }

    #[test]
    fn old_save_json_defaults_player_name_and_run_history() {
        let base = SaveProfile::default();
        let mut val = serde_json::to_value(&base).expect("serialize profile");
        let obj = val.as_object_mut().expect("object");
        obj.remove("player_name");
        obj.remove("run_history");
        let parsed: SaveProfile = serde_json::from_value(val).expect("deserialize legacy");
        assert!(parsed.player_name.is_empty());
        assert!(parsed.run_history.is_empty());
    }

    #[test]
    fn next_unlock_goal_progresses_through_hats_campaign_and_endless() {
        let mut p = SaveProfile::default();
        p.stage_stars.resize(15, 0);
        assert!(p.next_unlock_goal(false).contains("Cool Shades"));

        p.lifetime_enemies_defeated = 20;
        assert!(p.next_unlock_goal(false).contains("Wizard Hat"));

        p.stage_stars[0] = 3;
        assert!(p.next_unlock_goal(false).contains("Viking Helmet"));

        p.lifetime_enemies_defeated = 60;
        p.stage_stars[1] = 3;
        assert!(p.next_unlock_goal(false).contains("ACT I GOAL"));
        assert_eq!(p.nodes_liberated(), 2);

        p.stage_stars[2] = 3;
        assert!(p.next_unlock_goal(false).contains("ACT II GOAL"));

        p.stage_stars[5] = 3;
        assert!(p.next_unlock_goal(false).contains("ACT III GOAL"));

        // Clear all 15 stages with 2 stars each (30 stars) and verify Endless goal appears!
        p.stage_stars.fill(2);
        p.total_commits = 2000;
        assert_eq!(p.nodes_liberated(), 15);
        assert!(p.next_unlock_goal(false).contains("ENDLESS GOAL"));

        // Push Endless depth to 20 and max all 45 stars!
        p.highest_endless_stage = 35;
        assert!(p.next_unlock_goal(false).contains("MASTERY GOAL"));
        p.stage_stars.fill(3);
        assert!(p.next_unlock_goal(false).contains("SYSTEM FREE & MASTERED"));
        assert!(
            p.next_unlock_goal(true)
                .contains("SYSTEM FREI & GEMEISTERT")
        );
    }
}
