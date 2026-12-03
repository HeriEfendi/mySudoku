use std::time::{Duration, Instant};

use my_sudoku_lib::domain::classic_rating::{ClassicDifficulty, generate_classic_at_difficulty};
use my_sudoku_lib::domain::killer::{KillerDifficulty, generate_killer_at_difficulty};

fn main() {
    let samples = read_env("MY_SUDOKU_BENCH_SAMPLES", 20, 1, 100);
    let classic_attempts = read_env("MY_SUDOKU_CLASSIC_MAX_ATTEMPTS", 100, 1, u16::MAX.into());
    let killer_attempts = read_env("MY_SUDOKU_KILLER_MAX_ATTEMPTS", 1000, 1, u16::MAX.into());
    let mode = std::env::var("MY_SUDOKU_BENCH_MODE").unwrap_or_else(|_| "all".to_owned());
    if !matches!(mode.as_str(), "all" | "classic" | "killer") {
        eprintln!("MY_SUDOKU_BENCH_MODE must be all, classic, or killer.");
        std::process::exit(2);
    }

    println!(
        "os={} arch={} mode={} samples={} classic_max_attempts={} killer_max_attempts={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        mode,
        samples,
        classic_attempts,
        killer_attempts
    );
    if matches!(mode.as_str(), "all" | "classic") {
        benchmark_classic(samples, classic_attempts as u16);
    }
    if matches!(mode.as_str(), "all" | "killer") {
        benchmark_killer(samples, killer_attempts as u16);
    }
}

fn read_env(name: &str, default: usize, minimum: usize, maximum: usize) -> usize {
    match std::env::var(name) {
        Ok(value) => match value.parse::<usize>() {
            Ok(value) if (minimum..=maximum).contains(&value) => value,
            _ => {
                eprintln!("{name} must be an integer from {minimum} to {maximum}.");
                std::process::exit(2);
            }
        },
        Err(std::env::VarError::NotPresent) => default,
        Err(error) => {
            eprintln!("Could not read {name}: {error}.");
            std::process::exit(2);
        }
    }
}

fn benchmark_classic(samples: usize, max_attempts: u16) {
    let levels = [
        ClassicDifficulty::Easy,
        ClassicDifficulty::Medium,
        ClassicDifficulty::Hard,
        ClassicDifficulty::Expert,
        ClassicDifficulty::Master,
        ClassicDifficulty::Extreme,
    ];

    for difficulty in levels {
        let mut durations = Vec::new();
        let mut failures = 0;
        for sample in 0..samples {
            let seed = sample_seed(sample, max_attempts);
            let started = Instant::now();
            match generate_classic_at_difficulty(seed, difficulty, max_attempts) {
                Ok(generated) if generated.rating.difficulty == difficulty => {
                    durations.push((started.elapsed(), generated.puzzle.seed, generated.attempts));
                }
                _ => failures += 1,
            }
        }
        print_distribution(&format!("Classic {difficulty:?}"), durations, failures);
    }
}

fn benchmark_killer(samples: usize, max_attempts: u16) {
    let levels = [
        KillerDifficulty::Easy,
        KillerDifficulty::Medium,
        KillerDifficulty::Hard,
        KillerDifficulty::Expert,
    ];

    for difficulty in levels {
        let mut durations = Vec::new();
        let mut failures = 0;
        for sample in 0..samples {
            let seed = sample_seed(sample, max_attempts);
            let started = Instant::now();
            match generate_killer_at_difficulty(seed, difficulty, max_attempts) {
                Ok(generated) if generated.rating.difficulty == difficulty => {
                    durations.push((started.elapsed(), generated.puzzle.seed, generated.attempts));
                }
                _ => failures += 1,
            }
        }
        print_distribution(&format!("Killer {difficulty:?}"), durations, failures);
    }
}

fn sample_seed(sample: usize, max_attempts: u16) -> u64 {
    1 + sample as u64 * (u64::from(max_attempts) + 1)
}

fn print_distribution(name: &str, mut durations: Vec<(Duration, u64, u16)>, failures: usize) {
    durations.sort_unstable();
    if durations.is_empty() {
        println!("{name}: success=0 failure={failures} p50=n/a p95=n/a");
        return;
    }
    let values = durations
        .iter()
        .map(|(duration, _, _)| *duration)
        .collect::<Vec<_>>();
    let p50 = percentile_ms(&values, 0.50);
    let p95 = percentile_ms(&values, 0.95);
    println!(
        "{name}: success={} failure={} p50={p50:.2}ms p95={p95:.2}ms samples={:?}",
        durations.len(),
        failures,
        durations
            .iter()
            .map(|(_, seed, attempts)| (*seed, *attempts))
            .collect::<Vec<_>>()
    );
}

fn percentile_ms(durations: &[Duration], percentile: f64) -> f64 {
    let index = ((durations.len() as f64 * percentile).ceil() as usize)
        .saturating_sub(1)
        .min(durations.len() - 1);
    durations[index].as_secs_f64() * 1000.0
}
