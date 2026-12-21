use super::sudoku::{CELL_COUNT, Grid, SudokuVariant, extra_units};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardEvaluation {
    pub conflicting_cells: Vec<u8>,
    pub wrong_cells: Vec<u8>,
    pub is_full: bool,
    pub is_solved: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HintMove {
    pub index: u8,
    pub digit: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardValidationError {
    InvalidLength,
    CellOutOfRange,
    InvalidPuzzle,
    InvalidSolution,
    LockedCellModified { index: usize },
    NoEmptyCellAvailable,
}

pub fn evaluate_classic_board(
    puzzle: &[u8],
    solution: &[u8],
    entries: &[u8],
) -> Result<BoardEvaluation, BoardValidationError> {
    evaluate_board(puzzle, solution, entries, SudokuVariant::Classic)
}

pub fn evaluate_variant_board(
    puzzle: &[u8],
    solution: &[u8],
    entries: &[u8],
    variant: SudokuVariant,
) -> Result<BoardEvaluation, BoardValidationError> {
    evaluate_board(puzzle, solution, entries, variant)
}

fn evaluate_board(
    puzzle: &[u8],
    solution: &[u8],
    entries: &[u8],
    variant: SudokuVariant,
) -> Result<BoardEvaluation, BoardValidationError> {
    validate_board_inputs(puzzle, solution, entries, variant)?;

    let mut conflict_flags = [false; CELL_COUNT];
    mark_unit_conflicts(entries, &mut conflict_flags, variant);
    let conflicting_cells = conflict_flags
        .iter()
        .enumerate()
        .filter_map(|(index, &has_conflict)| has_conflict.then_some(index as u8))
        .collect();

    let is_full = !entries.contains(&0);
    let is_solved = is_full && entries == solution;
    let wrong_cells = if is_full && !is_solved {
        entries
            .iter()
            .zip(solution)
            .enumerate()
            .filter_map(|(index, (&entry, &answer))| (entry != answer).then_some(index as u8))
            .collect()
    } else {
        Vec::new()
    };

    Ok(BoardEvaluation {
        conflicting_cells,
        wrong_cells,
        is_full,
        is_solved,
    })
}

pub fn select_classic_hint(
    puzzle: &[u8],
    solution: &[u8],
    entries: &[u8],
    preferred_index: Option<u8>,
) -> Result<HintMove, BoardValidationError> {
    select_variant_hint(
        puzzle,
        solution,
        entries,
        preferred_index,
        SudokuVariant::Classic,
    )
}

pub fn select_variant_hint(
    puzzle: &[u8],
    solution: &[u8],
    entries: &[u8],
    preferred_index: Option<u8>,
    variant: SudokuVariant,
) -> Result<HintMove, BoardValidationError> {
    validate_board_inputs(puzzle, solution, entries, variant)?;

    if let Some(index) = preferred_index {
        let idx = usize::from(index);
        if idx < CELL_COUNT && puzzle[idx] == 0 && entries[idx] == 0 {
            return Ok(HintMove {
                index,
                digit: solution[idx],
            });
        }
    }

    for index in 0..CELL_COUNT {
        if puzzle[index] == 0 && entries[index] == 0 {
            return Ok(HintMove {
                index: index as u8,
                digit: solution[index],
            });
        }
    }

    Err(BoardValidationError::NoEmptyCellAvailable)
}

fn validate_board_inputs(
    puzzle: &[u8],
    solution: &[u8],
    entries: &[u8],
    variant: SudokuVariant,
) -> Result<(), BoardValidationError> {
    if puzzle.len() != CELL_COUNT || solution.len() != CELL_COUNT || entries.len() != CELL_COUNT {
        return Err(BoardValidationError::InvalidLength);
    }
    if puzzle.iter().chain(entries).any(|&value| value > 9)
        || solution.iter().any(|&value| !(1..=9).contains(&value))
    {
        return Err(BoardValidationError::CellOutOfRange);
    }

    let puzzle_cells: [u8; CELL_COUNT] = puzzle
        .try_into()
        .map_err(|_| BoardValidationError::InvalidLength)?;
    let solution_cells: [u8; CELL_COUNT] = solution
        .try_into()
        .map_err(|_| BoardValidationError::InvalidLength)?;
    let puzzle_grid =
        Grid::from_cells(puzzle_cells).map_err(|_| BoardValidationError::InvalidPuzzle)?;
    let solution_grid = Grid::from_cells(solution_cells)
        .map_err(|_| BoardValidationError::InvalidSolution)?;
    if !solution_grid.cells().iter().all(|&value| value > 0)
        || solution_grid.validate_variant(variant).is_err()
    {
        return Err(BoardValidationError::InvalidSolution);
    }
    if puzzle_grid.validate_variant(variant).is_err() {
        return Err(BoardValidationError::InvalidPuzzle);
    }

    for (index, (&given, &answer)) in puzzle_grid
        .cells()
        .iter()
        .zip(solution_grid.cells())
        .enumerate()
    {
        if given != 0 && given != answer {
            return Err(BoardValidationError::InvalidPuzzle);
        }
        if given != 0 && entries[index] != given {
            return Err(BoardValidationError::LockedCellModified { index });
        }
    }

    Ok(())
}

fn mark_unit_conflicts(entries: &[u8], flags: &mut [bool; CELL_COUNT], variant: SudokuVariant) {
    for row in 0..9 {
        let unit: [usize; 9] = std::array::from_fn(|col| row * 9 + col);
        mark_conflicts_in_unit(entries, &unit, flags);
    }
    for col in 0..9 {
        let unit: [usize; 9] = std::array::from_fn(|row| row * 9 + col);
        mark_conflicts_in_unit(entries, &unit, flags);
    }
    for box_index in 0..9 {
        let base_row = (box_index / 3) * 3;
        let base_col = (box_index % 3) * 3;
        let unit: [usize; 9] =
            std::array::from_fn(|offset| (base_row + offset / 3) * 9 + base_col + (offset % 3));
        mark_conflicts_in_unit(entries, &unit, flags);
    }
    for unit in extra_units(variant) {
        mark_conflicts_in_unit(entries, &unit, flags);
    }
}

fn mark_conflicts_in_unit(entries: &[u8], unit: &[usize; 9], flags: &mut [bool; CELL_COUNT]) {
    let mut counts = [0_u8; 10];
    for &index in unit {
        let value = usize::from(entries[index]);
        if value != 0 {
            counts[value] += 1;
        }
    }
    for &index in unit {
        let value = usize::from(entries[index]);
        if value != 0 && counts[value] > 1 {
            flags[index] = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KNOWN_PUZZLE: &str =
        "530070000600195000098000060800060003400803001700020006060000280000419005000080079";
    const KNOWN_SOLUTION: &str =
        "534678912672195348198342567859761423426853791713924856961537284287419635345286179";

    fn digits(raw: &str) -> Vec<u8> {
        raw.bytes().map(|b| b - b'0').collect()
    }

    #[test]
    fn detects_conflicts_without_marking_wrong_cells_before_board_is_full() {
        let puzzle = digits(KNOWN_PUZZLE);
        let solution = digits(KNOWN_SOLUTION);
        let mut entries = puzzle.clone();
        // Cell 2 solution is 4, putting 5 conflicts with cell 0 (given 5)
        entries[2] = 5;
        // Cell 3 solution is 6, putting 2 has no conflict even though it is wrong
        entries[3] = 2;

        let eval = evaluate_classic_board(&puzzle, &solution, &entries)
            .expect("partial board should evaluate");
        assert_eq!(eval.conflicting_cells, vec![0, 2]);
        assert!(eval.wrong_cells.is_empty());
        assert!(!eval.is_full);
        assert!(!eval.is_solved);
    }

    #[test]
    fn full_board_only_completes_when_matching_solution() {
        let puzzle = digits(KNOWN_PUZZLE);
        let solution = digits(KNOWN_SOLUTION);

        let mut wrong_full = solution.clone();
        // Swap two editable cells in same row so full board is wrong
        wrong_full[2] = 6;
        wrong_full[3] = 4;

        let eval_wrong = evaluate_classic_board(&puzzle, &solution, &wrong_full)
            .expect("full wrong board should evaluate");
        assert!(eval_wrong.is_full);
        assert!(!eval_wrong.is_solved);
        assert_eq!(eval_wrong.wrong_cells, vec![2, 3]);

        let eval_solved = evaluate_classic_board(&puzzle, &solution, &solution)
            .expect("solved board should evaluate");
        assert!(eval_solved.is_full);
        assert!(eval_solved.is_solved);
        assert!(eval_solved.conflicting_cells.is_empty());
        assert!(eval_solved.wrong_cells.is_empty());
    }

    #[test]
    fn marks_variant_only_conflicts_without_rejecting_the_board() {
        use crate::domain::sudoku::{SudokuVariant, generate_unique_variant};

        for (variant, first, second) in [
            (SudokuVariant::X, 0_usize, 40_usize),
            // Cell 10 (r=1,c=1, box 0) and cell 30 (r=3,c=3, box 4) share only Hyper region 0.
            (SudokuVariant::Hyper, 10_usize, 30_usize),
        ] {
            let generated = generate_unique_variant(42, 81, variant)
                .expect("variant solution should generate");
            let solution = generated.solution.cells().to_vec();
            let puzzle = vec![0; CELL_COUNT];
            let mut entries = vec![0; CELL_COUNT];
            entries[first] = 5;
            entries[second] = 5;
            let classic_eval = evaluate_classic_board(&puzzle, &solution, &entries)
                .expect("classic evaluation should not flag variant-only conflicts");
            assert!(classic_eval.conflicting_cells.is_empty());
            let evaluation = evaluate_variant_board(&puzzle, &solution, &entries, variant)
                .expect("a conflicting but well-formed entry should be evaluated");
            assert_eq!(evaluation.conflicting_cells, vec![first as u8, second as u8]);
            assert!(!evaluation.is_full);
            assert!(!evaluation.is_solved);
        }
    }

    #[test]
    fn hint_selects_preferred_or_first_empty_editable_cell_and_rejects_full_board() {
        let puzzle = digits(KNOWN_PUZZLE);
        let solution = digits(KNOWN_SOLUTION);
        let entries = puzzle.clone();

        let preferred = select_classic_hint(&puzzle, &solution, &entries, Some(2))
            .expect("preferred empty cell should be hinted");
        assert_eq!(
            preferred,
            HintMove {
                index: 2,
                digit: solution[2]
            }
        );

        let fallback = select_classic_hint(&puzzle, &solution, &entries, Some(0))
            .expect("given preferred cell should fall back to first empty");
        assert_eq!(
            fallback,
            HintMove {
                index: 2,
                digit: solution[2]
            }
        );

        assert_eq!(
            select_classic_hint(&puzzle, &solution, &solution, None),
            Err(BoardValidationError::NoEmptyCellAvailable)
        );
    }

    #[test]
    fn variant_hint_rejects_solutions_violating_extra_units() {
        let puzzle = digits(KNOWN_PUZZLE);
        let solution = digits(KNOWN_SOLUTION);
        let entries = puzzle.clone();
        // KNOWN_SOLUTION is Classic-valid; check if it violates diagonal/hyper rules.
        let x_ok = Grid::from_cells(solution.clone().try_into().unwrap())
            .unwrap()
            .validate_variant(SudokuVariant::X)
            .is_ok();
        assert!(!x_ok);
        assert_eq!(
            select_variant_hint(&puzzle, &solution, &entries, None, SudokuVariant::X),
            Err(BoardValidationError::InvalidSolution)
        );
    }
}
