use rand::{Rng, SeedableRng, seq::SliceRandom};
use rand_chacha::ChaCha8Rng;

use super::sudoku::{CELL_COUNT, GenerationError, Grid, GridError, generate_unique, used_digits};

const ALL_DIGITS: u16 = 0b11_1111_1110;
pub const KILLER_GENERATOR_VERSION: u16 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cage {
    pub target_sum: u16,
    pub cells: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillerPuzzle {
    pub puzzle: Grid,
    pub solution: Grid,
    pub cages: Vec<Cage>,
    pub seed: u64,
    pub generator_version: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KillerGenerationError {
    ClassicGeneration(GenerationError),
    InvalidCageLayout(KillerLayoutError),
    Solver(KillerSolveError),
    NoSolutionFound,
    CouldNotProduceUniquePuzzle,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KillerLayoutError {
    InvalidSolution,
    EmptyCage {
        cage_index: usize,
    },
    CellOutOfBounds {
        cage_index: usize,
        cell: u8,
    },
    DuplicateCoverage {
        cell: u8,
    },
    MissingCoverage {
        cell: u8,
    },
    RepeatedDigit {
        cage_index: usize,
        digit: u8,
    },
    WrongTarget {
        cage_index: usize,
        target: u16,
        actual: u16,
    },
    DisconnectedCage {
        cage_index: usize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KillerSolveError {
    InvalidGrid(GridError),
    InvalidLayout(KillerLayoutError),
    ImpossibleCageTarget {
        cage_index: usize,
        target: u16,
        cell_count: usize,
    },
    InvalidCageGivens {
        cage_index: usize,
    },
}

pub fn generate_unique_killer(seed: u64) -> Result<KillerPuzzle, KillerGenerationError> {
    let classic =
        generate_unique(seed, CELL_COUNT).map_err(KillerGenerationError::ClassicGeneration)?;
    let cages = generate_cages(&classic.solution, seed ^ 0x4b49_4c4c_4552)
        .map_err(KillerGenerationError::InvalidCageLayout)?;
    let mut puzzle = Grid::empty();
    let mut positions: Vec<usize> = (0..CELL_COUNT).collect();
    positions.shuffle(&mut ChaCha8Rng::seed_from_u64(seed.rotate_left(23)));

    for index in positions {
        let solutions =
            count_killer_solutions(&puzzle, &cages, 2).map_err(KillerGenerationError::Solver)?;
        match solutions {
            0 => return Err(KillerGenerationError::NoSolutionFound),
            1 => {
                return Ok(KillerPuzzle {
                    puzzle,
                    solution: classic.solution,
                    cages,
                    seed,
                    generator_version: KILLER_GENERATOR_VERSION,
                });
            }
            _ => puzzle.cells_mut()[index] = classic.solution.cells()[index],
        }
    }

    if count_killer_solutions(&puzzle, &cages, 2).map_err(KillerGenerationError::Solver)? == 1 {
        return Ok(KillerPuzzle {
            puzzle,
            solution: classic.solution,
            cages,
            seed,
            generator_version: KILLER_GENERATOR_VERSION,
        });
    }

    Err(KillerGenerationError::CouldNotProduceUniquePuzzle)
}

pub fn generate_cages(solution: &Grid, seed: u64) -> Result<Vec<Cage>, KillerLayoutError> {
    if !solution.is_complete_solution() {
        return Err(KillerLayoutError::InvalidSolution);
    }

    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut unassigned = [true; CELL_COUNT];
    let mut cages = Vec::new();

    while let Some(start) = choose_unassigned(&unassigned, &mut rng) {
        unassigned[start] = false;
        let target_size = rng.random_range(1..=4);
        let mut cells = vec![start as u8];

        while cells.len() < target_size {
            let candidates = adjacent_unassigned(&cells, &unassigned, solution);
            if candidates.is_empty() {
                break;
            }

            let next = candidates[rng.random_range(0..candidates.len())];
            unassigned[next] = false;
            cells.push(next as u8);
        }

        let target_sum = cells
            .iter()
            .map(|&index| u16::from(solution.cells()[usize::from(index)]))
            .sum();
        cages.push(Cage { target_sum, cells });
    }

    validate_cages(solution, &cages)?;
    Ok(cages)
}

pub fn validate_cages(solution: &Grid, cages: &[Cage]) -> Result<(), KillerLayoutError> {
    if !solution.is_complete_solution() {
        return Err(KillerLayoutError::InvalidSolution);
    }

    validate_cage_structure(cages)?;

    for (cage_index, cage) in cages.iter().enumerate() {
        let mut digits = [false; 10];
        let mut actual_sum = 0;
        for &cell in &cage.cells {
            let index = usize::from(cell);
            let digit = solution.cells()[index];
            if digits[usize::from(digit)] {
                return Err(KillerLayoutError::RepeatedDigit { cage_index, digit });
            }
            digits[usize::from(digit)] = true;
            actual_sum += u16::from(digit);
        }

        if actual_sum != cage.target_sum {
            return Err(KillerLayoutError::WrongTarget {
                cage_index,
                target: cage.target_sum,
                actual: actual_sum,
            });
        }
    }

    Ok(())
}

pub fn count_killer_solutions(
    grid: &Grid,
    cages: &[Cage],
    limit: usize,
) -> Result<usize, KillerSolveError> {
    grid.validate().map_err(KillerSolveError::InvalidGrid)?;
    validate_cage_structure(cages).map_err(KillerSolveError::InvalidLayout)?;

    for (cage_index, cage) in cages.iter().enumerate() {
        let cell_count = cage.cells.len();
        if cell_count > 9 {
            return Err(KillerSolveError::ImpossibleCageTarget {
                cage_index,
                target: cage.target_sum,
                cell_count,
            });
        }
        let min_target = (cell_count * (cell_count + 1) / 2) as u16;
        let max_target = (cell_count * (19 - cell_count) / 2) as u16;
        if cage.target_sum < min_target || cage.target_sum > max_target {
            return Err(KillerSolveError::ImpossibleCageTarget {
                cage_index,
                target: cage.target_sum,
                cell_count,
            });
        }

        let mut used = 0;
        let mut sum = 0;
        let mut empty_count = 0;
        for &cell in &cage.cells {
            let digit = grid.cells()[usize::from(cell)];
            if digit == 0 {
                empty_count += 1;
                continue;
            }

            let bit = 1 << digit;
            if used & bit != 0 {
                return Err(KillerSolveError::InvalidCageGivens { cage_index });
            }
            used |= bit;
            sum += u16::from(digit);
        }

        let Some(remaining_sum) = cage.target_sum.checked_sub(sum) else {
            return Err(KillerSolveError::InvalidCageGivens { cage_index });
        };
        if !remaining_sum_is_possible(remaining_sum, used, empty_count) {
            return Err(KillerSolveError::InvalidCageGivens { cage_index });
        }
    }

    if limit == 0 {
        return Ok(0);
    }

    let mut cell_cages = [0; CELL_COUNT];
    for (cage_index, cage) in cages.iter().enumerate() {
        for &cell in &cage.cells {
            cell_cages[usize::from(cell)] = cage_index;
        }
    }

    let mut working = *grid;
    let mut count = 0;
    count_killer_solutions_recursive(&mut working, cages, &cell_cages, limit, &mut count);
    Ok(count)
}

fn validate_cage_structure(cages: &[Cage]) -> Result<(), KillerLayoutError> {
    let mut covered = [false; CELL_COUNT];

    for (cage_index, cage) in cages.iter().enumerate() {
        if cage.cells.is_empty() {
            return Err(KillerLayoutError::EmptyCage { cage_index });
        }

        for &cell in &cage.cells {
            let index = usize::from(cell);
            if index >= CELL_COUNT {
                return Err(KillerLayoutError::CellOutOfBounds { cage_index, cell });
            }
            if covered[index] {
                return Err(KillerLayoutError::DuplicateCoverage { cell });
            }
            covered[index] = true;
        }

        if !is_connected(&cage.cells) {
            return Err(KillerLayoutError::DisconnectedCage { cage_index });
        }
    }

    for (index, is_covered) in covered.iter().enumerate() {
        if !is_covered {
            return Err(KillerLayoutError::MissingCoverage { cell: index as u8 });
        }
    }

    Ok(())
}

fn count_killer_solutions_recursive(
    grid: &mut Grid,
    cages: &[Cage],
    cell_cages: &[usize; CELL_COUNT],
    limit: usize,
    count: &mut usize,
) {
    if *count >= limit {
        return;
    }

    let Some((index, candidates)) = best_killer_cell(grid, cages, cell_cages) else {
        *count += 1;
        return;
    };

    for digit in 1u8..=9 {
        let bit = 1 << digit;
        if candidates & bit == 0 {
            continue;
        }

        grid.cells_mut()[index] = digit;
        count_killer_solutions_recursive(grid, cages, cell_cages, limit, count);
        grid.cells_mut()[index] = 0;

        if *count >= limit {
            return;
        }
    }
}

fn best_killer_cell(
    grid: &Grid,
    cages: &[Cage],
    cell_cages: &[usize; CELL_COUNT],
) -> Option<(usize, u16)> {
    let mut best: Option<(usize, u16, u32)> = None;

    for index in 0..CELL_COUNT {
        if grid.cells()[index] != 0 {
            continue;
        }

        let candidates = killer_candidates(grid, &cages[cell_cages[index]], index);
        let count = candidates.count_ones();
        if best.is_none_or(|(_, _, best_count)| count < best_count) {
            best = Some((index, candidates, count));
            if count <= 1 {
                break;
            }
        }
    }

    best.map(|(index, candidates, _)| (index, candidates))
}

fn killer_candidates(grid: &Grid, cage: &Cage, index: usize) -> u16 {
    let mut candidates = ALL_DIGITS & !used_digits(grid, index);
    let mut used = 0;
    let mut sum = 0;
    let mut empty_count = 0;

    for &cell in &cage.cells {
        let digit = grid.cells()[usize::from(cell)];
        if digit == 0 {
            empty_count += 1;
        } else {
            used |= 1 << digit;
            sum += u16::from(digit);
        }
    }
    candidates &= !used;

    for digit in 1u8..=9 {
        let bit = 1 << digit;
        if candidates & bit == 0 {
            continue;
        }

        let Some(remaining_sum) = cage.target_sum.checked_sub(sum + u16::from(digit)) else {
            candidates &= !bit;
            continue;
        };
        if !remaining_sum_is_possible(remaining_sum, used | bit, empty_count - 1) {
            candidates &= !bit;
        }
    }

    candidates
}

fn remaining_sum_is_possible(target: u16, used: u16, empty_count: usize) -> bool {
    if empty_count == 0 {
        return target == 0;
    }

    let available: Vec<u16> = (1u16..=9)
        .filter(|digit| used & (1 << digit) == 0)
        .map(u16::from)
        .collect();
    if available.len() < empty_count {
        return false;
    }

    let min_sum: u16 = available.iter().take(empty_count).sum();
    let max_sum: u16 = available.iter().rev().take(empty_count).sum();
    (min_sum..=max_sum).contains(&target)
}

fn choose_unassigned(unassigned: &[bool; CELL_COUNT], rng: &mut ChaCha8Rng) -> Option<usize> {
    let cells: Vec<usize> = unassigned
        .iter()
        .enumerate()
        .filter_map(|(index, is_unassigned)| is_unassigned.then_some(index))
        .collect();
    (!cells.is_empty()).then(|| cells[rng.random_range(0..cells.len())])
}

fn adjacent_unassigned(
    cells: &[u8],
    unassigned: &[bool; CELL_COUNT],
    solution: &Grid,
) -> Vec<usize> {
    let mut candidates = Vec::new();
    let mut seen = [false; CELL_COUNT];
    let mut digits = [false; 10];

    for &cell in cells {
        digits[usize::from(solution.cells()[usize::from(cell)])] = true;
    }

    for &cell in cells {
        for neighbor in orthogonal_neighbors(usize::from(cell)) {
            let digit = solution.cells()[neighbor];
            if unassigned[neighbor] && !seen[neighbor] && !digits[usize::from(digit)] {
                seen[neighbor] = true;
                candidates.push(neighbor);
            }
        }
    }

    candidates
}

fn is_connected(cells: &[u8]) -> bool {
    let Some(&first) = cells.first() else {
        return false;
    };

    let mut visited = [false; CELL_COUNT];
    let mut pending = vec![usize::from(first)];
    visited[usize::from(first)] = true;

    while let Some(current) = pending.pop() {
        for neighbor in orthogonal_neighbors(current) {
            if cells.contains(&(neighbor as u8)) && !visited[neighbor] {
                visited[neighbor] = true;
                pending.push(neighbor);
            }
        }
    }

    cells.iter().all(|&cell| visited[usize::from(cell)])
}

fn orthogonal_neighbors(index: usize) -> impl Iterator<Item = usize> {
    let row = index / 9;
    let column = index % 9;

    [
        (row > 0).then_some(index.checked_sub(9)).flatten(),
        (row < 8).then_some(index + 9),
        (column > 0).then_some(index.checked_sub(1)).flatten(),
        (column < 8).then_some(index + 1),
    ]
    .into_iter()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::sudoku::{Grid, generate_unique};

    #[test]
    fn generated_cages_are_reproducible_and_cover_the_solution() {
        let solution = generate_unique(7, 81).expect("a full grid is a valid puzzle");
        let first = generate_cages(&solution.solution, 99).expect("cages should be valid");
        let second = generate_cages(&solution.solution, 99).expect("same seed should reproduce");

        assert_eq!(first, second);
        assert_eq!(
            first.iter().map(|cage| cage.cells.len()).sum::<usize>(),
            CELL_COUNT
        );
        assert!(validate_cages(&solution.solution, &first).is_ok());
    }

    #[test]
    fn rejects_a_cage_layout_with_an_incorrect_target() {
        let solution = generate_unique(11, 81).expect("a full grid is a valid puzzle");
        let cages: Vec<Cage> = (0..81)
            .map(|cell| Cage {
                target_sum: if cell == 0 {
                    99
                } else {
                    u16::from(solution.solution.cells()[cell])
                },
                cells: vec![cell as u8],
            })
            .collect();

        assert!(matches!(
            validate_cages(&solution.solution, &cages),
            Err(KillerLayoutError::WrongTarget { cage_index: 0, .. })
        ));
    }

    #[test]
    fn killer_solver_counts_solutions_with_cage_constraints() {
        let row_cages: Vec<Cage> = (0..9)
            .map(|row| Cage {
                target_sum: 45,
                cells: (0..9).map(|column| (row * 9 + column) as u8).collect(),
            })
            .collect();
        assert_eq!(count_killer_solutions(&Grid::empty(), &row_cages, 2), Ok(2));

        let solution = generate_unique(7, 81).expect("a full grid is a valid puzzle");
        let single_cell_cages: Vec<Cage> = solution
            .solution
            .cells()
            .iter()
            .enumerate()
            .map(|(index, &digit)| Cage {
                target_sum: u16::from(digit),
                cells: vec![index as u8],
            })
            .collect();
        assert_eq!(
            count_killer_solutions(&Grid::empty(), &single_cell_cages, 2),
            Ok(1)
        );
    }

    #[test]
    fn killer_solver_rejects_repeated_given_digits_in_a_cage() {
        let mut cells = [0; CELL_COUNT];
        cells[0] = 1;
        cells[21] = 1;
        let grid = Grid::from_cells(cells).expect("givens do not conflict in Sudoku units");
        let repeated_digit_cage = vec![0, 1, 2, 3, 12, 21];
        let mut full_cages = vec![Cage {
            target_sum: 21,
            cells: repeated_digit_cage.clone(),
        }];
        full_cages.extend((0..CELL_COUNT).filter_map(|index| {
            (!repeated_digit_cage.contains(&(index as u8))).then_some(Cage {
                target_sum: 1,
                cells: vec![index as u8],
            })
        }));

        assert_eq!(
            count_killer_solutions(&grid, &full_cages, 2),
            Err(KillerSolveError::InvalidCageGivens { cage_index: 0 })
        );
    }

    #[test]
    fn killer_generation_is_seeded_and_has_one_solution() {
        let first = generate_unique_killer(123).expect("generator should reach a unique puzzle");
        let second = generate_unique_killer(123).expect("same seed should reproduce");

        assert_eq!(first, second);
        assert!(first.solution.is_complete_solution());
        assert!(validate_cages(&first.solution, &first.cages).is_ok());
        assert_eq!(
            count_killer_solutions(&first.puzzle, &first.cages, 2),
            Ok(1)
        );
        assert!(
            first
                .puzzle
                .cells()
                .iter()
                .zip(first.solution.cells())
                .all(|(&given, &answer)| given == 0 || given == answer)
        );
    }
}
