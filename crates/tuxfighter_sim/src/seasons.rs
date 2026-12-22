use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Seasonal events supported offline across all platforms via local calendar date
/// (with an optional player override in Settings).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SeasonId {
    #[default]
    None,
    /// Dec 1 – Dec 28: Snowy PBR arena, Santa-hat Cute Tux, gift crates, hot cocoa charge bonus.
    Christmas,
    /// Dec 29 – Jan 5: Midnight/gold arena, fireworks bursts, Epoch Rollover +25% Commits.
    NewYear,
    /// Easter Sunday (-7d .. +4d): Spring pastel arena, Bunny-ears Cute Tux, Golden Egg crates.
    Easter,
    /// Oct 20 – Nov 2: Spooky purple/orange arena, Witch-hat Cute Tux, pumpkin crates.
    Halloween,
    /// Aug 22 – Aug 28 (Linux's birthday Aug 25): Golden Kernel Crown Tux & 1.5x Commits.
    KernelDay,
}

impl SeasonId {
    pub const ALL: [SeasonId; 6] = [
        SeasonId::None,
        SeasonId::Christmas,
        SeasonId::NewYear,
        SeasonId::Easter,
        SeasonId::Halloween,
        SeasonId::KernelDay,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            SeasonId::None => "Standard",
            SeasonId::Christmas => "Kernel Frost (Christmas)",
            SeasonId::NewYear => "Epoch Rollover (New Year)",
            SeasonId::Easter => "Easter Egg Hunt",
            SeasonId::Halloween => "Zombie Process Night (Halloween)",
            SeasonId::KernelDay => "Linux Kernel Day (Aug 25)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            SeasonId::None => "Standard",
            SeasonId::Christmas => "Christmas",
            SeasonId::NewYear => "New Year",
            SeasonId::Easter => "Easter",
            SeasonId::Halloween => "Halloween",
            SeasonId::KernelDay => "Kernel Day",
        }
    }

    pub fn modifiers(self) -> SeasonModifiers {
        match self {
            SeasonId::None => SeasonModifiers {
                commits_mult: 1.0,
                charge_mult: 1.0,
                golden_egg_bonus: false,
                banner_tagline: "",
            },
            SeasonId::Christmas => SeasonModifiers {
                commits_mult: 1.20,
                charge_mult: 1.15,
                golden_egg_bonus: false,
                banner_tagline: "KERNEL FROST EVENT: +20% Commits & +15% Team-Up Charge!",
            },
            SeasonId::NewYear => SeasonModifiers {
                commits_mult: 1.25,
                charge_mult: 1.10,
                golden_egg_bonus: false,
                banner_tagline: "EPOCH ROLLOVER EVENT: Fireworks Active & +25% Commits!",
            },
            SeasonId::Easter => SeasonModifiers {
                commits_mult: 1.15,
                charge_mult: 1.05,
                golden_egg_bonus: true,
                banner_tagline: "EASTER EGG HUNT: Crates drop Golden Egg Commits & Charge!",
            },
            SeasonId::Halloween => SeasonModifiers {
                commits_mult: 1.20,
                charge_mult: 1.12,
                golden_egg_bonus: false,
                banner_tagline: "ZOMBIE PROCESS NIGHT: Pumpkin Crates & +20% Commits!",
            },
            SeasonId::KernelDay => SeasonModifiers {
                commits_mult: 1.50,
                charge_mult: 1.20,
                golden_egg_bonus: false,
                banner_tagline: "HAPPY BIRTHDAY LINUX! +50% Commits & Golden Crown Tux!",
            },
        }
    }

    /// Resolves the active seasonal event for a Gregorian calendar `(year, month, day)`.
    pub fn for_date(year: i32, month: u32, day: u32) -> Self {
        if month == 12 && (1..=28).contains(&day) {
            return SeasonId::Christmas;
        }
        if (month == 12 && day >= 29) || (month == 1 && day <= 5) {
            return SeasonId::NewYear;
        }
        if month == 8 && (22..=28).contains(&day) {
            return SeasonId::KernelDay;
        }
        if (month == 10 && day >= 20) || (month == 11 && day <= 2) {
            return SeasonId::Halloween;
        }
        let (e_month, e_day) = easter_sunday(year);
        let today_ord = day_of_year(year, month, day);
        let easter_ord = day_of_year(year, e_month, e_day);
        if today_ord >= easter_ord - 7 && today_ord <= easter_ord + 4 {
            return SeasonId::Easter;
        }
        SeasonId::None
    }
}

/// Player preference for seasonal events (allows previewing or turning off seasonal visuals).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SeasonPreference {
    #[default]
    Auto,
    Force(SeasonId),
    Disabled,
}

impl SeasonPreference {
    pub fn resolve(self, auto_season: SeasonId) -> SeasonId {
        match self {
            SeasonPreference::Auto => auto_season,
            SeasonPreference::Force(s) => s,
            SeasonPreference::Disabled => SeasonId::None,
        }
    }

    pub fn next(self) -> Self {
        match self {
            SeasonPreference::Auto => SeasonPreference::Force(SeasonId::Christmas),
            SeasonPreference::Force(SeasonId::Christmas) => {
                SeasonPreference::Force(SeasonId::NewYear)
            }
            SeasonPreference::Force(SeasonId::NewYear) => SeasonPreference::Force(SeasonId::Easter),
            SeasonPreference::Force(SeasonId::Easter) => {
                SeasonPreference::Force(SeasonId::Halloween)
            }
            SeasonPreference::Force(SeasonId::Halloween) => {
                SeasonPreference::Force(SeasonId::KernelDay)
            }
            SeasonPreference::Force(SeasonId::KernelDay) => SeasonPreference::Disabled,
            SeasonPreference::Force(SeasonId::None) | SeasonPreference::Disabled => {
                SeasonPreference::Auto
            }
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SeasonPreference::Auto => "Auto (Calendar)",
            SeasonPreference::Force(s) => s.short_label(),
            SeasonPreference::Disabled => "Off",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SeasonModifiers {
    pub commits_mult: f32,
    pub charge_mult: f32,
    pub golden_egg_bonus: bool,
    pub banner_tagline: &'static str,
}

/// Active seasonal state & current calendar date (used by Daily Build seed + Seasonal events).
#[derive(Resource, Debug, Clone, Copy)]
pub struct ActiveSeason {
    pub season: SeasonId,
    pub auto_season: SeasonId,
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Default for ActiveSeason {
    fn default() -> Self {
        Self::from_ymd(2026, 6, 15, SeasonPreference::Auto)
    }
}

impl ActiveSeason {
    pub fn from_ymd(year: i32, month: u32, day: u32, pref: SeasonPreference) -> Self {
        let auto_season = SeasonId::for_date(year, month, day);
        Self {
            season: pref.resolve(auto_season),
            auto_season,
            year,
            month,
            day,
        }
    }

    pub fn apply_preference(&mut self, pref: SeasonPreference) {
        self.season = pref.resolve(self.auto_season);
    }

    /// Deterministic integer date key (`YYYYMMDD`) used to seed Daily Build stages identically
    /// across Linux, Windows, WebGPU, and Android.
    pub fn date_key(&self) -> u64 {
        (self.year.max(2000) as u64) * 10_000 + (self.month as u64) * 100 + (self.day as u64)
    }

    pub fn date_string(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn modifiers(&self) -> SeasonModifiers {
        self.season.modifiers()
    }
}

/// Pure-Rust Anonymous Gregorian Computus (Meeus/Jones/Butcher) returning `(month, day)` of
/// Easter Sunday for any Gregorian year.
pub fn easter_sunday(year: i32) -> (u32, u32) {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = ((h + l - 7 * m + 114) % 31) + 1;
    (month as u32, day as u32)
}

/// Converts Unix timestamp seconds (UTC) into Gregorian `(year, month, day)` using Howard
/// Hinnant's exact civil-from-days algorithm (zero external date crates needed).
pub fn ymd_from_unix_secs(unix_secs: i64) -> (i32, u32, u32) {
    let z = unix_secs.div_euclid(86_400) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    (year, m as u32, d as u32)
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn day_of_year(year: i32, month: u32, day: u32) -> i32 {
    const CUM_DAYS: [i32; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let idx = month.clamp(1, 12) as usize - 1;
    let leap = if month > 2 && is_leap_year(year) {
        1
    } else {
        0
    };
    CUM_DAYS[idx] + leap + day as i32
}
