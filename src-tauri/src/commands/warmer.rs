use std::collections::{HashSet, VecDeque};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use rand::Rng;
use serde::Deserialize;
use tauri::{AppHandle, Manager, State};

use crate::commands::classic::{
    generate_rated_classic_dto, generate_rated_classic_with_exclusions_dto,
};
use crate::commands::daily::build_daily_snapshot;
use crate::commands::error::IpcErrorDto;
use crate::commands::killer::generate_killer_rated_unique_dto;
use crate::domain::cancellation::CancellationToken;
use crate::domain::classic_rating::{ClassicDifficulty, RATED_CLASSIC_GENERATOR_VERSION};
use crate::domain::daily_seed::is_valid_iso_date;
use crate::domain::killer::{KILLER_RATED_GENERATOR_VERSION, KillerDifficulty};
use crate::storage::{FINGERPRINT_RETENTION_LIMIT, GameStore};

const CLASSIC_WARM_MAX_ATTEMPTS: u16 = 1_000;
const KILLER_WARM_MAX_ATTEMPTS: u16 = 200;
const SEEDED_CACHE_LIMIT: usize = 40;

pub(crate) fn classic_random_cache_key(difficulty: &str) -> String {
    format!("classic:{difficulty}")
}

pub(crate) fn classic_seeded_cache_key(difficulty: &str, seed: u64) -> String {
    format!("classic-seeded:{difficulty}:{seed}")
}

pub(crate) fn killer_random_cache_key(difficulty: &str) -> String {
    format!("killer:{difficulty}")
}

pub(crate) fn daily_cache_key(date_iso: &str) -> String {
    format!("daily:{date_iso}")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum WarmJob {
    DailyToday {
        date_iso: String,
    },
    ClassicRandom {
        difficulty: ClassicDifficulty,
    },
    KillerRandom {
        difficulty: KillerDifficulty,
    },
    ClassicSeeded {
        difficulty: ClassicDifficulty,
        seed: u64,
    },
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeededWarmTarget {
    difficulty: String,
    seed: String,
}

#[derive(Default)]
pub struct PuzzleWarmCoordinator {
    active_foreground: AtomicUsize,
    active_background_cancel: Mutex<Option<CancellationToken>>,
    queue: Mutex<VecDeque<WarmJob>>,
    worker_running: AtomicBool,
}

pub struct ForegroundGuard<'a> {
    coordinator: &'a PuzzleWarmCoordinator,
}

impl Drop for ForegroundGuard<'_> {
    fn drop(&mut self) {
        self.coordinator
            .active_foreground
            .fetch_sub(1, Ordering::Release);
    }
}

impl PuzzleWarmCoordinator {
    pub fn begin_foreground(&self) -> ForegroundGuard<'_> {
        self.active_foreground.fetch_add(1, Ordering::AcqRel);
        if let Ok(guard) = self.active_background_cancel.lock()
            && let Some(token) = guard.as_ref()
        {
            token.cancel();
        }
        ForegroundGuard { coordinator: self }
    }

    pub(crate) fn enqueue(&self, app_handle: AppHandle, jobs: Vec<WarmJob>) {
        if jobs.is_empty() {
            return;
        }
        if let Ok(mut queue) = self.queue.lock() {
            for job in jobs {
                if !queue.contains(&job) {
                    queue.push_back(job);
                }
            }
        } else {
            return;
        }

        if self
            .worker_running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            tauri::async_runtime::spawn_blocking(move || run_warm_worker(app_handle));
        }
    }

    fn pop_next_job(&self) -> Option<WarmJob> {
        self.queue.lock().ok()?.pop_front()
    }

    fn requeue_front(&self, job: WarmJob) {
        if let Ok(mut queue) = self.queue.lock()
            && !queue.contains(&job)
        {
            queue.push_front(job);
        }
    }

    fn set_active_cancel(&self, token: Option<CancellationToken>) {
        if let Ok(mut guard) = self.active_background_cancel.lock() {
            *guard = token;
        }
    }

    fn has_foreground_work(&self) -> bool {
        self.active_foreground.load(Ordering::Acquire) > 0
    }
}

fn run_warm_worker(app_handle: AppHandle) {
    let coordinator = app_handle.state::<PuzzleWarmCoordinator>();
    let store = app_handle.state::<GameStore>();

    loop {
        while coordinator.has_foreground_work() {
            std::thread::sleep(Duration::from_millis(120));
        }

        let Some(job) = coordinator.pop_next_job() else {
            coordinator.worker_running.store(false, Ordering::Release);
            let has_more = coordinator
                .queue
                .lock()
                .map(|queue| !queue.is_empty())
                .unwrap_or(false);
            if has_more
                && coordinator
                    .worker_running
                    .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
            {
                continue;
            }
            break;
        };

        let token = CancellationToken::default();
        coordinator.set_active_cancel(Some(token.clone()));
        let was_cancelled = process_warm_job(&store, &job, &token);
        coordinator.set_active_cancel(None);

        if was_cancelled || token.is_cancelled() {
            coordinator.requeue_front(job);
        }
    }
}

fn process_warm_job(store: &GameStore, job: &WarmJob, token: &CancellationToken) -> bool {
    match job {
        WarmJob::DailyToday { date_iso } => {
            let Ok(already_saved) = store.has_daily_snapshot(date_iso) else {
                return false;
            };
            if already_saved {
                return false;
            }
            let key = daily_cache_key(date_iso);
            if store
                .has_pregenerated_puzzle(&key, RATED_CLASSIC_GENERATOR_VERSION)
                .unwrap_or(true)
            {
                return false;
            }
            match build_daily_snapshot(date_iso, token) {
                Ok(snapshot) => {
                    if let Ok(payload) = serde_json::to_string(&snapshot) {
                        let _ = store.push_pregenerated_puzzle(
                            &key,
                            RATED_CLASSIC_GENERATOR_VERSION,
                            &snapshot.fingerprint,
                            &payload,
                            1,
                        );
                    }
                    false
                }
                Err(error) => error.code == crate::commands::error::IpcErrorCode::Cancelled,
            }
        }
        WarmJob::ClassicRandom { difficulty } => {
            let key = classic_random_cache_key(difficulty.as_str());
            if store
                .has_pregenerated_puzzle(&key, RATED_CLASSIC_GENERATOR_VERSION)
                .unwrap_or(true)
            {
                return false;
            }
            let excluded = store
                .recent_fingerprints("classic", difficulty.as_str(), FINGERPRINT_RETENTION_LIMIT)
                .unwrap_or_default();
            let seed = rand::rng().random::<u64>();
            match generate_rated_classic_with_exclusions_dto(
                seed,
                *difficulty,
                CLASSIC_WARM_MAX_ATTEMPTS,
                token,
                &excluded,
            ) {
                Ok(dto) => {
                    if let Ok(payload) = serde_json::to_string(&dto) {
                        let _ = store.push_pregenerated_puzzle(
                            &key,
                            RATED_CLASSIC_GENERATOR_VERSION,
                            dto.fingerprint_str(),
                            &payload,
                            1,
                        );
                    }
                    false
                }
                Err(error) => error.code == crate::commands::error::IpcErrorCode::Cancelled,
            }
        }
        WarmJob::KillerRandom { difficulty } => {
            let key = killer_random_cache_key(difficulty.as_str());
            if store
                .has_pregenerated_puzzle(&key, KILLER_RATED_GENERATOR_VERSION)
                .unwrap_or(true)
            {
                return false;
            }
            let excluded = store
                .recent_fingerprints("killer", difficulty.as_str(), FINGERPRINT_RETENTION_LIMIT)
                .unwrap_or_default();
            let seed = rand::rng().random::<u64>();
            match generate_killer_rated_unique_dto(
                seed.to_string(),
                difficulty.as_str().to_owned(),
                KILLER_WARM_MAX_ATTEMPTS,
                token,
                &excluded,
            ) {
                Ok(dto) => {
                    if let Ok(payload) = serde_json::to_string(&dto) {
                        let _ = store.push_pregenerated_puzzle(
                            &key,
                            KILLER_RATED_GENERATOR_VERSION,
                            dto.fingerprint_str(),
                            &payload,
                            1,
                        );
                    }
                    false
                }
                Err(error) => error.code == crate::commands::error::IpcErrorCode::Cancelled,
            }
        }
        WarmJob::ClassicSeeded { difficulty, seed } => {
            let key = classic_seeded_cache_key(difficulty.as_str(), *seed);
            if store
                .has_pregenerated_puzzle(&key, RATED_CLASSIC_GENERATOR_VERSION)
                .unwrap_or(true)
            {
                return false;
            }
            let _ = HashSet::<u64>::new();
            match generate_rated_classic_dto(
                seed.to_string(),
                difficulty.as_str().to_owned(),
                CLASSIC_WARM_MAX_ATTEMPTS,
                token,
            ) {
                Ok(dto) => {
                    if let Ok(payload) = serde_json::to_string(&dto) {
                        let _ = store.push_pregenerated_puzzle(
                            &key,
                            RATED_CLASSIC_GENERATOR_VERSION,
                            dto.fingerprint_str(),
                            &payload,
                            1,
                        );
                        let _ =
                            store.trim_pregenerated_prefix("classic-seeded:", SEEDED_CACHE_LIMIT);
                    }
                    false
                }
                Err(error) => error.code == crate::commands::error::IpcErrorCode::Cancelled,
            }
        }
    }
}

#[tauri::command]
pub fn warm_puzzle_caches(
    today_iso: String,
    app_handle: AppHandle,
    coordinator: State<'_, PuzzleWarmCoordinator>,
) -> Result<(), IpcErrorDto> {
    let mut jobs = Vec::new();
    if is_valid_iso_date(&today_iso) {
        jobs.push(WarmJob::DailyToday {
            date_iso: today_iso,
        });
    }
    for difficulty in [
        ClassicDifficulty::Easy,
        ClassicDifficulty::Medium,
        ClassicDifficulty::Expert,
        ClassicDifficulty::Extreme,
        ClassicDifficulty::Hard,
        ClassicDifficulty::Master,
    ] {
        jobs.push(WarmJob::ClassicRandom { difficulty });
    }
    for difficulty in [
        KillerDifficulty::Easy,
        KillerDifficulty::Medium,
        KillerDifficulty::Hard,
        KillerDifficulty::Expert,
    ] {
        jobs.push(WarmJob::KillerRandom { difficulty });
    }

    coordinator.enqueue(app_handle, jobs);
    Ok(())
}

#[tauri::command]
pub fn warm_seeded_classic_puzzles(
    targets: Vec<SeededWarmTarget>,
    app_handle: AppHandle,
    coordinator: State<'_, PuzzleWarmCoordinator>,
) -> Result<(), IpcErrorDto> {
    let mut jobs = Vec::new();
    for target in targets.into_iter().take(6) {
        let Ok(difficulty) = target.difficulty.parse::<ClassicDifficulty>() else {
            continue;
        };
        let Ok(seed) = target.seed.parse::<u64>() else {
            continue;
        };
        jobs.push(WarmJob::ClassicSeeded { difficulty, seed });
    }
    coordinator.enqueue(app_handle, jobs);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_warm_job_populates_classic_killer_daily_and_seeded_caches() {
        let store = GameStore::in_memory().expect("store should initialize");
        let token = CancellationToken::default();

        assert!(!process_warm_job(
            &store,
            &WarmJob::ClassicRandom {
                difficulty: ClassicDifficulty::Easy
            },
            &token
        ));
        assert!(
            store
                .has_pregenerated_puzzle(
                    &classic_random_cache_key("easy"),
                    RATED_CLASSIC_GENERATOR_VERSION
                )
                .unwrap()
        );

        assert!(!process_warm_job(
            &store,
            &WarmJob::KillerRandom {
                difficulty: KillerDifficulty::Easy
            },
            &token
        ));
        assert!(
            store
                .has_pregenerated_puzzle(
                    &killer_random_cache_key("easy"),
                    KILLER_RATED_GENERATOR_VERSION
                )
                .unwrap()
        );

        assert!(!process_warm_job(
            &store,
            &WarmJob::DailyToday {
                date_iso: "2026-12-14".to_owned()
            },
            &token
        ));
        assert!(
            store
                .has_pregenerated_puzzle(
                    &daily_cache_key("2026-12-14"),
                    RATED_CLASSIC_GENERATOR_VERSION
                )
                .unwrap()
        );
        // Warming today's daily must not mark it as opened/in-progress yet.
        assert!(!store.has_daily_snapshot("2026-12-14").unwrap());

        assert!(!process_warm_job(
            &store,
            &WarmJob::ClassicSeeded {
                difficulty: ClassicDifficulty::Easy,
                seed: 42
            },
            &token
        ));
        assert!(
            store
                .peek_pregenerated_puzzle(
                    &classic_seeded_cache_key("easy", 42),
                    RATED_CLASSIC_GENERATOR_VERSION
                )
                .unwrap()
                .is_some()
        );
    }
}
