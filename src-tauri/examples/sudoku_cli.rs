use std::io::{self, Write};
use std::time::Instant;

use my_sudoku_lib::domain::classic_rating::{
    ClassicDifficulty, generate_classic_at_difficulty,
};

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() < 2 || args.len() > 3 || args[0] != "play" {
        eprintln!("Usage: cargo run --manifest-path src-tauri/Cargo.toml --example sudoku_cli -- play <easy|medium|hard|expert|master|extreme> [seed]");
        std::process::exit(2);
    }

    let difficulty = match args[1].parse::<ClassicDifficulty>() {
        Ok(value) => value,
        Err(()) => {
            eprintln!("Unknown difficulty: {}", args[1]);
            std::process::exit(2);
        }
    };
    let seed = args.get(2).map_or(Ok(1), |raw| raw.parse::<u64>());
    let seed = match seed {
        Ok(value) => value,
        Err(_) => {
            eprintln!("Seed must be an unsigned integer.");
            std::process::exit(2);
        }
    };

    let started = Instant::now();
    let generated = match generate_classic_at_difficulty(seed, difficulty, 1_000) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("Puzzle generation failed: {error:?}");
            std::process::exit(1);
        }
    };
    let generation_ms = started.elapsed().as_millis();
    let puzzle = generated.puzzle.puzzle.cells();
    let solution = generated.puzzle.solution.cells();
    let mut entries = *puzzle;
    let mut undo = Vec::<[u8; 81]>::new();
    let mut redo = Vec::<[u8; 81]>::new();

    println!("Generated {:?} in {generation_ms}ms (seed={}, attempts={}, technique={:?}).", difficulty, generated.puzzle.seed, generated.attempts, generated.rating.highest_technique);
    println!("Commands: set <row 1-9> <col 1-9> <digit 1-9>, erase <row> <col>, hint, check, undo, redo, quit");
    print_board(puzzle, &entries);

    let stdin = io::stdin();
    loop {
        print!("sudoku> ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        if stdin.read_line(&mut line).is_err() || line.is_empty() {
            break;
        }
        let words = line.split_whitespace().collect::<Vec<_>>();
        match words.as_slice() {
            ["quit"] | ["q"] => break,
            ["show"] => print_board(puzzle, &entries),
            ["set", row, column, digit] => {
                let parsed = (row.parse::<usize>(), column.parse::<usize>(), digit.parse::<u8>());
                if let (Ok(row), Ok(column), Ok(digit)) = parsed {
                    if (1..=9).contains(&row) && (1..=9).contains(&column) && (1..=9).contains(&digit) {
                        let index = (row - 1) * 9 + column - 1;
                        if puzzle[index] != 0 {
                            println!("That clue is locked.");
                        } else {
                            undo.push(entries);
                            redo.clear();
                            entries[index] = digit;
                            println!(if digit == solution[index] { "Correct entry." } else { "Incorrect entry." });
                            print_board(puzzle, &entries);
                        }
                    } else {
                        println!("Row/column must be 1-9 and digit must be 1-9.");
                    }
                } else {
                    print_help();
                }
            }
            ["erase", row, column] => match (row.parse::<usize>(), column.parse::<usize>()) {
                (Ok(row), Ok(column)) if (1..=9).contains(&row) && (1..=9).contains(&column) => {
                    let index = (row - 1) * 9 + column - 1;
                    if puzzle[index] != 0 { println!("That clue is locked."); }
                    else { undo.push(entries); redo.clear(); entries[index] = 0; print_board(puzzle, &entries); }
                }
                _ => print_help(),
            },
            ["hint"] => {
                if let Some(index) = entries.iter().enumerate().find_map(|(i, value)| (*value == 0).then_some(i)) {
                    undo.push(entries);
                    redo.clear();
                    entries[index] = solution[index];
                    println!("Hint: row {}, column {} = {}", index / 9 + 1, index % 9 + 1, solution[index]);
                    print_board(puzzle, &entries);
                } else { println!("Board is already full."); }
            }
            ["check"] => {
                let wrong = entries.iter().zip(solution).filter(|(entry, answer)| **entry != 0 && **entry != *answer).count();
                let empty = entries.iter().filter(|&&value| value == 0).count();
                if wrong == 0 && empty == 0 { println!("Solved!"); }
                else { println!("{empty} empty cell(s), {wrong} incorrect entry/entries."); }
            }
            ["undo"] => if let Some(previous) = undo.pop() { redo.push(entries); entries = previous; print_board(puzzle, &entries); } else { println!("Nothing to undo."); },
            ["redo"] => if let Some(next) = redo.pop() { undo.push(entries); entries = next; print_board(puzzle, &entries); } else { println!("Nothing to redo."); },
            _ => print_help(),
        }
    }
}

fn print_board(puzzle: &[u8; 81], entries: &[u8; 81]) {
    for row in 0..9 {
        if row > 0 && row % 3 == 0 { println!("------+-------+------"); }
        for column in 0..9 {
            if column > 0 && column % 3 == 0 { print!("| "); }
            let index = row * 9 + column;
            let value = if puzzle[index] != 0 { puzzle[index] } else { entries[index] };
            print!("{}{}", if value == 0 { ".".to_owned() } else { value.to_string() }, if column % 3 == 2 { "  " } else { " " });
        }
        println!();
    }
}

fn print_help() {
    println!("Commands: set <row> <col> <digit>, erase <row> <col>, hint, check, undo, redo, show, quit");
}
