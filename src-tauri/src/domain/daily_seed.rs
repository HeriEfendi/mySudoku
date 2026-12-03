#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DailySeedError {
    InvalidDate,
    InvalidMode,
    InvalidGeneratorVersion,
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

fn is_valid_iso_date(date: &str) -> bool {
    let bytes = date.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes
            .iter()
            .enumerate()
            .any(|(index, byte)| !matches!(index, 4 | 7) && !byte.is_ascii_digit())
    {
        return false;
    }

    let Ok(year) = date[0..4].parse::<u16>() else {
        return false;
    };
    let Ok(month) = date[5..7].parse::<u8>() else {
        return false;
    };
    let Ok(day) = date[8..10].parse::<u8>() else {
        return false;
    };
    let month_days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100)) => {
            29
        }
        2 => 28,
        _ => return false,
    };
    (1..=month_days).contains(&day)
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
}
