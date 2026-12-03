use serde::Serialize;
use tauri::State;

use crate::commands::GenerationRegistry;
use crate::domain::cancellation::CancellationToken;
use crate::domain::classic_rating::{
    ClassicDifficulty, RatedGenerationError, generate_classic_at_difficulty_cancellable,
};
use crate::domain::sudoku::{GenerationError, generate_unique};

#[derive(Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    test,
    ts(
        export,
        rename_all = "camelCase",
        export_to = "../../src/features/classic/api/"
    )
)]
pub struct GeneratedPuzzleDto {
    puzzle: Vec<u8>,
    solution: Vec<u8>,
    seed: String,
    generator_version: u16,
    fingerprint: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    test,
    ts(
        export,
        rename_all = "camelCase",
        export_to = "../../src/features/classic/api/"
    )
)]
pub struct RatedClassicPuzzleDto {
    puzzle: Vec<u8>,
    solution: Vec<u8>,
    seed: String,
    generator_version: u16,
    fingerprint: String,
    difficulty: String,
    difficulty_rating: u32,
    highest_technique: String,
    rating_steps: u16,
    attempts: u16,
}

#[tauri::command]
pub async fn generate_classic_unique_puzzle(
    seed: String,
    target_clues: usize,
) -> Result<GeneratedPuzzleDto, String> {
    tauri::async_runtime::spawn_blocking(move || generate_classic_unique_dto(seed, target_clues))
        .await
        .map_err(|error| format!("Task generasi Classic gagal: {error}"))?
}

fn generate_classic_unique_dto(
    seed: String,
    target_clues: usize,
) -> Result<GeneratedPuzzleDto, String> {
    let parsed_seed = seed
        .parse::<u64>()
        .map_err(|_| "Seed harus berupa bilangan bulat 64-bit non-negatif.".to_owned())?;
    let generated = generate_unique(parsed_seed, target_clues).map_err(|error| match error {
        GenerationError::InvalidClueTarget { target } => {
            format!("Jumlah petunjuk {target} berada di luar rentang 17–81.")
        }
        GenerationError::TargetNotReached { target, actual } => {
            format!("Target {target} petunjuk tidak tercapai; hasil memiliki {actual}.")
        }
        GenerationError::NoSolutionFound => "Generator tidak menemukan solusi valid.".to_owned(),
        GenerationError::Cancelled => "Generasi puzzle dibatalkan.".to_owned(),
    })?;

    Ok(GeneratedPuzzleDto {
        puzzle: generated.puzzle.cells().to_vec(),
        solution: generated.solution.cells().to_vec(),
        seed: generated.seed.to_string(),
        generator_version: generated.generator_version,
        fingerprint: generated.fingerprint.to_string(),
    })
}

#[tauri::command]
pub async fn generate_classic_rated_puzzle(
    seed: String,
    difficulty: String,
    max_attempts: u16,
    request_id: String,
    registry: State<'_, GenerationRegistry>,
) -> Result<RatedClassicPuzzleDto, String> {
    let cancellation = registry.begin(&request_id)?;
    let result = tauri::async_runtime::spawn_blocking(move || {
        generate_rated_classic_dto(seed, difficulty, max_attempts, &cancellation)
    })
    .await;
    registry.finish(&request_id)?;
    result.map_err(|error| format!("Task generasi Classic gagal: {error}"))?
}

#[tauri::command]
pub fn create_random_seed() -> String {
    use rand::Rng;

    rand::rng().random::<u64>().to_string()
}

fn generate_rated_classic_dto(
    seed: String,
    difficulty: String,
    max_attempts: u16,
    cancellation: &CancellationToken,
) -> Result<RatedClassicPuzzleDto, String> {
    let parsed_seed = seed
        .parse::<u64>()
        .map_err(|_| "Seed harus berupa bilangan bulat 64-bit non-negatif.".to_owned())?;
    let difficulty = ClassicDifficulty::from_str(&difficulty)
        .ok_or_else(|| "Tingkat Classic tidak dikenal.".to_owned())?;
    let generated = generate_classic_at_difficulty_cancellable(
        parsed_seed,
        difficulty,
        max_attempts,
        cancellation,
    )
    .map_err(|error| match error {
        RatedGenerationError::InvalidAttemptLimit => {
            "Batas percobaan harus lebih besar dari nol.".to_owned()
        }
        RatedGenerationError::Generation(GenerationError::Cancelled)
        | RatedGenerationError::Rating(crate::domain::classic_rating::RatingError::Cancelled) => {
            "Generasi puzzle dibatalkan.".to_owned()
        }
        RatedGenerationError::Generation(error) => {
            format!("Pembuatan kandidat Classic gagal: {error:?}.")
        }
        RatedGenerationError::AttemptsExhausted {
            difficulty,
            attempts,
        } => format!(
            "Tingkat {} belum tercapai setelah {attempts} percobaan. Coba lagi dengan seed atau batas percobaan berbeda.",
            difficulty.as_str()
        ),
        RatedGenerationError::Rating(error) => {
            format!("Puzzle tidak dapat dinilai dengan aman: {error:?}.")
        }
    })?;

    Ok(RatedClassicPuzzleDto {
        puzzle: generated.puzzle.puzzle.cells().to_vec(),
        solution: generated.puzzle.solution.cells().to_vec(),
        seed: generated.puzzle.seed.to_string(),
        generator_version: generated.puzzle.generator_version,
        fingerprint: generated.puzzle.fingerprint.to_string(),
        difficulty: generated.rating.difficulty.as_str().to_owned(),
        difficulty_rating: generated.rating.score,
        highest_technique: generated.rating.highest_technique.as_str().to_owned(),
        rating_steps: generated.rating.steps,
        attempts: generated.attempts,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        GeneratedPuzzleDto, RatedClassicPuzzleDto, create_random_seed, generate_classic_unique_dto,
        generate_rated_classic_dto,
    };
    use crate::domain::cancellation::CancellationToken;
    use ts_rs::TS;

    #[test]
    fn generator_command_returns_a_reproducible_typed_puzzle() {
        let first = generate_classic_unique_dto("42".to_owned(), 40)
            .expect("command should generate a puzzle");
        let second =
            generate_classic_unique_dto("42".to_owned(), 40).expect("same seed should reproduce");

        assert_eq!(first.seed, "42");
        assert_eq!(first.puzzle.len(), 81);
        assert_eq!(first.solution.len(), 81);
        assert_eq!(first, second);

        let serialized = serde_json::to_value(first).expect("DTO should serialize");
        assert_eq!(serialized["generatorVersion"], 1);
        assert!(serialized["fingerprint"].is_string());
    }

    #[test]
    fn generator_command_reports_invalid_seed_and_target() {
        assert!(generate_classic_unique_dto("not-a-seed".to_owned(), 40).is_err());
        assert!(generate_classic_unique_dto("1".to_owned(), 16).is_err());
    }

    #[test]
    fn rated_generator_returns_requested_difficulty_and_reproducible_metadata() {
        let first = generate_rated_classic_dto(
            "1".to_owned(),
            "hard".to_owned(),
            100,
            &CancellationToken::default(),
        )
        .expect("seeded search should find the tested Hard sample");
        let second = generate_rated_classic_dto(
            "1".to_owned(),
            "hard".to_owned(),
            100,
            &CancellationToken::default(),
        )
        .expect("the same seed and generator version should reproduce");

        assert_eq!(first, second);
        assert_eq!(first.difficulty, "hard");
        assert_eq!(first.highest_technique, "x_wing");
        assert_eq!(first.puzzle.len(), 81);
        assert!(first.attempts <= 100);
    }

    #[test]
    fn rated_generator_reports_unknown_difficulty_and_exhaustion() {
        assert!(
            generate_rated_classic_dto(
                "1".to_owned(),
                "impossible".to_owned(),
                1,
                &CancellationToken::default()
            )
            .is_err()
        );
        assert!(
            generate_rated_classic_dto(
                "1".to_owned(),
                "master".to_owned(),
                1,
                &CancellationToken::default()
            )
            .is_err()
        );
    }

    #[test]
    fn random_seed_is_a_recoverable_unsigned_64_bit_value() {
        let seed = create_random_seed();
        assert!(seed.parse::<u64>().is_ok());
    }

    #[test]
    fn export_typescript_dto() {
        GeneratedPuzzleDto::export(&ts_rs::Config::default())
            .expect("TypeScript DTO export should succeed");
        RatedClassicPuzzleDto::export(&ts_rs::Config::default())
            .expect("rated puzzle DTO export should succeed");
    }
}
