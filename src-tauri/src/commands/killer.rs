use serde::Serialize;
use tauri::State;

use crate::commands::GenerationRegistry;
use crate::domain::cancellation::CancellationToken;
use crate::domain::killer::{
    KillerDifficulty, KillerRatingError, generate_killer_at_difficulty_cancellable,
    generate_unique_killer,
};

#[derive(Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    test,
    ts(
        export,
        rename_all = "camelCase",
        export_to = "../../src/features/killer/api/"
    )
)]
pub struct KillerCageDto {
    target_sum: u16,
    cells: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    test,
    ts(
        export,
        rename_all = "camelCase",
        export_to = "../../src/features/killer/api/"
    )
)]
pub struct GeneratedKillerPuzzleDto {
    puzzle: Vec<u8>,
    solution: Vec<u8>,
    cages: Vec<KillerCageDto>,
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
        export_to = "../../src/features/killer/api/"
    )
)]
pub struct RatedKillerPuzzleDto {
    puzzle: Vec<u8>,
    solution: Vec<u8>,
    cages: Vec<KillerCageDto>,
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
pub async fn generate_killer_unique_puzzle(
    seed: String,
) -> Result<GeneratedKillerPuzzleDto, String> {
    tauri::async_runtime::spawn_blocking(move || generate_killer_unique_dto(seed))
        .await
        .map_err(|error| format!("Task generasi Killer gagal: {error}"))?
}

fn generate_killer_unique_dto(seed: String) -> Result<GeneratedKillerPuzzleDto, String> {
    let parsed_seed = seed
        .parse::<u64>()
        .map_err(|_| "Seed harus berupa bilangan bulat 64-bit non-negatif.".to_owned())?;
    let generated = generate_unique_killer(parsed_seed)
        .map_err(|error| format!("Generator Killer gagal: {error:?}."))?;

    Ok(GeneratedKillerPuzzleDto {
        puzzle: generated.puzzle.cells().to_vec(),
        solution: generated.solution.cells().to_vec(),
        cages: generated
            .cages
            .into_iter()
            .map(|cage| KillerCageDto {
                target_sum: cage.target_sum,
                cells: cage.cells,
            })
            .collect(),
        seed: generated.seed.to_string(),
        generator_version: generated.generator_version,
        fingerprint: generated.fingerprint.to_string(),
    })
}

#[tauri::command]
pub async fn generate_killer_rated_puzzle(
    seed: String,
    difficulty: String,
    max_attempts: u16,
    request_id: String,
    registry: State<'_, GenerationRegistry>,
) -> Result<RatedKillerPuzzleDto, String> {
    let cancellation = registry.begin(&request_id)?;
    let result = tauri::async_runtime::spawn_blocking(move || {
        generate_killer_rated_dto(seed, difficulty, max_attempts, &cancellation)
    })
    .await;
    registry.finish(&request_id)?;
    result.map_err(|error| format!("Task generasi Killer gagal: {error}"))?
}

fn generate_killer_rated_dto(
    seed: String,
    difficulty: String,
    max_attempts: u16,
    cancellation: &CancellationToken,
) -> Result<RatedKillerPuzzleDto, String> {
    let parsed_seed = seed
        .parse::<u64>()
        .map_err(|_| "Seed harus berupa bilangan bulat 64-bit non-negatif.".to_owned())?;
    let difficulty = match difficulty.as_str() {
        "easy" => KillerDifficulty::Easy,
        "medium" => KillerDifficulty::Medium,
        "hard" => KillerDifficulty::Hard,
        "expert" => KillerDifficulty::Expert,
        _ => return Err("Tingkat Killer tidak dikenal.".to_owned()),
    };
    let generated =
        generate_killer_at_difficulty_cancellable(parsed_seed, difficulty, max_attempts, cancellation)
            .map_err(|error| match error {
            KillerRatingError::InvalidAttemptLimit => {
                "Batas percobaan harus lebih besar dari nol.".to_owned()
            }
            KillerRatingError::Cancelled => "Generasi puzzle dibatalkan.".to_owned(),
            KillerRatingError::AttemptsExhausted {
                difficulty,
                attempts,
            } => format!(
                "Tingkat Killer {difficulty:?} belum tercapai setelah {attempts} percobaan. Coba lagi dengan seed atau batas percobaan berbeda."
            ),
            other => format!("Generator Killer gagal: {other:?}."),
        })?;

    Ok(RatedKillerPuzzleDto {
        puzzle: generated.puzzle.puzzle.cells().to_vec(),
        solution: generated.puzzle.solution.cells().to_vec(),
        cages: generated
            .puzzle
            .cages
            .into_iter()
            .map(|cage| KillerCageDto {
                target_sum: cage.target_sum,
                cells: cage.cells,
            })
            .collect(),
        seed: generated.puzzle.seed.to_string(),
        generator_version: generated.puzzle.generator_version,
        fingerprint: generated.puzzle.fingerprint.to_string(),
        difficulty: format!("{:?}", generated.rating.difficulty).to_lowercase(),
        difficulty_rating: generated.rating.score,
        highest_technique: generated.rating.highest_technique.as_str().to_owned(),
        rating_steps: generated.rating.steps,
        attempts: generated.attempts,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        GeneratedKillerPuzzleDto, KillerCageDto, RatedKillerPuzzleDto, generate_killer_rated_dto,
        generate_killer_unique_dto,
    };
    use crate::domain::cancellation::CancellationToken;
    use ts_rs::TS;

    #[test]
    fn generator_command_returns_a_typed_unique_killer_puzzle() {
        let generated = generate_killer_unique_dto("123".to_owned())
            .expect("command should generate a Killer puzzle");

        assert_eq!(generated.seed, "123");
        assert!(generated.fingerprint.parse::<u64>().is_ok());
        assert_eq!(generated.puzzle.len(), 81);
        assert_eq!(generated.solution.len(), 81);
        assert!(!generated.cages.is_empty());
        assert_eq!(
            generated
                .cages
                .iter()
                .map(|cage| cage.cells.len())
                .sum::<usize>(),
            81
        );
        assert!(
            generated
                .puzzle
                .iter()
                .zip(&generated.solution)
                .all(|(&given, &answer)| given == 0 || given == answer)
        );
    }

    #[test]
    fn generator_command_rejects_an_invalid_seed() {
        assert!(generate_killer_unique_dto("not-a-seed".to_owned()).is_err());
    }

    #[test]
    fn rated_generator_returns_requested_killer_difficulty() {
        let generated = generate_killer_rated_dto(
            "27".to_owned(),
            "hard".to_owned(),
            1,
            &CancellationToken::default(),
        )
        .expect("seeded Killer sample should match Hard");

        assert_eq!(generated.difficulty, "hard");
        assert_eq!(generated.highest_technique, "triple");
        assert_eq!(generated.fingerprint.parse::<u64>().is_ok(), true);
    }

    #[test]
    fn export_typescript_dtos() {
        GeneratedKillerPuzzleDto::export(&ts_rs::Config::default())
            .expect("Killer puzzle DTO export should succeed");
        KillerCageDto::export(&ts_rs::Config::default())
            .expect("Killer cage DTO export should succeed");
        RatedKillerPuzzleDto::export(&ts_rs::Config::default())
            .expect("rated Killer puzzle DTO export should succeed");
    }
}
