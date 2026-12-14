use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use crate::commands::GenerationRegistry;
use crate::commands::error::IpcErrorDto;
use crate::commands::warmer::{PuzzleWarmCoordinator, WarmJob, killer_random_cache_key};
use crate::domain::cancellation::CancellationToken;
use crate::domain::killer::{
    KILLER_RATED_GENERATOR_VERSION, KillerDifficulty, generate_killer_at_difficulty_cancellable,
    generate_unique_killer,
};
use crate::storage::{FINGERPRINT_RETENTION_LIMIT, GameStore};

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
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

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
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

impl RatedKillerPuzzleDto {
    pub(crate) fn fingerprint_str(&self) -> &str {
        &self.fingerprint
    }
}

#[tauri::command]
pub async fn generate_killer_unique_puzzle(
    seed: String,
) -> Result<GeneratedKillerPuzzleDto, IpcErrorDto> {
    tauri::async_runtime::spawn_blocking(move || generate_killer_unique_dto(seed))
        .await
        .map_err(|error| IpcErrorDto::internal("generate_killer_unique_puzzle", error))?
}

fn generate_killer_unique_dto(seed: String) -> Result<GeneratedKillerPuzzleDto, IpcErrorDto> {
    let parsed_seed = seed
        .parse::<u64>()
        .map_err(|_| IpcErrorDto::invalid_seed())?;
    let generated = generate_unique_killer(parsed_seed).map_err(IpcErrorDto::from)?;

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
    store: State<'_, GameStore>,
    warmer: State<'_, PuzzleWarmCoordinator>,
) -> Result<RatedKillerPuzzleDto, IpcErrorDto> {
    let _foreground = warmer.begin_foreground();
    let requested_difficulty = difficulty.clone();
    let excluded = store
        .recent_fingerprints("killer", &difficulty, FINGERPRINT_RETENTION_LIMIT)
        .map_err(IpcErrorDto::from)?;
    let cancellation = registry.begin(&request_id).map_err(IpcErrorDto::from)?;
    let result = tauri::async_runtime::spawn_blocking(move || {
        generate_killer_rated_unique_dto(seed, difficulty, max_attempts, &cancellation, &excluded)
    })
    .await;
    registry.finish(&request_id).map_err(IpcErrorDto::from)?;
    let generated =
        result.map_err(|error| IpcErrorDto::internal("generate_killer_rated_puzzle", error))??;
    let fingerprint = generated.fingerprint.parse::<u64>().map_err(|_| {
        IpcErrorDto::internal("generate_killer_rated_puzzle", "invalid fingerprint")
    })?;
    store
        .record_fingerprint(
            "killer",
            &requested_difficulty,
            fingerprint,
            FINGERPRINT_RETENTION_LIMIT,
        )
        .map_err(IpcErrorDto::from)?;
    Ok(generated)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn start_killer_game(
    difficulty: String,
    max_attempts: u16,
    request_id: String,
    seed: Option<String>,
    registry: State<'_, GenerationRegistry>,
    store: State<'_, GameStore>,
    warmer: State<'_, PuzzleWarmCoordinator>,
    app_handle: AppHandle,
) -> Result<RatedKillerPuzzleDto, IpcErrorDto> {
    let _foreground = warmer.begin_foreground();
    let parsed_difficulty = difficulty
        .parse::<KillerDifficulty>()
        .map_err(|()| IpcErrorDto::invalid_difficulty("Killer"))?;
    let has_explicit_seed = seed.is_some();
    let excluded = store
        .recent_fingerprints(
            "killer",
            parsed_difficulty.as_str(),
            FINGERPRINT_RETENTION_LIMIT,
        )
        .map_err(IpcErrorDto::from)?;

    if !has_explicit_seed
        && let Some(payload) = store
            .pop_pregenerated_puzzle(
                &killer_random_cache_key(parsed_difficulty.as_str()),
                KILLER_RATED_GENERATOR_VERSION,
                &excluded,
            )
            .map_err(IpcErrorDto::from)?
        && let Ok(dto) = serde_json::from_str::<RatedKillerPuzzleDto>(&payload)
        && let Ok(fingerprint) = dto.fingerprint.parse::<u64>()
    {
        store
            .record_fingerprint(
                "killer",
                parsed_difficulty.as_str(),
                fingerprint,
                FINGERPRINT_RETENTION_LIMIT,
            )
            .map_err(IpcErrorDto::from)?;
        warmer.enqueue(
            app_handle,
            vec![WarmJob::KillerRandom {
                difficulty: parsed_difficulty,
            }],
        );
        return Ok(dto);
    }

    let resolved_seed = match seed {
        Some(raw) => raw,
        None => {
            use rand::Rng;
            rand::rng().random::<u64>().to_string()
        }
    };
    let difficulty_str = parsed_difficulty.as_str().to_owned();
    let cancellation = registry.begin(&request_id).map_err(IpcErrorDto::from)?;
    let result = tauri::async_runtime::spawn_blocking(move || {
        generate_killer_rated_unique_dto(
            resolved_seed,
            difficulty_str,
            max_attempts,
            &cancellation,
            &excluded,
        )
    })
    .await;
    registry.finish(&request_id).map_err(IpcErrorDto::from)?;

    let generated = result.map_err(|error| IpcErrorDto::internal("start_killer_game", error))??;
    let fingerprint = generated
        .fingerprint
        .parse::<u64>()
        .map_err(|_| IpcErrorDto::internal("start_killer_game", "invalid fingerprint"))?;
    store
        .record_fingerprint(
            "killer",
            parsed_difficulty.as_str(),
            fingerprint,
            FINGERPRINT_RETENTION_LIMIT,
        )
        .map_err(IpcErrorDto::from)?;
    if !has_explicit_seed {
        warmer.enqueue(
            app_handle,
            vec![WarmJob::KillerRandom {
                difficulty: parsed_difficulty,
            }],
        );
    }
    Ok(generated)
}

pub(crate) fn generate_killer_rated_unique_dto(
    seed: String,
    difficulty: String,
    max_attempts: u16,
    cancellation: &CancellationToken,
    excluded: &HashSet<u64>,
) -> Result<RatedKillerPuzzleDto, IpcErrorDto> {
    let parsed_seed = seed
        .parse::<u64>()
        .map_err(|_| IpcErrorDto::invalid_seed())?;
    for offset in 0..10_u64 {
        if cancellation.is_cancelled() {
            return Err(IpcErrorDto::from(
                crate::domain::killer::KillerGenerationError::Cancelled,
            ));
        }
        let candidate_seed = parsed_seed.wrapping_add(offset.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let generated = generate_killer_rated_dto(
            candidate_seed.to_string(),
            difficulty.clone(),
            max_attempts,
            cancellation,
        )?;
        if !excluded.contains(&generated.fingerprint.parse::<u64>().map_err(|_| {
            IpcErrorDto::internal("generate_killer_rated_puzzle", "invalid fingerprint")
        })?) {
            return Ok(generated);
        }
    }
    Err(IpcErrorDto::internal(
        "generate_killer_rated_puzzle",
        "Batas percobaan deduplikasi Killer tercapai. Silakan coba lagi.",
    ))
}

fn generate_killer_rated_dto(
    seed: String,
    difficulty: String,
    max_attempts: u16,
    cancellation: &CancellationToken,
) -> Result<RatedKillerPuzzleDto, IpcErrorDto> {
    let parsed_seed = seed
        .parse::<u64>()
        .map_err(|_| IpcErrorDto::invalid_seed())?;
    let difficulty = difficulty
        .parse::<KillerDifficulty>()
        .map_err(|()| IpcErrorDto::invalid_difficulty("Killer"))?;
    let generated = generate_killer_at_difficulty_cancellable(
        parsed_seed,
        difficulty,
        max_attempts,
        cancellation,
    )
    .map_err(IpcErrorDto::from)?;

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
        GeneratedKillerPuzzleDto, KillerCageDto, RatedKillerPuzzleDto, generate_killer_rated_dto,
        generate_killer_rated_unique_dto, generate_killer_unique_dto,
    };
    use crate::domain::cancellation::CancellationToken;
    use std::collections::HashSet;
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
        assert!(generated.fingerprint.parse::<u64>().is_ok());
    }

    #[test]
    fn rated_generator_retries_fingerprints_excluded_for_killer_history() {
        let cancellation = CancellationToken::default();
        let first =
            generate_killer_rated_dto("781".to_owned(), "easy".to_owned(), 200, &cancellation)
                .expect("baseline Killer should generate");
        let excluded = HashSet::from([first.fingerprint.parse().expect("fingerprint is numeric")]);
        let retry = generate_killer_rated_unique_dto(
            "781".to_owned(),
            "easy".to_owned(),
            200,
            &cancellation,
            &excluded,
        )
        .expect("deduplication should move to a different deterministic candidate");
        assert!(!excluded.contains(&retry.fingerprint.parse().expect("fingerprint is numeric")));
        assert_ne!(retry.seed, first.seed);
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
