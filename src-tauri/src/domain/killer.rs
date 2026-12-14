use rand::{Rng, SeedableRng, seq::SliceRandom};
use rand_chacha::ChaCha8Rng;

use super::cancellation::CancellationToken;
use super::classic_rating::{RatingError, SolverState, Technique, next_logical_deduction};
use super::sudoku::{
    CELL_COUNT, GenerationError, Grid, GridError, generate_unique, generate_unique_cancellable,
    peers,
};

const ALL_DIGITS: u16 = 0b11_1111_1110;
pub const KILLER_GENERATOR_VERSION: u16 = 2;
pub const KILLER_RATED_GENERATOR_VERSION: u16 = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cage {
    pub target_sum: u16,
    pub cells: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RatedKillerPuzzle {
    pub puzzle: KillerPuzzle,
    pub rating: KillerRating,
    pub attempts: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillerPuzzle {
    pub puzzle: Grid,
    pub solution: Grid,
    pub cages: Vec<Cage>,
    pub seed: u64,
    pub generator_version: u16,
    pub fingerprint: u64,
}

pub fn generate_killer_at_difficulty(
    seed: u64,
    difficulty: KillerDifficulty,
    max_attempts: u16,
) -> Result<RatedKillerPuzzle, KillerRatingError> {
    generate_killer_at_difficulty_inner(seed, difficulty, max_attempts, None)
}

pub fn generate_killer_at_difficulty_cancellable(
    seed: u64,
    difficulty: KillerDifficulty,
    max_attempts: u16,
    cancellation: &CancellationToken,
) -> Result<RatedKillerPuzzle, KillerRatingError> {
    generate_killer_at_difficulty_inner(seed, difficulty, max_attempts, Some(cancellation))
}

fn generate_killer_at_difficulty_inner(
    seed: u64,
    difficulty: KillerDifficulty,
    max_attempts: u16,
    cancellation: Option<&CancellationToken>,
) -> Result<RatedKillerPuzzle, KillerRatingError> {
    if max_attempts == 0 {
        return Err(KillerRatingError::InvalidAttemptLimit);
    }

    for attempt in 0..max_attempts {
        if cancellation.is_some_and(CancellationToken::is_cancelled) {
            return Err(KillerRatingError::Cancelled);
        }
        let candidate_seed = seed.wrapping_add(u64::from(attempt));
        let generated = match cancellation {
            Some(cancellation) => generate_unique_killer_cancellable(candidate_seed, cancellation),
            None => generate_unique_killer(candidate_seed),
        };
        let mut puzzle = match generated {
            Ok(puzzle) => puzzle,
            Err(
                KillerGenerationError::NoSolutionFound
                | KillerGenerationError::CouldNotProduceUniquePuzzle,
            ) => continue,
            Err(KillerGenerationError::Cancelled) => {
                return Err(KillerRatingError::Cancelled);
            }
            Err(error) => return Err(KillerRatingError::Generation(error)),
        };
        let mut rating = rate_killer_inner(&puzzle.puzzle, &puzzle.cages, cancellation, false)?;

        if rating.difficulty > difficulty {
            let mut positions: Vec<usize> = (0..CELL_COUNT)
                .filter(|&index| puzzle.puzzle.cells()[index] == 0)
                .collect();
            positions.shuffle(&mut ChaCha8Rng::seed_from_u64(
                candidate_seed.rotate_left(17),
            ));

            for index in positions {
                if cancellation.is_some_and(CancellationToken::is_cancelled) {
                    return Err(KillerRatingError::Cancelled);
                }
                let previous_rating = rating.clone();
                puzzle.puzzle.cells_mut()[index] = puzzle.solution.cells()[index];
                puzzle.fingerprint = killer_fingerprint(&puzzle.puzzle, &puzzle.cages);
                rating = rate_killer_inner(&puzzle.puzzle, &puzzle.cages, cancellation, false)?;
                if rating.difficulty == difficulty && difficulty == KillerDifficulty::Medium {
            const MEDIUM_MIN_CLUES: usize = 10;
            let mut clues = puzzle.puzzle.cells().iter().filter(|&&d| d != 0).count();
            if clues < MEDIUM_MIN_CLUES {
                let mut positions: Vec<usize> = (0..CELL_COUNT)
                    .filter(|&index| puzzle.puzzle.cells()[index] == 0)
                    .collect();
                positions.shuffle(&mut ChaCha8Rng::seed_from_u64(
                    candidate_seed.rotate_left(29),
                ));
                for index in positions {
                    if clues >= MEDIUM_MIN_CLUES {
                        break;
                    }
                    if cancellation.is_some_and(CancellationToken::is_cancelled) {
                        return Err(KillerRatingError::Cancelled);
                    }
                    let previous_rating = rating.clone();
                    puzzle.puzzle.cells_mut()[index] = puzzle.solution.cells()[index];
                    let next_rating =
                        rate_killer_inner(&puzzle.puzzle, &puzzle.cages, cancellation, false)?;
                    if next_rating.difficulty == KillerDifficulty::Medium {
                        rating = next_rating;
                        clues += 1;
                    } else {
                        puzzle.puzzle.cells_mut()[index] = 0;
                        rating = previous_rating;
                    }
                }
            }
        }

        if rating.difficulty == difficulty {
                    break;
                }
                if rating.difficulty < difficulty {
                    puzzle.puzzle.cells_mut()[index] = 0;
                    puzzle.fingerprint = killer_fingerprint(&puzzle.puzzle, &puzzle.cages);
                    rating = previous_rating;
                }
            }
        } else if rating.difficulty < difficulty {
            let mut positions: Vec<usize> = (0..CELL_COUNT)
                .filter(|&index| puzzle.puzzle.cells()[index] != 0)
                .collect();
            positions.shuffle(&mut ChaCha8Rng::seed_from_u64(
                candidate_seed.rotate_right(11),
            ));

            for index in positions {
                if cancellation.is_some_and(CancellationToken::is_cancelled) {
                    return Err(KillerRatingError::Cancelled);
                }
                let given = puzzle.puzzle.cells()[index];
                puzzle.puzzle.cells_mut()[index] = 0;
                let solution_count = match cancellation {
                    Some(cancellation) => count_killer_solutions_cancellable(
                        &puzzle.puzzle,
                        &puzzle.cages,
                        2,
                        cancellation,
                    ),
                    None => count_killer_solutions(&puzzle.puzzle, &puzzle.cages, 2),
                }
                .map_err(|error| {
                    if error == KillerSolveError::Cancelled {
                        KillerRatingError::Cancelled
                    } else {
                        KillerRatingError::InvalidPuzzle(error)
                    }
                })?;
                if solution_count != 1 {
                    puzzle.puzzle.cells_mut()[index] = given;
                    continue;
                }

                puzzle.fingerprint = killer_fingerprint(&puzzle.puzzle, &puzzle.cages);
                rating = rate_killer_inner(&puzzle.puzzle, &puzzle.cages, cancellation, false)?;
                if rating.difficulty == difficulty && difficulty == KillerDifficulty::Medium {
            const MEDIUM_MIN_CLUES: usize = 10;
            let mut clues = puzzle.puzzle.cells().iter().filter(|&&d| d != 0).count();
            if clues < MEDIUM_MIN_CLUES {
                let mut positions: Vec<usize> = (0..CELL_COUNT)
                    .filter(|&index| puzzle.puzzle.cells()[index] == 0)
                    .collect();
                positions.shuffle(&mut ChaCha8Rng::seed_from_u64(
                    candidate_seed.rotate_left(29),
                ));
                for index in positions {
                    if clues >= MEDIUM_MIN_CLUES {
                        break;
                    }
                    if cancellation.is_some_and(CancellationToken::is_cancelled) {
                        return Err(KillerRatingError::Cancelled);
                    }
                    let previous_rating = rating.clone();
                    puzzle.puzzle.cells_mut()[index] = puzzle.solution.cells()[index];
                    let next_rating =
                        rate_killer_inner(&puzzle.puzzle, &puzzle.cages, cancellation, false)?;
                    if next_rating.difficulty == KillerDifficulty::Medium {
                        rating = next_rating;
                        clues += 1;
                    } else {
                        puzzle.puzzle.cells_mut()[index] = 0;
                        rating = previous_rating;
                    }
                }
            }
        }

        if rating.difficulty == difficulty {
                    break;
                }
                if rating.difficulty > difficulty {
                    puzzle.puzzle.cells_mut()[index] = given;
                    puzzle.fingerprint = killer_fingerprint(&puzzle.puzzle, &puzzle.cages);
                    continue;
                }
            }
        }

        if rating.difficulty == difficulty && difficulty == KillerDifficulty::Medium {
            const MEDIUM_MIN_CLUES: usize = 10;
            let mut clues = puzzle.puzzle.cells().iter().filter(|&&d| d != 0).count();
            if clues < MEDIUM_MIN_CLUES {
                let mut positions: Vec<usize> = (0..CELL_COUNT)
                    .filter(|&index| puzzle.puzzle.cells()[index] == 0)
                    .collect();
                positions.shuffle(&mut ChaCha8Rng::seed_from_u64(
                    candidate_seed.rotate_left(29),
                ));
                for index in positions {
                    if clues >= MEDIUM_MIN_CLUES {
                        break;
                    }
                    if cancellation.is_some_and(CancellationToken::is_cancelled) {
                        return Err(KillerRatingError::Cancelled);
                    }
                    let previous_rating = rating.clone();
                    puzzle.puzzle.cells_mut()[index] = puzzle.solution.cells()[index];
                    let next_rating =
                        rate_killer_inner(&puzzle.puzzle, &puzzle.cages, cancellation, false)?;
                    if next_rating.difficulty == KillerDifficulty::Medium {
                        rating = next_rating;
                        clues += 1;
                    } else {
                        puzzle.puzzle.cells_mut()[index] = 0;
                        rating = previous_rating;
                    }
                }
            }
        }

        if rating.difficulty == difficulty {
            puzzle.generator_version = KILLER_RATED_GENERATOR_VERSION;
            puzzle.fingerprint = killer_fingerprint(&puzzle.puzzle, &puzzle.cages);
            return Ok(RatedKillerPuzzle {
                puzzle,
                rating,
                attempts: attempt + 1,
            });
        }
    }

    Err(KillerRatingError::AttemptsExhausted {
        difficulty,
        attempts: max_attempts,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum KillerDifficulty {
    Easy,
    Medium,
    Hard,
    Expert,
}

impl std::str::FromStr for KillerDifficulty {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "easy" => Ok(Self::Easy),
            "medium" => Ok(Self::Medium),
            "hard" => Ok(Self::Hard),
            "expert" => Ok(Self::Expert),
            _ => Err(()),
        }
    }
}

impl KillerDifficulty {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Easy => "easy",
            Self::Medium => "medium",
            Self::Hard => "hard",
            Self::Expert => "expert",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum KillerTechnique {
    Single,
    CageCombination,
    LockedCandidate,
    Pair,
    Triple,
    XWing,
    XYWingOrColoring,
    Swordfish,
    BoundedSearch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillerRating {
    pub difficulty: KillerDifficulty,
    pub highest_technique: KillerTechnique,
    pub score: u32,
    pub steps: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KillerRatingError {
    Generation(KillerGenerationError),
    InvalidPuzzle(KillerSolveError),
    InvalidGrid(RatingError),
    Contradiction,
    NoUniqueSolution,
    InvalidAttemptLimit,
    AttemptsExhausted {
        difficulty: KillerDifficulty,
        attempts: u16,
    },
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KillerGenerationError {
    ClassicGeneration(GenerationError),
    InvalidCageLayout(KillerLayoutError),
    Solver(KillerSolveError),
    NoSolutionFound,
    CouldNotProduceUniquePuzzle,
    Cancelled,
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
    Cancelled,
}

pub fn generate_unique_killer(seed: u64) -> Result<KillerPuzzle, KillerGenerationError> {
    generate_unique_killer_inner(seed, None)
}

pub fn generate_unique_killer_cancellable(
    seed: u64,
    cancellation: &CancellationToken,
) -> Result<KillerPuzzle, KillerGenerationError> {
    generate_unique_killer_inner(seed, Some(cancellation))
}

fn generate_unique_killer_inner(
    seed: u64,
    cancellation: Option<&CancellationToken>,
) -> Result<KillerPuzzle, KillerGenerationError> {
    let classic = match cancellation {
        Some(cancellation) => generate_unique_cancellable(seed, CELL_COUNT, cancellation),
        None => generate_unique(seed, CELL_COUNT),
    }
    .map_err(|error| {
        if error == GenerationError::Cancelled {
            KillerGenerationError::Cancelled
        } else {
            KillerGenerationError::ClassicGeneration(error)
        }
    })?;
    let cages = generate_cages(&classic.solution, seed ^ 0x4b49_4c4c_4552)
        .map_err(KillerGenerationError::InvalidCageLayout)?;
    let empty = Grid::empty();
    let empty_solutions = match cancellation {
        Some(cancellation) => count_killer_solutions_cancellable(&empty, &cages, 2, cancellation),
        None => count_killer_solutions(&empty, &cages, 2),
    }
    .map_err(|error| {
        if error == KillerSolveError::Cancelled {
            KillerGenerationError::Cancelled
        } else {
            KillerGenerationError::Solver(error)
        }
    })?;

    let mut puzzle = if empty_solutions == 1 {
        empty
    } else {
        let mut puzzle = classic.solution;
        let mut positions: Vec<usize> = (0..CELL_COUNT).collect();
        positions.shuffle(&mut ChaCha8Rng::seed_from_u64(seed.rotate_left(23)));

        for index in positions {
            if cancellation.is_some_and(CancellationToken::is_cancelled) {
                return Err(KillerGenerationError::Cancelled);
            }
            let original = puzzle.cells()[index];
            puzzle.cells_mut()[index] = 0;
            let solutions = match cancellation {
                Some(cancellation) => {
                    count_killer_solutions_cancellable(&puzzle, &cages, 2, cancellation)
                }
                None => count_killer_solutions(&puzzle, &cages, 2),
            }
            .map_err(|error| {
                if error == KillerSolveError::Cancelled {
                    KillerGenerationError::Cancelled
                } else {
                    KillerGenerationError::Solver(error)
                }
            })?;
            match solutions {
                1 => {}
                _ => puzzle.cells_mut()[index] = original,
            }
        }
        puzzle
    };

    Ok(KillerPuzzle {
        fingerprint: killer_fingerprint(&puzzle, &cages),
        puzzle,
        solution: classic.solution,
        cages,
        seed,
        generator_version: KILLER_GENERATOR_VERSION,
    })
}

pub fn killer_fingerprint(puzzle: &Grid, cages: &[Cage]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325;
    for byte in b"mysudoku-killer-v1"
        .iter()
        .copied()
        .chain(puzzle.cells().iter().copied())
    {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }

    for cage in cages {
        let mut cells = cage.cells.clone();
        cells.sort_unstable();
        for byte in cage
            .target_sum
            .to_le_bytes()
            .into_iter()
            .chain([cells.len() as u8])
            .chain(cells)
        {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}

impl KillerTechnique {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::CageCombination => "cage_combination",
            Self::LockedCandidate => "locked_candidate",
            Self::Pair => "pair",
            Self::Triple => "triple",
            Self::XWing => "x_wing",
            Self::XYWingOrColoring => "xy_wing_or_coloring",
            Self::Swordfish => "swordfish",
            Self::BoundedSearch => "bounded_search",
        }
    }

    fn weight(self) -> u32 {
        match self {
            Self::Single => 12,
            Self::CageCombination => 35,
            Self::LockedCandidate => 40,
            Self::Pair => 50,
            Self::Triple => 65,
            Self::XWing => 85,
            Self::XYWingOrColoring => 110,
            Self::Swordfish => 140,
            Self::BoundedSearch => 200,
        }
    }

    fn difficulty(self) -> KillerDifficulty {
        match self {
            Self::Single => KillerDifficulty::Easy,
            Self::CageCombination | Self::LockedCandidate | Self::Pair => KillerDifficulty::Medium,
            Self::Triple | Self::XWing | Self::XYWingOrColoring => KillerDifficulty::Hard,
            Self::Swordfish | Self::BoundedSearch => KillerDifficulty::Expert,
        }
    }
}

pub fn rate_killer(grid: &Grid, cages: &[Cage]) -> Result<KillerRating, KillerRatingError> {
    rate_killer_inner(grid, cages, None, true)
}

fn rate_killer_inner(
    grid: &Grid,
    cages: &[Cage],
    cancellation: Option<&CancellationToken>,
    require_unique_solution: bool,
) -> Result<KillerRating, KillerRatingError> {
    if cancellation.is_some_and(CancellationToken::is_cancelled) {
        return Err(KillerRatingError::Cancelled);
    }
    validate_cage_structure(cages).map_err(|error| {
        KillerRatingError::InvalidPuzzle(KillerSolveError::InvalidLayout(error))
    })?;
    if require_unique_solution {
        let solution_count = match cancellation {
            Some(cancellation) => count_killer_solutions_cancellable(grid, cages, 2, cancellation),
            None => count_killer_solutions(grid, cages, 2),
        }
        .map_err(|error| {
            if error == KillerSolveError::Cancelled {
                KillerRatingError::Cancelled
            } else {
                KillerRatingError::InvalidPuzzle(error)
            }
        })?;
        if solution_count != 1 {
            return Err(KillerRatingError::NoUniqueSolution);
        }
    }

    let mut state = SolverState::new(grid).map_err(KillerRatingError::InvalidGrid)?;
    let mut highest_technique = KillerTechnique::Single;
    let mut score = 0;
    let mut steps = 0_u16;

    while !state.is_solved() {
        if cancellation.is_some_and(CancellationToken::is_cancelled) {
            return Err(KillerRatingError::Cancelled);
        }
        if let Some(technique) = apply_cage_combinations(&mut state, cages, cancellation)? {
            highest_technique = highest_technique.max(technique);
            score += technique.weight();
            steps = steps.saturating_add(1);
            continue;
        }

        if let Some(technique) =
            next_logical_deduction(&mut state).map_err(KillerRatingError::InvalidGrid)?
        {
            let killer_technique = map_classic_technique(technique);
            highest_technique = highest_technique.max(killer_technique);
            score += technique.weight();
            steps = steps.saturating_add(1);
            continue;
        }

        highest_technique = highest_technique.max(KillerTechnique::BoundedSearch);
        score += KillerTechnique::BoundedSearch.weight();
        steps = steps.saturating_add(1);
        break;
    }

    Ok(KillerRating {
        difficulty: highest_technique.difficulty(),
        highest_technique,
        score,
        steps,
    })
}

fn map_classic_technique(technique: Technique) -> KillerTechnique {
    match technique {
        Technique::NakedSingle | Technique::HiddenSingle => KillerTechnique::Single,
        Technique::LockedCandidate => KillerTechnique::LockedCandidate,
        Technique::NakedPair | Technique::HiddenPair => KillerTechnique::Pair,
        Technique::NakedTriple | Technique::HiddenTriple => KillerTechnique::Triple,
        Technique::XWing => KillerTechnique::XWing,
        Technique::XYWing | Technique::SimpleColoring => KillerTechnique::XYWingOrColoring,
        Technique::Swordfish => KillerTechnique::Swordfish,
        Technique::BoundedSearch => KillerTechnique::BoundedSearch,
    }
}

fn apply_cage_combinations(
    state: &mut SolverState,
    cages: &[Cage],
    cancellation: Option<&CancellationToken>,
) -> Result<Option<KillerTechnique>, KillerRatingError> {
    for cage in cages {
        if cancellation.is_some_and(CancellationToken::is_cancelled) {
            return Err(KillerRatingError::Cancelled);
        }
        let support = cage_assignment_support(state, cage, cancellation)?;
        for &cell in &cage.cells {
            let index = usize::from(cell);
            if state.grid.cells()[index] != 0 {
                continue;
            }
            let unsupported = state.candidates[index] & !support[index];
            if unsupported != 0 {
                state
                    .eliminate(index, unsupported)
                    .map_err(KillerRatingError::InvalidGrid)?;
                return Ok(Some(if state.candidates[index].count_ones() == 1 {
                    KillerTechnique::Single
                } else {
                    KillerTechnique::CageCombination
                }));
            }
        }
    }
    Ok(None)
}

fn cage_assignment_support(
    state: &SolverState,
    cage: &Cage,
    cancellation: Option<&CancellationToken>,
) -> Result<[u16; CELL_COUNT], KillerRatingError> {
    let mut used = 0_u16;
    let mut remaining_sum = cage.target_sum;
    let mut empty_cells = Vec::new();
    for &cell in &cage.cells {
        let index = usize::from(cell);
        let digit = state.grid.cells()[index];
        if digit == 0 {
            empty_cells.push(index);
            continue;
        }
        let bit = 1 << digit;
        if used & bit != 0 {
            return Err(KillerRatingError::Contradiction);
        }
        used |= bit;
        remaining_sum = remaining_sum
            .checked_sub(u16::from(digit))
            .ok_or(KillerRatingError::Contradiction)?;
    }

    empty_cells.sort_by_key(|&index| state.candidates[index].count_ones());
    let mut search = CageAssignmentSearch {
        state,
        cells: &empty_cells,
        assignments: Vec::with_capacity(empty_cells.len()),
        support: [0_u16; CELL_COUNT],
        cancellation,
    };
    if !search.run(0, used, remaining_sum) {
        return Err(KillerRatingError::Cancelled);
    }
    if empty_cells.iter().any(|&index| search.support[index] == 0) {
        return Err(KillerRatingError::Contradiction);
    }
    Ok(search.support)
}

struct CageAssignmentSearch<'a> {
    state: &'a SolverState,
    cells: &'a [usize],
    assignments: Vec<(usize, u8)>,
    support: [u16; CELL_COUNT],
    cancellation: Option<&'a CancellationToken>,
}

impl CageAssignmentSearch<'_> {
    fn run(&mut self, offset: usize, used: u16, remaining_sum: u16) -> bool {
        if self
            .cancellation
            .is_some_and(CancellationToken::is_cancelled)
        {
            return false;
        }
        if offset == self.cells.len() {
            if remaining_sum == 0 {
                for &(index, digit) in &self.assignments {
                    self.support[index] |= 1 << digit;
                }
            }
            return true;
        }

        let index = self.cells[offset];
        for digit in 1_u8..=9 {
            let bit = 1 << digit;
            if self.state.candidates[index] & bit == 0 || used & bit != 0 {
                continue;
            }
            if self
                .assignments
                .iter()
                .any(|&(assigned_index, assigned_digit)| {
                    assigned_digit == digit && peers(index).any(|peer| peer == assigned_index)
                })
            {
                continue;
            }
            let Some(next_sum) = remaining_sum.checked_sub(u16::from(digit)) else {
                continue;
            };
            let next_used = used | bit;
            let remaining_cells = self.cells.len() - offset - 1;
            if !remaining_sum_is_possible(next_sum, next_used, remaining_cells) {
                continue;
            }

            self.assignments.push((index, digit));
            let completed = self.run(offset + 1, next_used, next_sum);
            self.assignments.pop();
            if !completed {
                return false;
            }
        }
        true
    }
}

pub fn generate_cages(solution: &Grid, seed: u64) -> Result<Vec<Cage>, KillerLayoutError> {
    if !solution.is_complete_solution() {
        return Err(KillerLayoutError::InvalidSolution);
    }

    const TARGET_SIZES: [usize; 7] = [2, 2, 3, 3, 3, 4, 4];
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut unassigned = [true; CELL_COUNT];
    let mut cages = Vec::new();

    while let Some(start) = choose_unassigned(&unassigned, &mut rng) {
        unassigned[start] = false;
        let target_size = TARGET_SIZES[rng.random_range(0..TARGET_SIZES.len())];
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

    merge_single_cell_cages(&mut cages, solution);
    for cage in &mut cages {
        cage.cells.sort_unstable();
    }
    cages.sort_by_key(|cage| cage.cells[0]);

    validate_cages(solution, &cages)?;
    Ok(cages)
}

fn merge_single_cell_cages(cages: &mut Vec<Cage>, solution: &Grid) {
    let mut cell_to_cage = [0_usize; CELL_COUNT];
    for (cage_index, cage) in cages.iter().enumerate() {
        for &cell in &cage.cells {
            cell_to_cage[usize::from(cell)] = cage_index;
        }
    }

    for cage_index in 0..cages.len() {
        if cages[cage_index].cells.len() != 1 {
            continue;
        }
        let cell = cages[cage_index].cells[0];
        let digit = solution.cells()[usize::from(cell)];

        let mut best_target: Option<(usize, usize)> = None;
        for max_size in [4_usize, 5_usize] {
            for neighbor in orthogonal_neighbors(usize::from(cell)) {
                let target_index = cell_to_cage[neighbor];
                if target_index == cage_index || cages[target_index].cells.is_empty() {
                    continue;
                }
                let target_len = cages[target_index].cells.len();
                if target_len >= max_size {
                    continue;
                }
                let has_digit = cages[target_index]
                    .cells
                    .iter()
                    .any(|&member| solution.cells()[usize::from(member)] == digit);
                if has_digit {
                    continue;
                }
                if best_target.is_none_or(|(_, best_len)| target_len < best_len) {
                    best_target = Some((target_index, target_len));
                }
            }
            if best_target.is_some() {
                break;
            }
        }

        if let Some((target_index, _)) = best_target {
            cages[target_index].cells.push(cell);
            cages[target_index].target_sum += u16::from(digit);
            cages[cage_index].cells.clear();
            cages[cage_index].target_sum = 0;
            cell_to_cage[usize::from(cell)] = target_index;
        }
    }

    cages.retain(|cage| !cage.cells.is_empty());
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
    count_killer_solutions_inner(grid, cages, limit, None)
}

pub fn count_killer_solutions_cancellable(
    grid: &Grid,
    cages: &[Cage],
    limit: usize,
    cancellation: &CancellationToken,
) -> Result<usize, KillerSolveError> {
    count_killer_solutions_inner(grid, cages, limit, Some(cancellation))
}

fn count_killer_solutions_inner(
    grid: &Grid,
    cages: &[Cage],
    limit: usize,
    cancellation: Option<&CancellationToken>,
) -> Result<usize, KillerSolveError> {
    if cancellation.is_some_and(CancellationToken::is_cancelled) {
        return Err(KillerSolveError::Cancelled);
    }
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
    if !count_killer_solutions_recursive(
        &mut working,
        cages,
        &cell_cages,
        limit,
        &mut count,
        cancellation,
    ) {
        return Err(KillerSolveError::Cancelled);
    }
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
    cancellation: Option<&CancellationToken>,
) -> bool {
    if cancellation.is_some_and(CancellationToken::is_cancelled) {
        return false;
    }
    if *count >= limit {
        return true;
    }

    let Some((index, candidates)) = best_killer_cell(grid, cages, cell_cages) else {
        *count += 1;
        return true;
    };

    for digit in 1u8..=9 {
        let bit = 1 << digit;
        if candidates & bit == 0 {
            continue;
        }

        grid.cells_mut()[index] = digit;
        let completed =
            count_killer_solutions_recursive(grid, cages, cell_cages, limit, count, cancellation);
        grid.cells_mut()[index] = 0;
        if !completed {
            return false;
        }

        if *count >= limit {
            return true;
        }
    }
    true
}

fn best_killer_cell(
    grid: &Grid,
    cages: &[Cage],
    cell_cages: &[usize; CELL_COUNT],
) -> Option<(usize, u16)> {
    let mut row_used = [0_u16; 9];
    let mut col_used = [0_u16; 9];
    let mut box_used = [0_u16; 9];
    for (index, &digit) in grid.cells().iter().enumerate() {
        if digit == 0 {
            continue;
        }
        let bit = 1_u16 << digit;
        let row = index / 9;
        let col = index % 9;
        row_used[row] |= bit;
        col_used[col] |= bit;
        box_used[(row / 3) * 3 + col / 3] |= bit;
    }

    let mut cage_used = [0_u16; CELL_COUNT];
    let mut cage_sum = [0_u16; CELL_COUNT];
    let mut cage_empty = [0_usize; CELL_COUNT];
    for (cage_index, cage) in cages.iter().enumerate() {
        let mut used = 0_u16;
        let mut sum = 0_u16;
        let mut empty = 0_usize;
        for &cell in &cage.cells {
            let digit = grid.cells()[usize::from(cell)];
            if digit == 0 {
                empty += 1;
            } else {
                used |= 1_u16 << digit;
                sum += u16::from(digit);
            }
        }
        cage_used[cage_index] = used;
        cage_sum[cage_index] = sum;
        cage_empty[cage_index] = empty;
    }

    let mut best: Option<(usize, u16, u32)> = None;

    for index in 0..CELL_COUNT {
        if grid.cells()[index] != 0 {
            continue;
        }

        let row = index / 9;
        let col = index % 9;
        let box_idx = (row / 3) * 3 + col / 3;
        let cage_index = cell_cages[index];
        let used = cage_used[cage_index];
        let sum = cage_sum[cage_index];
        let empty_count = cage_empty[cage_index];
        let mut candidates = ALL_DIGITS & !(row_used[row] | col_used[col] | box_used[box_idx] | used);

        if empty_count == 1 {
            let needed = cages[cage_index].target_sum.checked_sub(sum);
            candidates &= match needed {
                Some(d) if (1..=9).contains(&d) => 1_u16 << d,
                _ => 0,
            };
        } else {
            let target_sum = cages[cage_index].target_sum;
            let mut mask = candidates;
            while mask != 0 {
                let digit = mask.trailing_zeros() as u16;
                let bit = 1_u16 << digit;
                mask &= !bit;
                let Some(remaining_sum) = target_sum.checked_sub(sum + digit) else {
                    candidates &= !bit;
                    continue;
                };
                if !remaining_sum_is_possible(remaining_sum, used | bit, empty_count - 1) {
                    candidates &= !bit;
                }
            }
        }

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

fn remaining_sum_is_possible(target: u16, used: u16, empty_count: usize) -> bool {
    if empty_count == 0 {
        return target == 0;
    }

    let available = ALL_DIGITS & !used;
    if (available.count_ones() as usize) < empty_count {
        return false;
    }

    let mut min_sum = 0_u16;
    let mut rem = empty_count;
    for d in 1_u16..=9 {
        if available & (1 << d) != 0 {
            min_sum += d;
            rem -= 1;
            if rem == 0 {
                break;
            }
        }
    }

    let mut max_sum = 0_u16;
    let mut rem = empty_count;
    for d in (1_u16..=9).rev() {
        if available & (1 << d) != 0 {
            max_sum += d;
            rem -= 1;
            if rem == 0 {
                break;
            }
        }
    }

    (min_sum..=max_sum).contains(&target)
}

fn choose_unassigned(unassigned: &[bool; CELL_COUNT], rng: &mut ChaCha8Rng) -> Option<usize> {
    let mut min_degree = usize::MAX;
    let mut candidates = Vec::new();
    for (index, &is_unassigned) in unassigned.iter().enumerate() {
        if !is_unassigned {
            continue;
        }
        let degree = orthogonal_neighbors(index)
            .filter(|&neighbor| unassigned[neighbor])
            .count();
        if degree < min_degree {
            min_degree = degree;
            candidates.clear();
            candidates.push(index);
        } else if degree == min_degree {
            candidates.push(index);
        }
    }
    (!candidates.is_empty()).then(|| candidates[rng.random_range(0..candidates.len())])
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
    fn killer_rating_uses_exact_cage_combinations() {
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
        let rating = rate_killer(&Grid::empty(), &single_cell_cages)
            .expect("cage sums should determine a unique solution");

        assert_eq!(rating.difficulty, KillerDifficulty::Easy);
        assert_eq!(rating.highest_technique, KillerTechnique::Single);
        assert!(rating.steps > 0);
    }

    #[test]
    fn killer_generation_is_seeded_and_has_one_solution() {
        let first = generate_unique_killer(123).expect("generator should reach a unique puzzle");
        let second = generate_unique_killer(123).expect("same seed should reproduce");

        assert_eq!(first, second);
        assert_ne!(first.fingerprint, 0);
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

    #[test]
    fn killer_generator_produces_unique_samples_for_all_four_levels() {
        let samples = [
            (1, KillerDifficulty::Easy),
            (1, KillerDifficulty::Medium),
            (27, KillerDifficulty::Hard),
            (123, KillerDifficulty::Expert),
        ];

        for (seed, difficulty) in samples {
            let generated = generate_killer_at_difficulty(seed, difficulty, 1)
                .expect("seed fixture should produce its expected Killer level");
            assert_eq!(generated.rating.difficulty, difficulty);
            assert_eq!(
                count_killer_solutions(&generated.puzzle.puzzle, &generated.puzzle.cages, 2),
                Ok(1)
            );
            assert_eq!(
                generated.puzzle.fingerprint,
                killer_fingerprint(&generated.puzzle.puzzle, &generated.puzzle.cages)
            );
            let regenerated = generate_killer_at_difficulty(generated.puzzle.seed, difficulty, 1)
                .expect("reported Killer seed should reproduce its rated puzzle");
            assert_eq!(generated.puzzle, regenerated.puzzle);
            assert_eq!(generated.rating, regenerated.rating);
        }
    }

    #[test]
    fn killer_generation_and_solver_stop_when_cancelled() {
        let cancellation = CancellationToken::default();
        cancellation.cancel();

        assert_eq!(
            count_killer_solutions_cancellable(&Grid::empty(), &[], 2, &cancellation),
            Err(KillerSolveError::Cancelled)
        );
        assert_eq!(
            generate_killer_at_difficulty_cancellable(1, KillerDifficulty::Easy, 10, &cancellation),
            Err(KillerRatingError::Cancelled)
        );
    }

    #[test]
    fn generated_cages_avoid_excessive_singletons_and_sort_top_left() {
        for seed in 1_u64..=10 {
            let solution = generate_unique(seed, 81).expect("a full grid is a valid puzzle");
            let cages = generate_cages(&solution.solution, seed ^ 0x4b49_4c4c_4552)
                .expect("cages should be valid");
            let singletons = cages.iter().filter(|cage| cage.cells.len() == 1).count();
            assert!(
                singletons <= 2,
                "seed {seed} produced too many 1-cell cages: {singletons}"
            );
            assert!(cages.iter().all(|cage| {
                (1..=5).contains(&cage.cells.len())
                    && cage.cells.windows(2).all(|pair| pair[0] < pair[1])
            }));
        }
    }

    #[test]
    fn killer_medium_provides_playable_clues_while_preserving_medium_rating() {
        let generated = generate_killer_at_difficulty(1, KillerDifficulty::Medium, 5)
            .expect("Medium Killer puzzle should generate");
        let clue_count = generated
            .puzzle
            .puzzle
            .cells()
            .iter()
            .filter(|&&digit| digit != 0)
            .count();
        assert_eq!(generated.rating.difficulty, KillerDifficulty::Medium);
        assert!(
            clue_count >= 8,
            "Medium Killer should keep playable starting clues, got {clue_count}"
        );
    }

    #[test]
    fn killer_generator_reports_when_the_requested_rating_is_not_reached() {
        let mut exhausted = false;
        for seed in 1_u64..=20 {
            if matches!(
                generate_killer_at_difficulty(seed, KillerDifficulty::Expert, 1),
                Err(KillerRatingError::AttemptsExhausted {
                    difficulty: KillerDifficulty::Expert,
                    attempts: 1
                })
            ) {
                exhausted = true;
                break;
            }
        }
        assert!(exhausted, "at least one seed in 1..=20 should not hit Expert on first attempt");
    }
}
