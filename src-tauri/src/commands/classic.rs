use serde::Serialize;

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

#[tauri::command]
pub fn generate_classic_unique_puzzle(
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
    })?;

    Ok(GeneratedPuzzleDto {
        puzzle: generated.puzzle.cells().to_vec(),
        solution: generated.solution.cells().to_vec(),
        seed: generated.seed.to_string(),
        generator_version: generated.generator_version,
        fingerprint: generated.fingerprint.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::{GeneratedPuzzleDto, generate_classic_unique_puzzle};
    use ts_rs::TS;

    #[test]
    fn generator_command_returns_a_reproducible_typed_puzzle() {
        let first = generate_classic_unique_puzzle("42".to_owned(), 40)
            .expect("command should generate a puzzle");
        let second = generate_classic_unique_puzzle("42".to_owned(), 40)
            .expect("same seed should reproduce");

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
        assert!(generate_classic_unique_puzzle("not-a-seed".to_owned(), 40).is_err());
        assert!(generate_classic_unique_puzzle("1".to_owned(), 16).is_err());
    }

    #[test]
    fn export_typescript_dto() {
        GeneratedPuzzleDto::export(&ts_rs::Config::default())
            .expect("TypeScript DTO export should succeed");
    }
}
