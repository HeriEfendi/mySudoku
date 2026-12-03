use std::collections::HashSet;

use super::cancellation::CancellationToken;
use super::classic_rating::{
    ClassicDifficulty, RATED_CLASSIC_GENERATOR_VERSION, RatedGenerationError, RatedPuzzle,
    generate_classic_at_difficulty_cancellable,
};

pub const DAILY_FIRST_RELEASE_DATE: &str = "2026-12-01";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DailySeedError {
    InvalidDate,
    DateBeforeRelease,
    FutureDate,
    InvalidMode,
    InvalidGeneratorVersion,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DailyGenerationError {
    Seed(DailySeedError),
    Generation(RatedGenerationError),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DailyStreakSummary {
    pub current_streak: u32,
    pub best_streak: u32,
    pub total_completed: u32,
}

pub fn derive_daily_seed(
    date_iso: &str,
    mode: &str,
    generator_version: u16,
) -> Result<u64, DailySeedError> {
    if !is_valid_iso_date(date_iso) {
        return Err(DailySeedError::InvalidDate);
    }
    if !matches!(mode, "classic" | "killer") {
        return Err(DailySeedError::InvalidMode);
    }
    if generator_version == 0 {
        return Err(DailySeedError::InvalidGeneratorVersion);
    }

    let input = format!("mysudoku-daily|{date_iso}|{mode}|{generator_version}");
    Ok(input.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    }))
}

pub fn validate_daily_date(date_iso: &str, today_iso: &str) -> Result<(), DailySeedError> {
    if !is_valid_iso_date(date_iso) || !is_valid_iso_date(today_iso) {
        return Err(DailySeedError::InvalidDate);
    }
    if date_iso < DAILY_FIRST_RELEASE_DATE {
        return Err(DailySeedError::DateBeforeRelease);
    }
    if date_iso > today_iso {
        return Err(DailySeedError::FutureDate);
    }
    Ok(())
}

pub fn daily_difficulty_for_seed(seed: u64) -> ClassicDifficulty {
    match seed % 4 {
        0 => ClassicDifficulty::Easy,
        1 => ClassicDifficulty::Medium,
        2 => ClassicDifficulty::Hard,
        _ => ClassicDifficulty::Expert,
    }
}

pub fn generate_daily_classic_for_version(
    date_iso: &str,
    generator_version: u16,
    cancellation: &CancellationToken,
) -> Result<RatedPuzzle, DailyGenerationError> {
    match generator_version {
        RATED_CLASSIC_GENERATOR_VERSION => {
            let seed = derive_daily_seed(date_iso, "classic", generator_version)
                .map_err(DailyGenerationError::Seed)?;
            let difficulty = daily_difficulty_for_seed(seed);
            generate_classic_at_difficulty_cancellable(seed, difficulty, 1_000, cancellation)
                .map_err(DailyGenerationError::Generation)
        }
        _ => Err(DailyGenerationError::Seed(
            DailySeedError::InvalidGeneratorVersion,
        )),
    }
}

pub fn prev_iso_date(date_iso: &str) -> Option<String> {
    let (year, month, day) = parse_iso_date(date_iso)?;
    if day > 1 {
        return Some(format!("{year:04}-{month:02}-{:02}", day - 1));
    }
    if month > 1 {
        let prev_month = month - 1;
        let prev_day = days_in_month(year, prev_month)?;
        return Some(format!("{year:04}-{prev_month:02}-{prev_day:02}"));
    }
    if year > 0 {
        return Some(format!("{:04}-12-31", year - 1));
    }
    None
}

pub fn calculate_daily_streak(
    completed_dates: &HashSet<String>,
    today_iso: &str,
) -> DailyStreakSummary {
    let valid_dates: HashSet<&str> = completed_dates
        .iter()
        .map(String::as_str)
        .filter(|date| is_valid_iso_date(date) && *date <= today_iso)
        .collect();

    let total_completed = valid_dates.len() as u32;
    if valid_dates.is_empty() || !is_valid_iso_date(today_iso) {
        return DailyStreakSummary {
            current_streak: 0,
            best_streak: 0,
            total_completed: 0,
        };
    }

    let start_cursor = if valid_dates.contains(today_iso) {
        Some(today_iso.to_owned())
    } else {
        prev_iso_date(today_iso).filter(|yesterday| valid_dates.contains(yesterday.as_str()))
    };

    let mut current_streak = 0_u32;
    let mut cursor = start_cursor;
    while let Some(date) = cursor {
        if !valid_dates.contains(date.as_str()) {
            break;
        }
        current_streak += 1;
        cursor = prev_iso_date(&date);
    }

    let mut sorted: Vec<&str> = valid_dates.into_iter().collect();
    sorted.sort_unstable();

    let mut best_streak = 0_u32;
    let mut run = 0_u32;
    let mut previous: Option<&str> = None;
    for date in sorted {
        let consecutive = previous
            .and_then(|prev| prev_iso_date(date).map(|expected_prev| expected_prev == prev))
            .unwrap_or(false);
        run = if consecutive { run + 1 } else { 1 };
        best_streak = best_streak.max(run);
        previous = Some(date);
    }

    DailyStreakSummary {
        current_streak,
        best_streak,
        total_completed,
    }
}

pub fn is_valid_iso_date(date: &str) -> bool {
    parse_iso_date(date).is_some()
}

fn parse_iso_date(date: &str) -> Option<(u16, u8, u8)> {
    let bytes = date.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes
            .iter()
            .enumerate()
            .any(|(index, byte)| !matches!(index, 4 | 7) && !byte.is_ascii_digit())
    {
        return None;
    }

    let year = date[0..4].parse::<u16>().ok()?;
    let month = date[5..7].parse::<u8>().ok()?;
    let day = date[8..10].parse::<u8>().ok()?;
    let month_days = days_in_month(year, month)?;
    (1..=month_days)
        .contains(&day)
        .then_some((year, month, day))
}

fn days_in_month(year: u16, month: u8) -> Option<u8> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 if year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100)) => {
            Some(29)
        }
        2 => Some(28),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::killer::{KILLER_GENERATOR_VERSION, generate_unique_killer};
    use crate::domain::sudoku::generate_unique;

    #[test]
    fn daily_seed_is_stable_and_scoped_by_date_mode_and_generator_version() {
        let seed = derive_daily_seed("2024-02-29", "classic", 2).expect("date should be valid");
        assert_eq!(seed, derive_daily_seed("2024-02-29", "classic", 2).unwrap());
        assert_ne!(seed, derive_daily_seed("2024-03-01", "classic", 2).unwrap());
        assert_ne!(seed, derive_daily_seed("2024-02-29", "killer", 2).unwrap());
        assert_ne!(seed, derive_daily_seed("2024-02-29", "classic", 3).unwrap());
    }

    #[test]
    fn validates_iso_dates_and_generator_metadata() {
        assert_eq!(
            derive_daily_seed("2023-02-29", "classic", 1),
            Err(DailySeedError::InvalidDate)
        );
        assert_eq!(
            derive_daily_seed("2024-02-29", "unknown", 1),
            Err(DailySeedError::InvalidMode)
        );
        assert_eq!(
            derive_daily_seed("2024-02-29", "classic", 0),
            Err(DailySeedError::InvalidGeneratorVersion)
        );
        assert_eq!(
            validate_daily_date("2026-11-30", "2026-12-03"),
            Err(DailySeedError::DateBeforeRelease)
        );
        assert_eq!(
            validate_daily_date("2026-12-04", "2026-12-03"),
            Err(DailySeedError::FutureDate)
        );
        assert_eq!(validate_daily_date("2026-12-01", "2026-12-03"), Ok(()));
    }

    #[test]
    fn daily_seeds_reproduce_mode_specific_puzzle_fingerprints() {
        let classic_seed = derive_daily_seed("2024-02-29", "classic", 1)
            .expect("daily Classic seed should be valid");
        let classic_first = generate_unique(classic_seed, 81)
            .expect("a full seeded Classic grid should be generated");
        let classic_second = generate_unique(classic_seed, 81)
            .expect("the same daily Classic seed should reproduce");
        assert_eq!(classic_first.fingerprint, classic_second.fingerprint);

        let killer_seed = derive_daily_seed("2024-02-29", "killer", KILLER_GENERATOR_VERSION)
            .expect("daily Killer seed should be valid");
        let killer_first = generate_unique_killer(killer_seed)
            .expect("a seeded daily Killer puzzle should be generated");
        let killer_second = generate_unique_killer(killer_seed)
            .expect("the same daily Killer seed should reproduce");
        assert_eq!(killer_first.fingerprint, killer_second.fingerprint);
    }

    #[test]
    fn generates_identical_rated_daily_classic_for_same_date_and_version() {
        let token = CancellationToken::default();
        let first = generate_daily_classic_for_version(
            "2026-12-03",
            RATED_CLASSIC_GENERATOR_VERSION,
            &token,
        )
        .expect("daily puzzle should generate");
        let second = generate_daily_classic_for_version(
            "2026-12-03",
            RATED_CLASSIC_GENERATOR_VERSION,
            &token,
        )
        .expect("same date and version should reproduce");
        assert_eq!(first.puzzle.fingerprint, second.puzzle.fingerprint);
        assert_eq!(first.rating.difficulty, second.rating.difficulty);
    }

    #[test]
    fn computes_daily_streaks_and_calendar_rollovers_accurately() {
        assert_eq!(prev_iso_date("2024-03-01").as_deref(), Some("2024-02-29"));
        assert_eq!(prev_iso_date("2025-01-01").as_deref(), Some("2024-12-31"));

        let completed = HashSet::from([
            "2026-11-28".to_owned(),
            "2026-11-29".to_owned(),
            "2026-11-30".to_owned(),
            "2026-12-02".to_owned(),
            "2026-12-03".to_owned(),
            "2026-12-09".to_owned(), // future date ignored
        ]);
        let summary = calculate_daily_streak(&completed, "2026-12-03");
        assert_eq!(summary.current_streak, 2);
        assert_eq!(summary.best_streak, 3);
        assert_eq!(summary.total_completed, 5);
    }
}
