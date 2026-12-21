use std::collections::HashSet;

use rand::{SeedableRng, seq::SliceRandom};
use rand_chacha::ChaCha8Rng;

use super::cancellation::CancellationToken;
use super::sudoku::{
    CELL_COUNT, GenerationError, Grid, GridError, Puzzle, SudokuVariant, best_empty_cell_variant,
    count_solutions, count_solutions_cancellable, count_solutions_variant,
    count_solutions_variant_cancellable, extra_units, fingerprint, generate_unique,
    generate_unique_variant, generate_unique_variant_cancellable, hyper_region_index, peers,
    used_digits_variant, variant_peers,
};

const ALL_DIGITS: u16 = 0b11_1111_1110;
const MAX_SEARCH_NODES: usize = 100_000;
pub const RATED_CLASSIC_GENERATOR_VERSION: u16 = 4;
pub const RATED_VARIANT_GENERATOR_VERSION: u16 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ClassicDifficulty {
    Easy,
    Medium,
    Hard,
    Expert,
    Master,
    Extreme,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Technique {
    NakedSingle,
    HiddenSingle,
    LockedCandidate,
    NakedPair,
    HiddenPair,
    NakedTriple,
    HiddenTriple,
    XWing,
    XYWing,
    SimpleColoring,
    Swordfish,
    BoundedSearch,
}

impl std::str::FromStr for ClassicDifficulty {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "easy" => Ok(Self::Easy),
            "medium" => Ok(Self::Medium),
            "hard" => Ok(Self::Hard),
            "expert" => Ok(Self::Expert),
            "master" => Ok(Self::Master),
            "extreme" => Ok(Self::Extreme),
            _ => Err(()),
        }
    }
}

impl ClassicDifficulty {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Easy => "easy",
            Self::Medium => "medium",
            Self::Hard => "hard",
            Self::Expert => "expert",
            Self::Master => "master",
            Self::Extreme => "extreme",
        }
    }
}

impl Technique {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NakedSingle => "naked_single",
            Self::HiddenSingle => "hidden_single",
            Self::LockedCandidate => "locked_candidate",
            Self::NakedPair => "naked_pair",
            Self::HiddenPair => "hidden_pair",
            Self::NakedTriple => "naked_triple",
            Self::HiddenTriple => "hidden_triple",
            Self::XWing => "x_wing",
            Self::XYWing => "xy_wing",
            Self::SimpleColoring => "simple_coloring",
            Self::Swordfish => "swordfish",
            Self::BoundedSearch => "bounded_search",
        }
    }

    pub fn weight(self) -> u32 {
        match self {
            Self::NakedSingle => 10,
            Self::HiddenSingle => 12,
            Self::LockedCandidate => 30,
            Self::NakedPair => 40,
            Self::HiddenPair => 45,
            Self::NakedTriple => 55,
            Self::HiddenTriple => 60,
            Self::XWing => 80,
            Self::XYWing => 100,
            Self::SimpleColoring => 110,
            Self::Swordfish => 130,
            Self::BoundedSearch => 200,
        }
    }

    fn difficulty(self) -> ClassicDifficulty {
        match self {
            Self::NakedSingle | Self::HiddenSingle => ClassicDifficulty::Easy,
            Self::LockedCandidate | Self::NakedPair | Self::HiddenPair => ClassicDifficulty::Medium,
            Self::NakedTriple | Self::HiddenTriple | Self::XWing => ClassicDifficulty::Hard,
            Self::XYWing | Self::SimpleColoring => ClassicDifficulty::Expert,
            Self::Swordfish => ClassicDifficulty::Master,
            Self::BoundedSearch => ClassicDifficulty::Extreme,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogicRating {
    pub difficulty: ClassicDifficulty,
    pub highest_technique: Technique,
    pub score: u32,
    pub steps: u16,
    pub solved_without_search: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RatingError {
    InvalidGrid(GridError),
    Contradiction,
    SearchLimitExceeded { node_limit: usize },
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RatedPuzzle {
    pub puzzle: Puzzle,
    pub rating: LogicRating,
    pub attempts: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RatedGenerationError {
    InvalidAttemptLimit,
    Generation(GenerationError),
    AttemptsExhausted {
        difficulty: ClassicDifficulty,
        attempts: u16,
    },
    Rating(RatingError),
}

pub(super) struct SolverState {
    pub(super) grid: Grid,
    pub(super) candidates: [u16; CELL_COUNT],
    variant: SudokuVariant,
}

impl SolverState {
    pub(super) fn new(grid: &Grid) -> Result<Self, RatingError> {
        Self::new_variant(grid, SudokuVariant::Classic)
    }

    pub(super) fn new_variant(grid: &Grid, variant: SudokuVariant) -> Result<Self, RatingError> {
        grid.validate_variant(variant)
            .map_err(RatingError::InvalidGrid)?;
        let mut state = Self {
            grid: *grid,
            candidates: [0; CELL_COUNT],
            variant,
        };
        for index in 0..CELL_COUNT {
            if state.grid.cells()[index] == 0 {
                state.candidates[index] =
                    ALL_DIGITS & !used_digits_variant(&state.grid, index, variant);
                if state.candidates[index] == 0 {
                    return Err(RatingError::Contradiction);
                }
            }
        }
        Ok(state)
    }

    pub(super) fn assign(&mut self, index: usize, digit: u8) -> Result<(), RatingError> {
        let bit = 1 << digit;
        if self.grid.cells()[index] != 0 || self.candidates[index] & bit == 0 {
            return Err(RatingError::Contradiction);
        }

        self.grid.cells_mut()[index] = digit;
        self.candidates[index] = 0;
        let peer_indices = if self.variant == SudokuVariant::Classic {
            peers(index).collect::<Vec<_>>()
        } else {
            variant_peers(index, self.variant)
        };
        for peer in peer_indices {
            self.candidates[peer] &= !bit;
            if self.grid.cells()[peer] == 0 && self.candidates[peer] == 0 {
                return Err(RatingError::Contradiction);
            }
        }
        Ok(())
    }

    pub(super) fn eliminate(&mut self, index: usize, digits: u16) -> Result<bool, RatingError> {
        if self.grid.cells()[index] != 0 {
            return Ok(false);
        }
        let remaining = self.candidates[index] & !digits;
        if remaining == self.candidates[index] {
            return Ok(false);
        }
        if remaining == 0 {
            return Err(RatingError::Contradiction);
        }
        self.candidates[index] = remaining;
        Ok(true)
    }

    pub(super) fn is_solved(&self) -> bool {
        self.grid.is_complete_solution_variant(self.variant)
    }
}

pub fn rate_classic(grid: &Grid) -> Result<LogicRating, RatingError> {
    rate_variant_inner(grid, SudokuVariant::Classic, None, false)
}

pub fn rate_variant(grid: &Grid, variant: SudokuVariant) -> Result<LogicRating, RatingError> {
    rate_variant_inner(grid, variant, None, false)
}

/// Rates a puzzle already certified to have exactly one solution by the generator.
/// When logical techniques stall, uniqueness plus the known solution means the
/// puzzle is solvable; repeating bounded search here only duplicates validation.
fn rate_classic_known_unique(grid: &Grid) -> Result<LogicRating, RatingError> {
    rate_variant_inner(grid, SudokuVariant::Classic, None, true)
}

fn rate_classic_known_unique_cancellable(
    grid: &Grid,
    cancellation: &CancellationToken,
) -> Result<LogicRating, RatingError> {
    rate_variant_inner(grid, SudokuVariant::Classic, Some(cancellation), true)
}

pub fn rate_classic_cancellable(
    grid: &Grid,
    cancellation: &CancellationToken,
) -> Result<LogicRating, RatingError> {
    rate_variant_inner(grid, SudokuVariant::Classic, Some(cancellation), false)
}

fn rate_variant_inner(
    grid: &Grid,
    variant: SudokuVariant,
    cancellation: Option<&CancellationToken>,
    known_unique: bool,
) -> Result<LogicRating, RatingError> {
    let mut state = SolverState::new_variant(grid, variant)?;
    let mut highest_technique = Technique::NakedSingle;
    let mut score = 0;
    let mut steps = 0_u16;

    while !state.is_solved() {
        if cancellation.is_some_and(CancellationToken::is_cancelled) {
            return Err(RatingError::Cancelled);
        }
        let deduction = next_logical_deduction(&mut state)?;
        let technique = if let Some(technique) = deduction {
            technique
        } else if known_unique {
            Technique::BoundedSearch
        } else {
            let mut search_grid = state.grid;
            let mut searched_nodes = 0;
            let mut max_depth = 0;
            match find_solution(
                &mut search_grid,
                variant,
                0,
                &mut max_depth,
                &mut searched_nodes,
                cancellation,
            ) {
                SearchResult::Solved => Technique::BoundedSearch,
                SearchResult::NoSolution => return Err(RatingError::Contradiction),
                SearchResult::LimitExceeded => {
                    return Err(RatingError::SearchLimitExceeded {
                        node_limit: MAX_SEARCH_NODES,
                    });
                }
                SearchResult::Cancelled => return Err(RatingError::Cancelled),
            }
        };

        highest_technique = highest_technique.max(technique);
        score += technique.weight();
        steps = steps.saturating_add(1);
        if technique == Technique::BoundedSearch {
            break;
        }
    }

    Ok(LogicRating {
        difficulty: highest_technique.difficulty(),
        highest_technique,
        score,
        steps,
        solved_without_search: highest_technique != Technique::BoundedSearch,
    })
}

pub fn generate_classic_at_difficulty(
    seed: u64,
    difficulty: ClassicDifficulty,
    max_attempts: u16,
) -> Result<RatedPuzzle, RatedGenerationError> {
    generate_classic_at_difficulty_inner(seed, difficulty, max_attempts, None, None)
}

/// Generate a unique seeded Sudoku X/Hyper puzzle and keep only candidates
/// whose logic rating matches the requested six-level Classic scale.
pub fn generate_variant_at_difficulty(
    seed: u64,
    difficulty: ClassicDifficulty,
    variant: SudokuVariant,
    max_attempts: u16,
) -> Result<RatedPuzzle, RatedGenerationError> {
    generate_variant_at_difficulty_inner(seed, difficulty, variant, max_attempts, None, None)
}

pub fn generate_variant_at_difficulty_cancellable(
    seed: u64,
    difficulty: ClassicDifficulty,
    variant: SudokuVariant,
    max_attempts: u16,
    cancellation: &CancellationToken,
) -> Result<RatedPuzzle, RatedGenerationError> {
    generate_variant_at_difficulty_inner(
        seed,
        difficulty,
        variant,
        max_attempts,
        Some(cancellation),
        None,
    )
}

pub fn generate_variant_at_difficulty_with_exclusions(
    seed: u64,
    difficulty: ClassicDifficulty,
    variant: SudokuVariant,
    max_attempts: u16,
    cancellation: &CancellationToken,
    excluded_fingerprints: &HashSet<u64>,
) -> Result<RatedPuzzle, RatedGenerationError> {
    generate_variant_at_difficulty_inner(
        seed,
        difficulty,
        variant,
        max_attempts,
        Some(cancellation),
        Some(excluded_fingerprints),
    )
}

fn variant_fingerprint_tag(variant: SudokuVariant) -> u64 {
    match variant {
        SudokuVariant::Classic => 0,
        SudokuVariant::X => 0x5355_444f_4b55_5801,
        SudokuVariant::Hyper => 0x5355_444f_4859_5001,
    }
}

fn generate_variant_at_difficulty_inner(
    seed: u64,
    difficulty: ClassicDifficulty,
    variant: SudokuVariant,
    max_attempts: u16,
    cancellation: Option<&CancellationToken>,
    excluded_fingerprints: Option<&HashSet<u64>>,
) -> Result<RatedPuzzle, RatedGenerationError> {
    if variant == SudokuVariant::Classic {
        return generate_classic_at_difficulty_inner(
            seed,
            difficulty,
            max_attempts,
            cancellation,
            excluded_fingerprints,
        );
    }
    if max_attempts == 0 {
        return Err(RatedGenerationError::InvalidAttemptLimit);
    }
    let clue_targets: &[usize] = match difficulty {
        ClassicDifficulty::Easy => &[40, 38, 35, 32],
        ClassicDifficulty::Medium => &[24, 27, 30, 33],
        ClassicDifficulty::Hard => &[24, 27, 30],
        ClassicDifficulty::Expert => &[24, 27, 30],
        ClassicDifficulty::Master => &[24, 27, 30],
        ClassicDifficulty::Extreme => &[21, 24, 27, 17],
    };
    let tag = variant_fingerprint_tag(variant);

    'attempts: for attempt in 0..max_attempts {
        if cancellation.is_some_and(CancellationToken::is_cancelled) {
            return Err(RatedGenerationError::Rating(RatingError::Cancelled));
        }
        let candidate_seed = seed.wrapping_add(u64::from(attempt));
        let target_clues = clue_targets[(candidate_seed % clue_targets.len() as u64) as usize];
        let generated = match cancellation {
            Some(token) => {
                generate_unique_variant_cancellable(candidate_seed, target_clues, variant, token)
            }
            None => generate_unique_variant(candidate_seed, target_clues, variant),
        };
        let mut puzzle = match generated {
            Ok(puzzle) => puzzle,
            Err(GenerationError::InvalidClueTarget { .. }) => {
                return Err(RatedGenerationError::Generation(
                    GenerationError::InvalidClueTarget {
                        target: target_clues,
                    },
                ));
            }
            Err(GenerationError::TargetNotReached { .. } | GenerationError::NoSolutionFound) => {
                continue;
            }
            Err(error @ GenerationError::Cancelled) => {
                return Err(RatedGenerationError::Generation(error));
            }
        };
        puzzle.generator_version = RATED_VARIANT_GENERATOR_VERSION;
        let mut rating = match rate_variant_inner(&puzzle.puzzle, variant, cancellation, true) {
            Ok(rating) => rating,
            Err(RatingError::SearchLimitExceeded { .. }) => continue,
            Err(error) => return Err(RatedGenerationError::Rating(error)),
        };

        if rating.difficulty > difficulty {
            let mut positions: Vec<usize> = (0..CELL_COUNT)
                .filter(|&index| puzzle.puzzle.cells()[index] == 0)
                .collect();
            positions.shuffle(&mut ChaCha8Rng::seed_from_u64(
                candidate_seed.rotate_left(17),
            ));

            for index in positions {
                if cancellation.is_some_and(CancellationToken::is_cancelled) {
                    return Err(RatedGenerationError::Rating(RatingError::Cancelled));
                }
                let previous_rating = rating.clone();
                puzzle.puzzle.cells_mut()[index] = puzzle.solution.cells()[index];
                rating = match rate_variant_inner(&puzzle.puzzle, variant, cancellation, true) {
                    Ok(rating) => rating,
                    Err(RatingError::SearchLimitExceeded { .. }) => continue 'attempts,
                    Err(error) => return Err(RatedGenerationError::Rating(error)),
                };
                if rating.difficulty <= difficulty {
                    if rating.difficulty == difficulty {
                        break;
                    }
                    puzzle.puzzle.cells_mut()[index] = 0;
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
                    return Err(RatedGenerationError::Rating(RatingError::Cancelled));
                }
                let given = puzzle.puzzle.cells()[index];
                puzzle.puzzle.cells_mut()[index] = 0;
                let solution_count = match cancellation {
                    Some(token) => {
                        count_solutions_variant_cancellable(&puzzle.puzzle, 2, variant, token)
                    }
                    None => Ok(count_solutions_variant(&puzzle.puzzle, 2, variant)),
                }
                .map_err(|error| {
                    if error == GenerationError::Cancelled {
                        RatedGenerationError::Rating(RatingError::Cancelled)
                    } else {
                        RatedGenerationError::Generation(error)
                    }
                })?;
                if solution_count != 1 {
                    puzzle.puzzle.cells_mut()[index] = given;
                    continue;
                }

                rating = match rate_variant_inner(&puzzle.puzzle, variant, cancellation, true) {
                    Ok(rating) => rating,
                    Err(RatingError::SearchLimitExceeded { .. }) => {
                        puzzle.puzzle.cells_mut()[index] = given;
                        continue 'attempts;
                    }
                    Err(error) => return Err(RatedGenerationError::Rating(error)),
                };
                if rating.difficulty == difficulty {
                    break;
                }
                if rating.difficulty > difficulty {
                    puzzle.puzzle.cells_mut()[index] = given;
                    continue;
                }
            }
        }

        if rating.difficulty == difficulty {
            // Keep fingerprints distinct across the two variants for local
            // deduplication, even when their clue layouts happen to match.
            let candidate_fingerprint = fingerprint(&puzzle.puzzle) ^ tag;
            if excluded_fingerprints.is_some_and(|set| set.contains(&candidate_fingerprint)) {
                continue;
            }
            puzzle.fingerprint = candidate_fingerprint;
            return Ok(RatedPuzzle {
                puzzle,
                rating,
                attempts: attempt + 1,
            });
        }
    }
    Err(RatedGenerationError::AttemptsExhausted {
        difficulty,
        attempts: max_attempts,
    })
}

pub fn generate_classic_at_difficulty_cancellable(
    seed: u64,
    difficulty: ClassicDifficulty,
    max_attempts: u16,
    cancellation: &CancellationToken,
) -> Result<RatedPuzzle, RatedGenerationError> {
    generate_classic_at_difficulty_inner(seed, difficulty, max_attempts, Some(cancellation), None)
}

pub fn generate_classic_at_difficulty_with_exclusions(
    seed: u64,
    difficulty: ClassicDifficulty,
    max_attempts: u16,
    cancellation: &CancellationToken,
    excluded_fingerprints: &HashSet<u64>,
) -> Result<RatedPuzzle, RatedGenerationError> {
    generate_classic_at_difficulty_inner(
        seed,
        difficulty,
        max_attempts,
        Some(cancellation),
        Some(excluded_fingerprints),
    )
}

fn generate_classic_at_difficulty_inner(
    seed: u64,
    difficulty: ClassicDifficulty,
    max_attempts: u16,
    cancellation: Option<&CancellationToken>,
    excluded_fingerprints: Option<&HashSet<u64>>,
) -> Result<RatedPuzzle, RatedGenerationError> {
    if max_attempts == 0 {
        return Err(RatedGenerationError::InvalidAttemptLimit);
    }

    'attempts: for attempt in 0..max_attempts {
        if cancellation.is_some_and(CancellationToken::is_cancelled) {
            return Err(RatedGenerationError::Rating(RatingError::Cancelled));
        }
        let candidate_seed = seed.wrapping_add(u64::from(attempt));
        let clue_targets: &[usize] = match difficulty {
            ClassicDifficulty::Easy => &[40, 38, 35, 32],
            ClassicDifficulty::Medium => &[21, 24, 27, 30],
            ClassicDifficulty::Hard => &[24, 27, 30],
            ClassicDifficulty::Expert => &[27, 30, 24],
            ClassicDifficulty::Master => &[30, 27, 35],
            ClassicDifficulty::Extreme => &[24, 27, 30, 21, 17],
        };
        let target_clues = clue_targets[(candidate_seed % clue_targets.len() as u64) as usize];
        let mut puzzle = match generate_candidate(candidate_seed, target_clues, cancellation) {
            Ok(puzzle) => puzzle,
            Err(GenerationError::InvalidClueTarget { .. }) => {
                return Err(RatedGenerationError::Generation(
                    GenerationError::InvalidClueTarget {
                        target: target_clues,
                    },
                ));
            }
            Err(GenerationError::TargetNotReached { .. } | GenerationError::NoSolutionFound) => {
                continue;
            }
            Err(error @ GenerationError::Cancelled) => {
                return Err(RatedGenerationError::Generation(error));
            }
        };
        puzzle.generator_version = RATED_CLASSIC_GENERATOR_VERSION;
        let mut rating = match rate_candidate(&puzzle.puzzle, cancellation) {
            Ok(rating) => rating,
            Err(RatingError::SearchLimitExceeded { .. }) => continue,
            Err(error) => return Err(RatedGenerationError::Rating(error)),
        };

        if rating.difficulty > difficulty {
            let mut positions: Vec<usize> = (0..CELL_COUNT)
                .filter(|&index| puzzle.puzzle.cells()[index] == 0)
                .collect();
            positions.shuffle(&mut ChaCha8Rng::seed_from_u64(
                candidate_seed.rotate_left(17),
            ));

            for index in positions {
                if cancellation.is_some_and(CancellationToken::is_cancelled) {
                    return Err(RatedGenerationError::Rating(RatingError::Cancelled));
                }
                let previous_rating = rating.clone();
                puzzle.puzzle.cells_mut()[index] = puzzle.solution.cells()[index];
                rating = match rate_candidate(&puzzle.puzzle, cancellation) {
                    Ok(rating) => rating,
                    Err(RatingError::SearchLimitExceeded { .. }) => continue 'attempts,
                    Err(error) => return Err(RatedGenerationError::Rating(error)),
                };
                if rating.difficulty <= difficulty {
                    if rating.difficulty == difficulty {
                        break;
                    }
                    puzzle.puzzle.cells_mut()[index] = 0;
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
                    return Err(RatedGenerationError::Rating(RatingError::Cancelled));
                }
                let given = puzzle.puzzle.cells()[index];
                puzzle.puzzle.cells_mut()[index] = 0;
                let solution_count = match cancellation {
                    Some(cancellation) => {
                        count_solutions_cancellable(&puzzle.puzzle, 2, cancellation)
                    }
                    None => Ok(count_solutions(&puzzle.puzzle, 2)),
                }
                .map_err(|error| {
                    if error == GenerationError::Cancelled {
                        RatedGenerationError::Rating(RatingError::Cancelled)
                    } else {
                        RatedGenerationError::Generation(error)
                    }
                })?;
                if solution_count != 1 {
                    puzzle.puzzle.cells_mut()[index] = given;
                    continue;
                }

                rating = match rate_candidate(&puzzle.puzzle, cancellation) {
                    Ok(rating) => rating,
                    Err(RatingError::SearchLimitExceeded { .. }) => {
                        puzzle.puzzle.cells_mut()[index] = given;
                        continue 'attempts;
                    }
                    Err(error) => return Err(RatedGenerationError::Rating(error)),
                };
                if rating.difficulty == difficulty {
                    break;
                }
                if rating.difficulty > difficulty {
                    puzzle.puzzle.cells_mut()[index] = given;
                    continue;
                }
            }
        }

        if rating.difficulty == difficulty {
            let candidate_fingerprint = fingerprint(&puzzle.puzzle);
            if excluded_fingerprints.is_some_and(|set| set.contains(&candidate_fingerprint)) {
                continue;
            }
            puzzle.fingerprint = candidate_fingerprint;
            return Ok(RatedPuzzle {
                puzzle,
                rating,
                attempts: attempt + 1,
            });
        }
    }

    Err(RatedGenerationError::AttemptsExhausted {
        difficulty,
        attempts: max_attempts,
    })
}

fn generate_candidate(
    seed: u64,
    target_clues: usize,
    cancellation: Option<&CancellationToken>,
) -> Result<Puzzle, GenerationError> {
    match cancellation {
        Some(cancellation) => {
            super::sudoku::generate_unique_cancellable(seed, target_clues, cancellation)
        }
        None => generate_unique(seed, target_clues),
    }
}

fn rate_candidate(
    grid: &Grid,
    cancellation: Option<&CancellationToken>,
) -> Result<LogicRating, RatingError> {
    match cancellation {
        Some(cancellation) => rate_classic_known_unique_cancellable(grid, cancellation),
        None => rate_classic_known_unique(grid),
    }
}

pub(super) fn next_logical_deduction(
    state: &mut SolverState,
) -> Result<Option<Technique>, RatingError> {
    for index in 0..CELL_COUNT {
        if state.grid.cells()[index] == 0 && state.candidates[index].count_ones() == 1 {
            state.assign(index, state.candidates[index].trailing_zeros() as u8)?;
            return Ok(Some(Technique::NakedSingle));
        }
    }

    if let Some((index, digit)) = find_hidden_single(state) {
        state.assign(index, digit)?;
        return Ok(Some(Technique::HiddenSingle));
    }

    if apply_locked_candidates(state)? {
        return Ok(Some(Technique::LockedCandidate));
    }
    if apply_naked_subsets(state, 2)? {
        return Ok(Some(Technique::NakedPair));
    }
    if apply_hidden_subsets(state, 2)? {
        return Ok(Some(Technique::HiddenPair));
    }
    if apply_naked_subsets(state, 3)? {
        return Ok(Some(Technique::NakedTriple));
    }
    if apply_hidden_subsets(state, 3)? {
        return Ok(Some(Technique::HiddenTriple));
    }
    if apply_fish(state, 2)? {
        return Ok(Some(Technique::XWing));
    }
    if apply_xy_wing(state)? {
        return Ok(Some(Technique::XYWing));
    }
    if apply_simple_coloring(state)? {
        return Ok(Some(Technique::SimpleColoring));
    }
    if apply_fish(state, 3)? {
        return Ok(Some(Technique::Swordfish));
    }
    Ok(None)
}

fn find_hidden_single(state: &SolverState) -> Option<(usize, u8)> {
    for unit in units_for_variant(state.variant) {
        for digit in 1..=9 {
            let bit = 1 << digit;
            let mut locations = unit
                .iter()
                .copied()
                .filter(|&index| state.candidates[index] & bit != 0);
            let Some(index) = locations.next() else {
                continue;
            };
            if locations.next().is_none() {
                return Some((index, digit));
            }
        }
    }
    None
}

fn apply_locked_candidates(state: &mut SolverState) -> Result<bool, RatingError> {
    for box_row in 0..3 {
        for box_column in 0..3 {
            let box_cells = box_unit(box_row, box_column);
            for digit in 1..=9 {
                let bit = 1 << digit;
                let locations: Vec<usize> = box_cells
                    .iter()
                    .copied()
                    .filter(|&index| state.candidates[index] & bit != 0)
                    .collect();
                if locations.len() < 2 {
                    continue;
                }

                let row = locations[0] / 9;
                if locations.iter().all(|index| index / 9 == row) {
                    for column in 0..9 {
                        let index = row * 9 + column;
                        if !box_cells.contains(&index) && state.eliminate(index, bit)? {
                            return Ok(true);
                        }
                    }
                }

                let column = locations[0] % 9;
                if locations.iter().all(|index| index % 9 == column) {
                    for other_row in 0..9 {
                        let index = other_row * 9 + column;
                        if !box_cells.contains(&index) && state.eliminate(index, bit)? {
                            return Ok(true);
                        }
                    }
                }
            }
        }
    }

    for line in 0..9 {
        for digit in 1..=9 {
            let bit = 1 << digit;
            let row_locations: Vec<usize> = (0..9)
                .map(|column| line * 9 + column)
                .filter(|&index| state.candidates[index] & bit != 0)
                .collect();
            if let Some(locked_box) = common_box(&row_locations) {
                for row_offset in 0..3 {
                    for column_offset in 0..3 {
                        let index =
                            (locked_box.0 * 3 + row_offset) * 9 + locked_box.1 * 3 + column_offset;
                        if index / 9 != line && state.eliminate(index, bit)? {
                            return Ok(true);
                        }
                    }
                }
            }

            let column_locations: Vec<usize> = (0..9)
                .map(|row| row * 9 + line)
                .filter(|&index| state.candidates[index] & bit != 0)
                .collect();
            if let Some(locked_box) = common_box(&column_locations) {
                for row_offset in 0..3 {
                    for column_offset in 0..3 {
                        let index =
                            (locked_box.0 * 3 + row_offset) * 9 + locked_box.1 * 3 + column_offset;
                        if index % 9 != line && state.eliminate(index, bit)? {
                            return Ok(true);
                        }
                    }
                }
            }
        }
    }

    if state.variant != SudokuVariant::Classic {
        let extras = extra_units(state.variant);
        let classics = units();
        for extra in &extras {
            for digit in 1..=9 {
                let bit = 1 << digit;
                let locations: Vec<usize> = extra
                    .iter()
                    .copied()
                    .filter(|&index| state.candidates[index] & bit != 0)
                    .collect();
                if locations.len() < 2 {
                    continue;
                }
                for classic in &classics {
                    if locations.iter().all(|index| classic.contains(index)) {
                        for &index in classic {
                            if !extra.contains(&index) && state.eliminate(index, bit)? {
                                return Ok(true);
                            }
                        }
                    }
                }
            }
        }
        for classic in &classics {
            for digit in 1..=9 {
                let bit = 1 << digit;
                let locations: Vec<usize> = classic
                    .iter()
                    .copied()
                    .filter(|&index| state.candidates[index] & bit != 0)
                    .collect();
                if locations.len() < 2 {
                    continue;
                }
                for extra in &extras {
                    if locations.iter().all(|index| extra.contains(index)) {
                        for &index in extra {
                            if !classic.contains(&index) && state.eliminate(index, bit)? {
                                return Ok(true);
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(false)
}

fn common_box(locations: &[usize]) -> Option<(usize, usize)> {
    let first = *locations.first()?;
    let box_position = (first / 27, first % 9 / 3);
    locations
        .iter()
        .all(|&index| (index / 27, index % 9 / 3) == box_position)
        .then_some(box_position)
}

fn apply_naked_subsets(state: &mut SolverState, size: usize) -> Result<bool, RatingError> {
    for unit in units_for_variant(state.variant) {
        let eligible: Vec<usize> = unit
            .iter()
            .copied()
            .filter(|&index| {
                state.grid.cells()[index] == 0
                    && state.candidates[index].count_ones() >= 2
                    && state.candidates[index].count_ones() <= size as u32
            })
            .collect();
        let mut elimination = None;
        for_each_combination(&eligible, size, &mut |cells| {
            let union: u16 = cells
                .iter()
                .fold(0, |digits, &index| digits | state.candidates[index]);
            if union.count_ones() != size as u32 {
                return false;
            }
            for index in unit {
                if !cells.contains(&index) && state.candidates[index] & union != 0 {
                    elimination = Some((index, union));
                    return true;
                }
            }
            false
        });
        if let Some((index, digits)) = elimination {
            state.eliminate(index, digits)?;
            return Ok(true);
        }
    }
    Ok(false)
}

fn apply_hidden_subsets(state: &mut SolverState, size: usize) -> Result<bool, RatingError> {
    let digits: Vec<u8> = (1..=9).collect();
    for unit in units_for_variant(state.variant) {
        let mut elimination = None;
        for_each_combination(&digits, size, &mut |selected| {
            let selected_mask: u16 = selected.iter().fold(0, |mask, &digit| mask | (1 << digit));
            let has_all_digits = selected.iter().all(|&digit| {
                unit.iter()
                    .any(|&index| state.candidates[index] & (1 << digit) != 0)
            });
            if !has_all_digits {
                return false;
            }
            let cells: Vec<usize> = unit
                .iter()
                .copied()
                .filter(|&index| state.candidates[index] & selected_mask != 0)
                .collect();
            if cells.len() != size {
                return false;
            }
            for index in cells {
                let to_remove = state.candidates[index] & !selected_mask;
                if to_remove != 0 {
                    elimination = Some((index, to_remove));
                    return true;
                }
            }
            false
        });
        if let Some((index, digits)) = elimination {
            state.eliminate(index, digits)?;
            return Ok(true);
        }
    }
    Ok(false)
}

fn apply_fish(state: &mut SolverState, size: usize) -> Result<bool, RatingError> {
    for digit in 1..=9 {
        let bit = 1 << digit;
        for transposed in [false, true] {
            let positions: Vec<(usize, u16)> = (0..9)
                .map(|base| {
                    let cover_mask = (0..9).fold(0_u16, |mask, cover| {
                        let index = if transposed {
                            cover * 9 + base
                        } else {
                            base * 9 + cover
                        };
                        if state.candidates[index] & bit != 0 {
                            mask | (1 << cover)
                        } else {
                            mask
                        }
                    });
                    (base, cover_mask)
                })
                .filter(|(_, mask)| mask.count_ones() >= 2 && mask.count_ones() <= size as u32)
                .collect();

            let mut elimination = None;
            for_each_combination(&positions, size, &mut |bases| {
                let cover_mask: u16 = bases.iter().fold(0, |mask, &(_, covers)| mask | covers);
                if cover_mask.count_ones() != size as u32 {
                    return false;
                }
                for cover in 0..9 {
                    if cover_mask & (1 << cover) == 0 {
                        continue;
                    }
                    for base in 0..9 {
                        if bases.iter().any(|&(selected, _)| selected == base) {
                            continue;
                        }
                        let index = if transposed {
                            cover * 9 + base
                        } else {
                            base * 9 + cover
                        };
                        if state.candidates[index] & bit != 0 {
                            elimination = Some(index);
                            return true;
                        }
                    }
                }
                false
            });
            if let Some(index) = elimination {
                state.eliminate(index, bit)?;
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn apply_xy_wing(state: &mut SolverState) -> Result<bool, RatingError> {
    for pivot in 0..CELL_COUNT {
        let pivot_mask = state.candidates[pivot];
        if pivot_mask.count_ones() != 2 {
            continue;
        }
        let pivot_peers: Vec<usize> = if state.variant == SudokuVariant::Classic {
            peers(pivot).collect()
        } else {
            variant_peers(pivot, state.variant)
        };
        for &first in &pivot_peers {
            let first_mask = state.candidates[first];
            if first_mask.count_ones() != 2 || first_mask & pivot_mask == 0 {
                continue;
            }
            let shared_first = first_mask & pivot_mask;
            let wing_digit = first_mask & !shared_first;
            if wing_digit.count_ones() != 1 {
                continue;
            }
            for &second in &pivot_peers {
                if second == first {
                    continue;
                }
                let second_mask = state.candidates[second];
                if second_mask.count_ones() != 2
                    || second_mask & pivot_mask == 0
                    || second_mask & shared_first != 0
                {
                    continue;
                }
                let shared_second = second_mask & pivot_mask;
                let other_wing_digit = second_mask & !shared_second;
                if other_wing_digit != wing_digit || shared_first == shared_second {
                    continue;
                }

                for index in 0..CELL_COUNT {
                    if index != pivot
                        && index != first
                        && index != second
                        && state.candidates[index] & wing_digit != 0
                        && sees_variant(index, first, state.variant)
                        && sees_variant(index, second, state.variant)
                        && state.eliminate(index, wing_digit)?
                    {
                        return Ok(true);
                    }
                }
            }
        }
    }
    Ok(false)
}

fn apply_simple_coloring(state: &mut SolverState) -> Result<bool, RatingError> {
    for digit in 1..=9 {
        let bit = 1 << digit;
        let mut links = vec![Vec::new(); CELL_COUNT];
        for unit in units_for_variant(state.variant) {
            let locations: Vec<usize> = unit
                .iter()
                .copied()
                .filter(|&index| state.candidates[index] & bit != 0)
                .collect();
            if locations.len() == 2 {
                links[locations[0]].push(locations[1]);
                links[locations[1]].push(locations[0]);
            }
        }

        let mut colors = [0_u8; CELL_COUNT];
        for start in 0..CELL_COUNT {
            if state.candidates[start] & bit == 0 || colors[start] != 0 || links[start].is_empty() {
                continue;
            }
            colors[start] = 1;
            let mut component = vec![start];
            let mut cursor = 0;
            while cursor < component.len() {
                let index = component[cursor];
                cursor += 1;
                let next_color = 3 - colors[index];
                for &linked in &links[index] {
                    if colors[linked] == 0 {
                        colors[linked] = next_color;
                        component.push(linked);
                    }
                }
            }

            for color in [1, 2] {
                let has_conflict = component.iter().enumerate().any(|(position, &index)| {
                    colors[index] == color
                        && component
                            .iter()
                            .skip(position + 1)
                            .any(|&other| {
                                colors[other] == color && sees_variant(index, other, state.variant)
                            })
                });
                if has_conflict {
                    for &index in &component {
                        if colors[index] == color && state.eliminate(index, bit)? {
                            return Ok(true);
                        }
                    }
                }
            }

            for index in 0..CELL_COUNT {
                if state.candidates[index] & bit == 0 || colors[index] != 0 {
                    continue;
                }
                let sees_first = component
                    .iter()
                    .any(|&colored| {
                        colors[colored] == 1 && sees_variant(index, colored, state.variant)
                    });
                let sees_second = component
                    .iter()
                    .any(|&colored| {
                        colors[colored] == 2 && sees_variant(index, colored, state.variant)
                    });
                if sees_first && sees_second && state.eliminate(index, bit)? {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

fn sees_variant(first: usize, second: usize, variant: SudokuVariant) -> bool {
    if first == second {
        return false;
    }
    let r1 = first / 9;
    let c1 = first % 9;
    let r2 = second / 9;
    let c2 = second % 9;
    if r1 == r2 || c1 == c2 || (r1 / 3 == r2 / 3 && c1 / 3 == c2 / 3) {
        return true;
    }
    match variant {
        SudokuVariant::Classic => false,
        SudokuVariant::X => {
            (r1 == c1 && r2 == c2) || (r1 + c1 == 8 && r2 + c2 == 8)
        }
        SudokuVariant::Hyper => {
            hyper_region_index(r1, c1)
                .is_some_and(|region| hyper_region_index(r2, c2) == Some(region))
        }
    }
}

fn units_for_variant(variant: SudokuVariant) -> Vec<[usize; 9]> {
    let mut all = units();
    all.extend(extra_units(variant));
    all
}

fn units() -> Vec<[usize; 9]> {
    let rows = (0..9).map(|row| std::array::from_fn(|column| row * 9 + column));
    let columns = (0..9).map(|column| std::array::from_fn(|row| row * 9 + column));
    let boxes =
        (0..3).flat_map(|box_row| (0..3).map(move |box_column| box_unit(box_row, box_column)));
    rows.chain(columns).chain(boxes).collect()
}

fn box_unit(box_row: usize, box_column: usize) -> [usize; 9] {
    std::array::from_fn(|offset| (box_row * 3 + offset / 3) * 9 + box_column * 3 + offset % 3)
}

fn for_each_combination<T: Copy>(
    values: &[T],
    size: usize,
    callback: &mut impl FnMut(&[T]) -> bool,
) -> bool {
    fn visit<T: Copy>(
        values: &[T],
        size: usize,
        start: usize,
        selected: &mut Vec<T>,
        callback: &mut impl FnMut(&[T]) -> bool,
    ) -> bool {
        if selected.len() == size {
            return callback(selected);
        }
        let remaining = size - selected.len();
        if values.len().saturating_sub(start) < remaining {
            return false;
        }
        for index in start..=values.len() - remaining {
            selected.push(values[index]);
            if visit(values, size, index + 1, selected, callback) {
                return true;
            }
            selected.pop();
        }
        false
    }

    if size == 0 || size > values.len() {
        return false;
    }
    visit(values, size, 0, &mut Vec::with_capacity(size), callback)
}

enum SearchResult {
    Solved,
    NoSolution,
    LimitExceeded,
    Cancelled,
}

fn find_solution(
    grid: &mut Grid,
    variant: SudokuVariant,
    depth: usize,
    max_depth: &mut usize,
    nodes: &mut usize,
    cancellation: Option<&CancellationToken>,
) -> SearchResult {
    if cancellation.is_some_and(CancellationToken::is_cancelled) {
        return SearchResult::Cancelled;
    }
    *nodes += 1;
    if *nodes > MAX_SEARCH_NODES {
        return SearchResult::LimitExceeded;
    }
    let Some((index, candidates)) = best_empty_cell_variant(grid, variant) else {
        *max_depth = (*max_depth).max(depth);
        return SearchResult::Solved;
    };
    if candidates == 0 {
        return SearchResult::NoSolution;
    }

    for digit in 1..=9 {
        let bit = 1 << digit;
        if candidates & bit == 0 {
            continue;
        }
        grid.cells_mut()[index] = digit;
        match find_solution(grid, variant, depth + 1, max_depth, nodes, cancellation) {
            SearchResult::Solved => return SearchResult::Solved,
            SearchResult::LimitExceeded | SearchResult::Cancelled => {
                grid.cells_mut()[index] = 0;
                return if cancellation.is_some_and(CancellationToken::is_cancelled) {
                    SearchResult::Cancelled
                } else {
                    SearchResult::LimitExceeded
                };
            }
            SearchResult::NoSolution => grid.cells_mut()[index] = 0,
        }
    }
    SearchResult::NoSolution
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::sudoku::count_solutions;

    const EASY_SAMPLE: &str =
        "400006578670040123130078600351762890002409000007080206000590007010000960003007400";
    const MEDIUM_SAMPLE: &str =
        "400900070000002004002106000000000030080400007090008600020003100000080000000009500";
    const HARD_SAMPLE: &str =
        "005820004007010005060000010370000600900000007400380000000400020009100000080060009";
    const EXPERT_SAMPLE: &str =
        "000031069009680004000000000000046050304000200500200400070160000108005003002090001";
    const MASTER_SAMPLE: &str =
        "003000027008009004102030000904080000007002400826700019200400000000890006009021800";
    const EXTREME_SAMPLE: &str =
        "030001000000500070400090005009080300004007000002900600283010000075048000000000010";

    fn parse_grid(digits: &str) -> Grid {
        let cells = digits
            .bytes()
            .map(|digit| digit - b'0')
            .collect::<Vec<_>>()
            .try_into()
            .expect("fixture must have 81 cells");
        Grid::from_cells(cells).expect("fixture must be a valid partial grid")
    }

    #[test]
    fn sample_puzzles_are_unique_and_match_all_six_classic_difficulties() {
        let samples = [
            (EASY_SAMPLE, ClassicDifficulty::Easy, Technique::NakedSingle),
            (
                MEDIUM_SAMPLE,
                ClassicDifficulty::Medium,
                Technique::NakedPair,
            ),
            (HARD_SAMPLE, ClassicDifficulty::Hard, Technique::XWing),
            (
                EXPERT_SAMPLE,
                ClassicDifficulty::Expert,
                Technique::SimpleColoring,
            ),
            (
                MASTER_SAMPLE,
                ClassicDifficulty::Master,
                Technique::Swordfish,
            ),
            (
                EXTREME_SAMPLE,
                ClassicDifficulty::Extreme,
                Technique::BoundedSearch,
            ),
        ];

        for (digits, expected_difficulty, expected_technique) in samples {
            let puzzle = parse_grid(digits);
            assert_eq!(count_solutions(&puzzle, 2), 1);
            let rating = rate_classic(&puzzle).expect("sample puzzle should be rateable");
            assert_eq!(rating.difficulty, expected_difficulty, "{digits}");
            assert_eq!(rating.highest_technique, expected_technique, "{digits}");
            assert!(rating.steps > 0);
            assert_eq!(
                rating.solved_without_search,
                expected_technique != Technique::BoundedSearch
            );
        }
    }

    #[test]
    fn rated_generator_produces_unique_samples_for_all_six_levels() {
        let samples = [
            (1, ClassicDifficulty::Easy),
            (2, ClassicDifficulty::Medium),
            (87, ClassicDifficulty::Hard),
            (4, ClassicDifficulty::Expert),
            (287, ClassicDifficulty::Master),
            (12, ClassicDifficulty::Extreme),
        ];

        for (seed, difficulty) in samples {
            let generated = generate_classic_at_difficulty(seed, difficulty, 1)
                .expect("seed fixture should produce its expected Classic level");
            assert_eq!(generated.rating.difficulty, difficulty);
            assert_eq!(count_solutions(&generated.puzzle.puzzle, 2), 1);
            assert!(
                generated
                    .puzzle
                    .puzzle
                    .cells()
                    .iter()
                    .zip(generated.puzzle.solution.cells())
                    .all(|(&given, &answer)| given == 0 || given == answer)
            );
            let regenerated = generate_classic_at_difficulty(generated.puzzle.seed, difficulty, 1)
                .expect("reported seed should reproduce its rated puzzle");
            assert_eq!(generated.puzzle, regenerated.puzzle);
            assert_eq!(generated.rating, regenerated.rating);
        }
    }

    #[test]
    fn variant_rated_generator_produces_unique_puzzles_with_variant_rules() {
        for variant in [SudokuVariant::X, SudokuVariant::Hyper] {
            for difficulty in [
                ClassicDifficulty::Easy,
                ClassicDifficulty::Medium,
                ClassicDifficulty::Hard,
                ClassicDifficulty::Expert,
                ClassicDifficulty::Master,
                ClassicDifficulty::Extreme,
            ] {
                let generated =
                    generate_variant_at_difficulty(10, difficulty, variant, 1_000)
                        .unwrap_or_else(|err| {
                            panic!("{variant:?} {difficulty:?} should generate: {err:?}")
                        });
                assert_eq!(generated.rating.difficulty, difficulty);
                assert!(generated.puzzle.solution.is_complete_solution_variant(variant));
                assert_eq!(
                    count_solutions_variant(&generated.puzzle.puzzle, 2, variant),
                    1
                );
                let excluded = HashSet::from([generated.puzzle.fingerprint]);
                let dedup = generate_variant_at_difficulty_with_exclusions(
                    10,
                    difficulty,
                    variant,
                    1_000,
                    &CancellationToken::default(),
                    &excluded,
                )
                .expect("deduplicated variant puzzle should find a distinct candidate");
                assert_ne!(dedup.puzzle.fingerprint, generated.puzzle.fingerprint);
            }
        }
    }
}
