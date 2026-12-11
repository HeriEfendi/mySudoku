use rand::{SeedableRng, seq::SliceRandom};
use rand_chacha::ChaCha8Rng;

use super::cancellation::CancellationToken;

pub const CELL_COUNT: usize = 81;
pub const GENERATOR_VERSION: u16 = 1;
const ALL_DIGITS: u16 = 0b11_1111_1110;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid([u8; CELL_COUNT]);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GridError {
    ValueOutOfRange { index: usize, value: u8 },
    DuplicateValue { index: usize, value: u8 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenerationError {
    InvalidClueTarget { target: usize },
    TargetNotReached { target: usize, actual: usize },
    NoSolutionFound,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Puzzle {
    pub puzzle: Grid,
    pub solution: Grid,
    pub seed: u64,
    pub generator_version: u16,
    pub fingerprint: u64,
}

impl Grid {
    pub fn empty() -> Self {
        Self([0; CELL_COUNT])
    }

    pub fn from_cells(cells: [u8; CELL_COUNT]) -> Result<Self, GridError> {
        let grid = Self(cells);
        grid.validate()?;
        Ok(grid)
    }

    pub fn cells(&self) -> &[u8; CELL_COUNT] {
        &self.0
    }

    pub(super) fn cells_mut(&mut self) -> &mut [u8; CELL_COUNT] {
        &mut self.0
    }

    pub fn clue_count(&self) -> usize {
        self.0.iter().filter(|&&value| value != 0).count()
    }

    pub fn validate(&self) -> Result<(), GridError> {
        for (index, &value) in self.0.iter().enumerate() {
            if value > 9 {
                return Err(GridError::ValueOutOfRange { index, value });
            }
        }

        for index in 0..CELL_COUNT {
            let value = self.0[index];
            if value == 0 {
                continue;
            }
            if peers(index).any(|peer| peer < index && self.0[peer] == value) {
                return Err(GridError::DuplicateValue { index, value });
            }
        }

        Ok(())
    }

    pub fn is_complete_solution(&self) -> bool {
        self.0.iter().all(|&value| (1..=9).contains(&value)) && self.validate().is_ok()
    }
}

impl Puzzle {
    pub fn new(seed: u64, puzzle: Grid, solution: Grid) -> Self {
        Self {
            fingerprint: fingerprint(&puzzle),
            puzzle,
            solution,
            seed,
            generator_version: GENERATOR_VERSION,
        }
    }
}

pub fn count_solutions(grid: &Grid, limit: usize) -> usize {
    if limit == 0 || grid.validate().is_err() {
        return 0;
    }

    let mut working = *grid;
    let mut count = 0;
    count_solutions_recursive(&mut working, limit, &mut count, None);
    count
}

pub fn count_solutions_cancellable(
    grid: &Grid,
    limit: usize,
    cancellation: &CancellationToken,
) -> Result<usize, GenerationError> {
    if cancellation.is_cancelled() {
        return Err(GenerationError::Cancelled);
    }
    if limit == 0 || grid.validate().is_err() {
        return Ok(0);
    }

    let mut working = *grid;
    let mut count = 0;
    if !count_solutions_recursive(&mut working, limit, &mut count, Some(cancellation)) {
        return Err(GenerationError::Cancelled);
    }
    Ok(count)
}

pub fn generate_unique(seed: u64, target_clues: usize) -> Result<Puzzle, GenerationError> {
    generate_unique_inner(seed, target_clues, None)
}

pub fn generate_unique_cancellable(
    seed: u64,
    target_clues: usize,
    cancellation: &CancellationToken,
) -> Result<Puzzle, GenerationError> {
    generate_unique_inner(seed, target_clues, Some(cancellation))
}

fn generate_unique_inner(
    seed: u64,
    target_clues: usize,
    cancellation: Option<&CancellationToken>,
) -> Result<Puzzle, GenerationError> {
    if !(17..=CELL_COUNT).contains(&target_clues) {
        return Err(GenerationError::InvalidClueTarget {
            target: target_clues,
        });
    }
    if cancellation.is_some_and(CancellationToken::is_cancelled) {
        return Err(GenerationError::Cancelled);
    }

    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut solution = Grid::empty();
    if !fill_randomly(&mut solution, &mut rng, cancellation)? {
        return Err(GenerationError::NoSolutionFound);
    }

    let mut puzzle = solution;
    let mut positions: Vec<usize> = (0..CELL_COUNT).collect();
    positions.shuffle(&mut rng);

    for index in positions {
        if cancellation.is_some_and(CancellationToken::is_cancelled) {
            return Err(GenerationError::Cancelled);
        }
        if puzzle.clue_count() <= target_clues {
            break;
        }

        let original = puzzle.0[index];
        puzzle.0[index] = 0;
        let solution_count = match cancellation {
            Some(cancellation) => count_solutions_cancellable(&puzzle, 2, cancellation)?,
            None => count_solutions(&puzzle, 2),
        };
        if solution_count != 1 {
            puzzle.0[index] = original;
        }
    }

    let actual = puzzle.clue_count();
    if actual != target_clues {
        return Err(GenerationError::TargetNotReached {
            target: target_clues,
            actual,
        });
    }

    Ok(Puzzle::new(seed, puzzle, solution))
}

pub fn fingerprint(grid: &Grid) -> u64 {
    grid.0.iter().fold(0xcbf2_9ce4_8422_2325, |hash, value| {
        (hash ^ u64::from(*value)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn count_solutions_recursive(
    grid: &mut Grid,
    limit: usize,
    count: &mut usize,
    cancellation: Option<&CancellationToken>,
) -> bool {
    if cancellation.is_some_and(CancellationToken::is_cancelled) {
        return false;
    }
    if *count >= limit {
        return true;
    }

    let Some((index, candidates)) = best_empty_cell(grid) else {
        *count += 1;
        return true;
    };

    if candidates == 0 {
        return true;
    }

    for digit in 1..=9 {
        let bit = 1 << digit;
        if candidates & bit == 0 {
            continue;
        }

        grid.0[index] = digit;
        let completed = count_solutions_recursive(grid, limit, count, cancellation);
        grid.0[index] = 0;
        if !completed {
            return false;
        }

        if *count >= limit {
            return true;
        }
    }
    true
}

fn fill_randomly(
    grid: &mut Grid,
    rng: &mut ChaCha8Rng,
    cancellation: Option<&CancellationToken>,
) -> Result<bool, GenerationError> {
    if cancellation.is_some_and(CancellationToken::is_cancelled) {
        return Err(GenerationError::Cancelled);
    }
    let Some((index, candidates)) = best_empty_cell(grid) else {
        return Ok(true);
    };
    if candidates == 0 {
        return Ok(false);
    }

    let mut digits: Vec<u8> = (1..=9)
        .filter(|digit| candidates & (1 << digit) != 0)
        .collect();
    digits.shuffle(rng);

    for digit in digits {
        grid.0[index] = digit;
        if fill_randomly(grid, rng, cancellation)? {
            return Ok(true);
        }
        grid.0[index] = 0;
    }

    Ok(false)
}

fn best_empty_cell(grid: &Grid) -> Option<(usize, u16)> {
    // Susun occupancy mask sekali per node pencarian. Menghitung peer iterator
    // untuk setiap sel kosong berulang kali mahal pada solver rekursif.
    let mut row_masks = [0_u16; 9];
    let mut column_masks = [0_u16; 9];
    let mut box_masks = [0_u16; 9];
    for (index, &digit) in grid.0.iter().enumerate() {
        if digit == 0 {
            continue;
        }
        let bit = 1 << digit;
        let row = index / 9;
        let column = index % 9;
        let box_index = (row / 3) * 3 + column / 3;
        row_masks[row] |= bit;
        column_masks[column] |= bit;
        box_masks[box_index] |= bit;
    }

    let mut best: Option<(usize, u16, u32)> = None;

    for index in 0..CELL_COUNT {
        if grid.0[index] != 0 {
            continue;
        }

        let row = index / 9;
        let column = index % 9;
        let box_index = (row / 3) * 3 + column / 3;
        let candidates = ALL_DIGITS
            & !(row_masks[row] | column_masks[column] | box_masks[box_index]);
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

pub(super) fn used_digits(grid: &Grid, index: usize) -> u16 {
    peers(index).fold(0, |used, peer| {
        let value = grid.0[peer];
        if value == 0 {
            used
        } else {
            used | (1 << value)
        }
    })
}

pub(super) fn peers(index: usize) -> impl Iterator<Item = usize> {
    let row = index / 9;
    let column = index % 9;
    let box_row = row / 3 * 3;
    let box_column = column / 3 * 3;

    (0..9)
        .map(move |offset| row * 9 + offset)
        .chain((0..9).map(move |offset| offset * 9 + column))
        .chain((0..3).flat_map(move |row_offset| {
            (0..3).map(move |column_offset| (box_row + row_offset) * 9 + box_column + column_offset)
        }))
        .filter(move |&peer| peer != index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::cancellation::CancellationToken;

    const KNOWN_PUZZLE: &str =
        "530070000600195000098000060800060003400803001700020006060000280000419005000080079";
    const KNOWN_SOLUTION: &str =
        "534678912672195348198342567859761423426853791713924856961537284287419635345286179";

    fn grid_from_digits(digits: &str) -> Grid {
        let cells: Vec<u8> = digits.bytes().map(|digit| digit - b'0').collect();
        Grid::from_cells(cells.try_into().expect("test grid must have 81 cells"))
            .expect("test grid must be valid")
    }

    #[test]
    fn validates_partial_grids_and_rejects_duplicate_values() {
        assert!(grid_from_digits(KNOWN_PUZZLE).validate().is_ok());

        let mut invalid = [0; CELL_COUNT];
        invalid[0] = 5;
        invalid[1] = 5;
        assert_eq!(
            Grid::from_cells(invalid),
            Err(GridError::DuplicateValue { index: 1, value: 5 })
        );
    }

    #[test]
    fn solver_counts_solutions_up_to_the_requested_limit() {
        let puzzle = grid_from_digits(KNOWN_PUZZLE);
        let solution = grid_from_digits(KNOWN_SOLUTION);
        assert!(solution.is_complete_solution());
        assert_eq!(count_solutions(&puzzle, 2), 1);
        assert_eq!(count_solutions(&Grid::empty(), 2), 2);
    }

    #[test]
    fn seeded_generation_is_reproducible_and_has_one_solution() {
        let first = generate_unique(42, 40).expect("target should be reachable");
        let second = generate_unique(42, 40).expect("same seed should reproduce");

        assert_eq!(first, second);
        assert!(first.solution.is_complete_solution());
        assert_eq!(first.puzzle.clue_count(), 40);
        assert_eq!(count_solutions(&first.puzzle, 2), 1);
        assert!(
            first
                .puzzle
                .cells()
                .iter()
                .zip(first.solution.cells())
                .all(|(&given, &answer)| given == 0 || given == answer)
        );
    }

    #[test]
    fn rejects_targets_outside_the_sudoku_range() {
        assert_eq!(
            generate_unique(1, 16),
            Err(GenerationError::InvalidClueTarget { target: 16 })
        );
    }

    #[test]
    fn generation_and_solution_counting_stop_when_cancelled() {
        let cancellation = CancellationToken::default();
        cancellation.cancel();
        assert_eq!(
            generate_unique_cancellable(1, 40, &cancellation),
            Err(GenerationError::Cancelled)
        );
        assert_eq!(
            count_solutions_cancellable(&Grid::empty(), 2, &cancellation),
            Err(GenerationError::Cancelled)
        );
    }
}
