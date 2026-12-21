use std::collections::HashSet;

use crate::commands::GenerationRegistry;
use crate::commands::error::{IpcErrorCode, IpcErrorDto};
use crate::commands::warmer::{
    PuzzleWarmCoordinator, WarmJob, classic_random_cache_key, classic_seeded_cache_key,
};
use crate::domain::cancellation::CancellationToken;
use crate::domain::classic_game::{
    evaluate_classic_board as eval_board, evaluate_variant_board as eval_variant_board,
    select_classic_hint, select_variant_hint,
};
use crate::domain::classic_rating::{
    ClassicDifficulty, RATED_CLASSIC_GENERATOR_VERSION, generate_classic_at_difficulty_cancellable,
    generate_classic_at_difficulty_with_exclusions, generate_variant_at_difficulty_with_exclusions,
};
use crate::domain::sudoku::{SudokuVariant, generate_unique};
use crate::storage::{FINGERPRINT_RETENTION_LIMIT, GameStore};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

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

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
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

impl RatedClassicPuzzleDto {
    pub(crate) fn fingerprint_str(&self) -> &str {
        &self.fingerprint
    }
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
pub struct BoardEvaluationDto {
    conflicting_cells: Vec<u8>,
    wrong_cells: Vec<u8>,
    is_full: bool,
    is_solved: bool,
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
pub struct HintDto {
    index: u8,
    digit: u8,
}

#[tauri::command]
pub async fn generate_classic_unique_puzzle(
    seed: String,
    target_clues: usize,
) -> Result<GeneratedPuzzleDto, IpcErrorDto> {
    tauri::async_runtime::spawn_blocking(move || generate_classic_unique_dto(seed, target_clues))
        .await
        .map_err(|error| IpcErrorDto::internal("generate_classic_unique_puzzle", error))?
}

fn generate_classic_unique_dto(
    seed: String,
    target_clues: usize,
) -> Result<GeneratedPuzzleDto, IpcErrorDto> {
    let parsed_seed = seed
        .parse::<u64>()
        .map_err(|_| IpcErrorDto::invalid_seed())?;
    let generated = generate_unique(parsed_seed, target_clues).map_err(IpcErrorDto::from)?;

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
    store: State<'_, GameStore>,
    warmer: State<'_, PuzzleWarmCoordinator>,
) -> Result<RatedClassicPuzzleDto, IpcErrorDto> {
    let _foreground = warmer.begin_foreground();
    let parsed_seed = seed
        .parse::<u64>()
        .map_err(|_| IpcErrorDto::invalid_seed())?;
    let parsed_difficulty = difficulty
        .parse::<ClassicDifficulty>()
        .map_err(|()| IpcErrorDto::invalid_difficulty("Classic"))?;
    let cache_key = classic_seeded_cache_key(parsed_difficulty.as_str(), parsed_seed);
    if let Some(payload) = store
        .peek_pregenerated_puzzle(&cache_key, RATED_CLASSIC_GENERATOR_VERSION)
        .map_err(IpcErrorDto::from)?
        && let Ok(dto) = serde_json::from_str::<RatedClassicPuzzleDto>(&payload)
    {
        return Ok(dto);
    }

    let cancellation = registry.begin(&request_id).map_err(IpcErrorDto::from)?;
    let result = tauri::async_runtime::spawn_blocking(move || {
        generate_rated_classic_dto(seed, difficulty, max_attempts, &cancellation)
    })
    .await;
    registry.finish(&request_id).map_err(IpcErrorDto::from)?;
    let dto =
        result.map_err(|error| IpcErrorDto::internal("generate_classic_rated_puzzle", error))??;
    if let Ok(payload) = serde_json::to_string(&dto) {
        let _ = store.push_pregenerated_puzzle(
            &cache_key,
            RATED_CLASSIC_GENERATOR_VERSION,
            &dto.fingerprint,
            &payload,
            1,
        );
        let _ = store.trim_pregenerated_prefix("classic-seeded:", 40);
    }
    Ok(dto)
}

#[tauri::command]
pub fn create_random_seed() -> String {
    use rand::Rng;

    rand::rng().random::<u64>().to_string()
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn start_classic_game(
    difficulty: String,
    max_attempts: u16,
    request_id: String,
    seed: Option<String>,
    registry: State<'_, GenerationRegistry>,
    store: State<'_, GameStore>,
    warmer: State<'_, PuzzleWarmCoordinator>,
    app_handle: AppHandle,
) -> Result<RatedClassicPuzzleDto, IpcErrorDto> {
    let _foreground = warmer.begin_foreground();
    let parsed_difficulty = difficulty
        .parse::<ClassicDifficulty>()
        .map_err(|()| IpcErrorDto::invalid_difficulty("Classic"))?;
    let has_explicit_seed = seed.is_some();
    let excluded = store
        .recent_fingerprints(
            "classic",
            parsed_difficulty.as_str(),
            FINGERPRINT_RETENTION_LIMIT,
        )
        .map_err(IpcErrorDto::from)?;

    if !has_explicit_seed
        && let Some(payload) = store
            .pop_pregenerated_puzzle(
                &classic_random_cache_key(parsed_difficulty.as_str()),
                RATED_CLASSIC_GENERATOR_VERSION,
                &excluded,
            )
            .map_err(IpcErrorDto::from)?
        && let Ok(dto) = serde_json::from_str::<RatedClassicPuzzleDto>(&payload)
        && let Ok(fingerprint) = dto.fingerprint.parse::<u64>()
    {
        store
            .record_fingerprint(
                "classic",
                parsed_difficulty.as_str(),
                fingerprint,
                FINGERPRINT_RETENTION_LIMIT,
            )
            .map_err(IpcErrorDto::from)?;
        warmer.enqueue(
            app_handle,
            vec![WarmJob::ClassicRandom {
                difficulty: parsed_difficulty,
            }],
        );
        return Ok(dto);
    }

    let parsed_seed = match seed {
        Some(raw) => raw
            .parse::<u64>()
            .map_err(|_| IpcErrorDto::invalid_seed())?,
        None => {
            use rand::Rng;
            rand::rng().random::<u64>()
        }
    };

    let cancellation = registry.begin(&request_id).map_err(IpcErrorDto::from)?;
    let result = tauri::async_runtime::spawn_blocking(move || {
        generate_rated_classic_with_exclusions_dto(
            parsed_seed,
            parsed_difficulty,
            max_attempts,
            &cancellation,
            &excluded,
        )
    })
    .await;
    registry.finish(&request_id).map_err(IpcErrorDto::from)?;

    let dto = result.map_err(|error| IpcErrorDto::internal("start_classic_game", error))??;
    let fingerprint = dto
        .fingerprint
        .parse::<u64>()
        .map_err(|error| IpcErrorDto::internal("start_classic_game_fingerprint", error))?;
    store
        .record_fingerprint(
            "classic",
            parsed_difficulty.as_str(),
            fingerprint,
            FINGERPRINT_RETENTION_LIMIT,
        )
        .map_err(IpcErrorDto::from)?;
    if !has_explicit_seed {
        warmer.enqueue(
            app_handle,
            vec![WarmJob::ClassicRandom {
                difficulty: parsed_difficulty,
            }],
        );
    }
    Ok(dto)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn start_variant_game(
    variant: String,
    difficulty: String,
    max_attempts: u16,
    request_id: String,
    seed: Option<String>,
    registry: State<'_, GenerationRegistry>,
    store: State<'_, GameStore>,
    warmer: State<'_, PuzzleWarmCoordinator>,
) -> Result<RatedClassicPuzzleDto, IpcErrorDto> {
    let _foreground = warmer.begin_foreground();
    let variant = parse_variant(&variant)?;
    let mode = variant.as_mode();
    let parsed_difficulty = difficulty
        .parse::<ClassicDifficulty>()
        .map_err(|()| IpcErrorDto::invalid_difficulty(mode))?;
    let has_explicit_seed = seed.is_some();
    let excluded = if has_explicit_seed {
        HashSet::new()
    } else {
        store
            .recent_fingerprints(mode, parsed_difficulty.as_str(), FINGERPRINT_RETENTION_LIMIT)
            .map_err(IpcErrorDto::from)?
    };
    let parsed_seed = match seed {
        Some(seed) => seed.parse::<u64>().map_err(|_| IpcErrorDto::invalid_seed())?,
        None => {
            use rand::Rng;
            rand::rng().random::<u64>()
        }
    };
    let cancellation = registry.begin(&request_id).map_err(IpcErrorDto::from)?;
    let result = tauri::async_runtime::spawn_blocking(move || {
        let generated = if cancellation.is_cancelled() {
            return Err(IpcErrorDto::from(
                crate::domain::sudoku::GenerationError::Cancelled,
            ));
        } else {
            generate_variant_at_difficulty_with_exclusions(
                parsed_seed,
                parsed_difficulty,
                variant,
                max_attempts,
                &cancellation,
                &excluded,
            )
        }
        .map_err(IpcErrorDto::from)?;
        Ok(rated_puzzle_to_dto(generated))
    })
    .await;
    registry.finish(&request_id).map_err(IpcErrorDto::from)?;
    let dto = result.map_err(|error| IpcErrorDto::internal("start_variant_game", error))??;
    let fingerprint = dto
        .fingerprint
        .parse::<u64>()
        .map_err(|error| IpcErrorDto::internal("start_variant_fingerprint", error))?;
    store
        .record_fingerprint(
            mode,
            parsed_difficulty.as_str(),
            fingerprint,
            FINGERPRINT_RETENTION_LIMIT,
        )
        .map_err(IpcErrorDto::from)?;
    Ok(dto)
}

#[tauri::command]
pub fn evaluate_classic_board(
    puzzle: Vec<u8>,
    solution: Vec<u8>,
    entries: Vec<u8>,
) -> Result<BoardEvaluationDto, IpcErrorDto> {
    let evaluation = eval_board(&puzzle, &solution, &entries).map_err(IpcErrorDto::from)?;
    Ok(BoardEvaluationDto {
        conflicting_cells: evaluation.conflicting_cells,
        wrong_cells: evaluation.wrong_cells,
        is_full: evaluation.is_full,
        is_solved: evaluation.is_solved,
    })
}

#[tauri::command]
pub fn evaluate_variant_board(
    variant: String,
    puzzle: Vec<u8>,
    solution: Vec<u8>,
    entries: Vec<u8>,
) -> Result<BoardEvaluationDto, IpcErrorDto> {
    let variant = parse_variant(&variant)?;
    let evaluation = eval_variant_board(&puzzle, &solution, &entries, variant)
        .map_err(IpcErrorDto::from)?;
    Ok(BoardEvaluationDto {
        conflicting_cells: evaluation.conflicting_cells,
        wrong_cells: evaluation.wrong_cells,
        is_full: evaluation.is_full,
        is_solved: evaluation.is_solved,
    })
}

fn parse_variant(value: &str) -> Result<SudokuVariant, IpcErrorDto> {
    match value {
        "sudoku-x" => Ok(SudokuVariant::X),
        "hyper" => Ok(SudokuVariant::Hyper),
        _ => Err(IpcErrorDto::new(
            IpcErrorCode::InvalidInput,
            "Mode variasi Sudoku tidak dikenal.",
            false,
        )),
    }
}

#[tauri::command]
pub fn request_classic_hint(
    puzzle: Vec<u8>,
    solution: Vec<u8>,
    entries: Vec<u8>,
    preferred_index: Option<u8>,
) -> Result<HintDto, IpcErrorDto> {
    let hint = select_classic_hint(&puzzle, &solution, &entries, preferred_index)
        .map_err(IpcErrorDto::from)?;
    Ok(HintDto {
        index: hint.index,
        digit: hint.digit,
    })
}

#[tauri::command]
pub fn request_variant_hint(
    variant: String,
    puzzle: Vec<u8>,
    solution: Vec<u8>,
    entries: Vec<u8>,
    preferred_index: Option<u8>,
) -> Result<HintDto, IpcErrorDto> {
    let variant = parse_variant(&variant)?;
    let hint = select_variant_hint(&puzzle, &solution, &entries, preferred_index, variant)
        .map_err(IpcErrorDto::from)?;
    Ok(HintDto {
        index: hint.index,
        digit: hint.digit,
    })
}

fn rated_puzzle_to_dto(
    generated: crate::domain::classic_rating::RatedPuzzle,
) -> RatedClassicPuzzleDto {
    RatedClassicPuzzleDto {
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
    }
}

pub(crate) fn generate_rated_classic_with_exclusions_dto(
    parsed_seed: u64,
    difficulty: ClassicDifficulty,
    max_attempts: u16,
    cancellation: &CancellationToken,
    excluded_fingerprints: &HashSet<u64>,
) -> Result<RatedClassicPuzzleDto, IpcErrorDto> {
    let generated = generate_classic_at_difficulty_with_exclusions(
        parsed_seed,
        difficulty,
        max_attempts,
        cancellation,
        excluded_fingerprints,
    )
    .map_err(IpcErrorDto::from)?;

    Ok(rated_puzzle_to_dto(generated))
}

pub(crate) fn generate_rated_classic_dto(
    seed: String,
    difficulty: String,
    max_attempts: u16,
    cancellation: &CancellationToken,
) -> Result<RatedClassicPuzzleDto, IpcErrorDto> {
    let parsed_seed = seed
        .parse::<u64>()
        .map_err(|_| IpcErrorDto::invalid_seed())?;
    let difficulty = difficulty
        .parse::<ClassicDifficulty>()
        .map_err(|()| IpcErrorDto::invalid_difficulty("Classic"))?;
    let generated = generate_classic_at_difficulty_cancellable(
        parsed_seed,
        difficulty,
        max_attempts,
        cancellation,
    )
    .map_err(IpcErrorDto::from)?;

    Ok(rated_puzzle_to_dto(generated))
}

#[cfg(test)]
mod tests {
    use super::{
        BoardEvaluationDto, GeneratedPuzzleDto, HintDto, RatedClassicPuzzleDto, create_random_seed,
        evaluate_classic_board, generate_classic_unique_dto, generate_rated_classic_dto,
        generate_rated_classic_with_exclusions_dto, request_classic_hint,
    };
    use crate::domain::cancellation::CancellationToken;
    use crate::domain::classic_rating::ClassicDifficulty;
    use std::collections::HashSet;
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
    fn bundled_card_collection_seed_recipes_generate_their_declared_difficulties() {
        let mut fingerprints = std::collections::HashMap::new();
        let recipes = [
            ("820101", "easy"),
            ("820205", "easy"),
            ("820307", "medium"),
            ("820409", "medium"),
            ("820511", "medium"),
            ("820613", "hard"),
            ("825177", "hard"),
            ("820819", "expert"),
            ("820923", "expert"),
            ("821027", "master"),
        ];
        for (seed, difficulty) in recipes {
            let puzzle = generate_rated_classic_dto(
                seed.to_owned(),
                difficulty.to_owned(),
                1_000,
                &CancellationToken::default(),
            )
            .unwrap_or_else(|error| panic!("bundled recipe {seed}/{difficulty} failed: {error:?}"));
            assert_eq!(puzzle.difficulty, difficulty, "recipe {seed}");
            if let Some(previous_seed) = fingerprints.insert(puzzle.fingerprint.clone(), seed) {
                panic!(
                    "collection recipes {previous_seed} and {seed} produced the same puzzle fingerprint {}",
                    puzzle.fingerprint
                );
            }
        }
        assert_eq!(
            fingerprints.len(),
            recipes.len(),
            "collection recipes must contain distinct puzzles"
        );
    }

    #[test]
    fn random_seed_is_a_recoverable_unsigned_64_bit_value() {
        let seed = create_random_seed();
        assert!(seed.parse::<u64>().is_ok());
    }

    #[test]
    fn deduplication_skips_excluded_fingerprints_and_board_commands_work() {
        let first = generate_rated_classic_with_exclusions_dto(
            1,
            ClassicDifficulty::Easy,
            20,
            &CancellationToken::default(),
            &HashSet::new(),
        )
        .expect("first easy puzzle should succeed");
        let excluded = HashSet::from([first.fingerprint.parse::<u64>().unwrap()]);
        let second = generate_rated_classic_with_exclusions_dto(
            1,
            ClassicDifficulty::Easy,
            20,
            &CancellationToken::default(),
            &excluded,
        )
        .expect("deduplicated easy puzzle should find another candidate");
        assert_ne!(first.fingerprint, second.fingerprint);

        let hint = request_classic_hint(
            first.puzzle.clone(),
            first.solution.clone(),
            first.puzzle.clone(),
            None,
        )
        .expect("hint should pick an empty cell");
        assert_eq!(first.puzzle[usize::from(hint.index)], 0);
        assert_eq!(first.solution[usize::from(hint.index)], hint.digit);

        let eval = evaluate_classic_board(
            first.puzzle.clone(),
            first.solution.clone(),
            first.solution.clone(),
        )
        .expect("solved board should evaluate");
        assert!(eval.is_full);
        assert!(eval.is_solved);
        assert!(eval.wrong_cells.is_empty());
    }

    #[test]
    fn variant_commands_reject_unknown_mode_and_validate_variant_hints() {
        assert!(super::parse_variant("unknown").is_err());
        assert!(super::evaluate_variant_board("unknown".to_owned(), vec![], vec![], vec![]).is_err());
        assert!(
            super::request_variant_hint("unknown".to_owned(), vec![], vec![], vec![], None)
                .is_err()
        );
    }

    #[test]
    fn export_typescript_dto() {
        GeneratedPuzzleDto::export(&ts_rs::Config::default())
            .expect("TypeScript DTO export should succeed");
        RatedClassicPuzzleDto::export(&ts_rs::Config::default())
            .expect("rated puzzle DTO export should succeed");
        BoardEvaluationDto::export(&ts_rs::Config::default())
            .expect("board evaluation DTO export should succeed");
        HintDto::export(&ts_rs::Config::default()).expect("hint DTO export should succeed");
    }
}
