use serde::Serialize;

use crate::domain::killer::generate_unique_killer;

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
}

#[tauri::command]
pub fn generate_killer_unique_puzzle(seed: String) -> Result<GeneratedKillerPuzzleDto, String> {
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
    })
}

#[cfg(test)]
mod tests {
    use super::{GeneratedKillerPuzzleDto, KillerCageDto, generate_killer_unique_puzzle};
    use ts_rs::TS;

    #[test]
    fn generator_command_returns_a_typed_unique_killer_puzzle() {
        let generated = generate_killer_unique_puzzle("123".to_owned())
            .expect("command should generate a Killer puzzle");

        assert_eq!(generated.seed, "123");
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
        assert!(generate_killer_unique_puzzle("not-a-seed".to_owned()).is_err());
    }

    #[test]
    fn export_typescript_dtos() {
        GeneratedKillerPuzzleDto::export(&ts_rs::Config::default())
            .expect("Killer puzzle DTO export should succeed");
        KillerCageDto::export(&ts_rs::Config::default())
            .expect("Killer cage DTO export should succeed");
    }
}
