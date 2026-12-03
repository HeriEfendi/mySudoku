use serde::Serialize;

use crate::commands::RegistryError;
use crate::domain::classic_game::BoardValidationError;
use crate::domain::classic_rating::{ClassicDifficulty, RatedGenerationError, RatingError};
use crate::domain::daily_seed::{DailyGenerationError, DailySeedError};
use crate::domain::killer::{
    KillerDifficulty, KillerGenerationError, KillerRatingError, KillerSolveError,
};
use crate::domain::sudoku::GenerationError;
use crate::storage::StoreError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(
    test,
    ts(
        export,
        rename_all = "SCREAMING_SNAKE_CASE",
        export_to = "../../src/shared/api/"
    )
)]
pub enum IpcErrorCode {
    InvalidInput,
    InvalidSeed,
    InvalidDifficulty,
    InvalidClueTarget,
    InvalidAttemptLimit,
    InvalidRequestId,
    DuplicateRequestId,
    AttemptsExhausted,
    Cancelled,
    GenerationFailed,
    StorageUnsupportedSchema,
    StorageCorruptData,
    StorageFailed,
    Internal,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    test,
    ts(export, rename_all = "camelCase", export_to = "../../src/shared/api/")
)]
pub struct IpcErrorDto {
    pub code: IpcErrorCode,
    pub message: String,
    pub retryable: bool,
    pub details: Option<String>,
}

impl IpcErrorDto {
    pub fn new(code: IpcErrorCode, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code,
            message: message.into(),
            retryable,
            details: None,
        }
    }

    pub fn with_details(
        code: IpcErrorCode,
        message: impl Into<String>,
        retryable: bool,
        details: impl Into<String>,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            retryable,
            details: Some(details.into()),
        }
    }

    pub fn invalid_seed() -> Self {
        Self::new(
            IpcErrorCode::InvalidSeed,
            "Seed harus berupa bilangan bulat 64-bit non-negatif.",
            false,
        )
    }

    pub fn invalid_difficulty(mode: &str) -> Self {
        Self::new(
            IpcErrorCode::InvalidDifficulty,
            format!("Tingkat kesulitan {mode} tidak dikenal."),
            false,
        )
    }

    pub fn internal(context: &str, details: impl std::fmt::Display) -> Self {
        Self::with_details(
            IpcErrorCode::Internal,
            "Terjadi gangguan internal saat memproses permintaan.",
            true,
            format!("{context}: {details}"),
        )
    }
}

fn classic_difficulty_label(difficulty: ClassicDifficulty) -> &'static str {
    match difficulty {
        ClassicDifficulty::Easy => "Mudah",
        ClassicDifficulty::Medium => "Sedang",
        ClassicDifficulty::Hard => "Sulit",
        ClassicDifficulty::Expert => "Ahli",
        ClassicDifficulty::Master => "Master",
        ClassicDifficulty::Extreme => "Ekstrem",
    }
}

fn killer_difficulty_label(difficulty: KillerDifficulty) -> &'static str {
    match difficulty {
        KillerDifficulty::Easy => "Mudah",
        KillerDifficulty::Medium => "Sedang",
        KillerDifficulty::Hard => "Sulit",
        KillerDifficulty::Expert => "Ahli",
    }
}

impl From<RegistryError> for IpcErrorDto {
    fn from(error: RegistryError) -> Self {
        match error {
            RegistryError::InvalidRequestId => Self::new(
                IpcErrorCode::InvalidRequestId,
                "ID permintaan generasi tidak valid.",
                false,
            ),
            RegistryError::DuplicateRequestId => Self::new(
                IpcErrorCode::DuplicateRequestId,
                "Permintaan generasi dengan ID yang sama masih berjalan.",
                false,
            ),
            RegistryError::LockUnavailable => Self::new(
                IpcErrorCode::Internal,
                "Status antrean generasi sedang tidak tersedia.",
                true,
            ),
        }
    }
}

impl From<GenerationError> for IpcErrorDto {
    fn from(error: GenerationError) -> Self {
        match error {
            GenerationError::InvalidClueTarget { target } => Self::new(
                IpcErrorCode::InvalidClueTarget,
                format!("Jumlah petunjuk {target} berada di luar rentang 17–81."),
                false,
            ),
            GenerationError::TargetNotReached { target, actual } => Self::new(
                IpcErrorCode::GenerationFailed,
                format!("Target {target} petunjuk tidak tercapai; hasil memiliki {actual}."),
                true,
            ),
            GenerationError::NoSolutionFound => Self::new(
                IpcErrorCode::GenerationFailed,
                "Generator tidak menemukan solusi valid.",
                true,
            ),
            GenerationError::Cancelled => {
                Self::new(IpcErrorCode::Cancelled, "Generasi puzzle dibatalkan.", true)
            }
        }
    }
}

impl From<RatedGenerationError> for IpcErrorDto {
    fn from(error: RatedGenerationError) -> Self {
        match error {
            RatedGenerationError::InvalidAttemptLimit => Self::new(
                IpcErrorCode::InvalidAttemptLimit,
                "Batas percobaan harus lebih besar dari nol.",
                false,
            ),
            RatedGenerationError::Generation(GenerationError::Cancelled)
            | RatedGenerationError::Rating(RatingError::Cancelled) => {
                Self::new(IpcErrorCode::Cancelled, "Generasi puzzle dibatalkan.", true)
            }
            RatedGenerationError::Generation(error) => error.into(),
            RatedGenerationError::AttemptsExhausted {
                difficulty,
                attempts,
            } => Self::new(
                IpcErrorCode::AttemptsExhausted,
                format!(
                    "Tingkat Classic {} belum tercapai setelah {attempts} percobaan. Coba lagi dengan seed atau batas percobaan berbeda.",
                    classic_difficulty_label(difficulty)
                ),
                true,
            ),
            RatedGenerationError::Rating(RatingError::SearchLimitExceeded { node_limit }) => {
                Self::with_details(
                    IpcErrorCode::GenerationFailed,
                    "Penilaian puzzle Classic melampaui batas pencarian solver.",
                    true,
                    format!("node_limit={node_limit}"),
                )
            }
            RatedGenerationError::Rating(error) => Self::with_details(
                IpcErrorCode::GenerationFailed,
                "Kandidat puzzle Classic gagal dinilai dengan aman.",
                true,
                format!("{error:?}"),
            ),
        }
    }
}

impl From<KillerGenerationError> for IpcErrorDto {
    fn from(error: KillerGenerationError) -> Self {
        match error {
            KillerGenerationError::Cancelled
            | KillerGenerationError::ClassicGeneration(GenerationError::Cancelled)
            | KillerGenerationError::Solver(KillerSolveError::Cancelled) => {
                Self::new(IpcErrorCode::Cancelled, "Generasi puzzle dibatalkan.", true)
            }
            KillerGenerationError::ClassicGeneration(error) => error.into(),
            other => Self::with_details(
                IpcErrorCode::GenerationFailed,
                "Generator Killer gagal membentuk kandang dengan solusi unik.",
                true,
                format!("{other:?}"),
            ),
        }
    }
}

impl From<KillerRatingError> for IpcErrorDto {
    fn from(error: KillerRatingError) -> Self {
        match error {
            KillerRatingError::InvalidAttemptLimit => Self::new(
                IpcErrorCode::InvalidAttemptLimit,
                "Batas percobaan harus lebih besar dari nol.",
                false,
            ),
            KillerRatingError::Cancelled
            | KillerRatingError::Generation(KillerGenerationError::Cancelled)
            | KillerRatingError::InvalidPuzzle(KillerSolveError::Cancelled)
            | KillerRatingError::InvalidGrid(RatingError::Cancelled) => {
                Self::new(IpcErrorCode::Cancelled, "Generasi puzzle dibatalkan.", true)
            }
            KillerRatingError::AttemptsExhausted {
                difficulty,
                attempts,
            } => Self::new(
                IpcErrorCode::AttemptsExhausted,
                format!(
                    "Tingkat Killer {} belum tercapai setelah {attempts} percobaan. Coba lagi dengan seed atau batas percobaan berbeda.",
                    killer_difficulty_label(difficulty)
                ),
                true,
            ),
            KillerRatingError::Generation(error) => error.into(),
            other => Self::with_details(
                IpcErrorCode::GenerationFailed,
                "Kandidat puzzle Killer gagal divalidasi oleh solver.",
                true,
                format!("{other:?}"),
            ),
        }
    }
}

impl From<DailySeedError> for IpcErrorDto {
    fn from(error: DailySeedError) -> Self {
        match error {
            DailySeedError::InvalidDate => Self::new(
                IpcErrorCode::InvalidInput,
                "Tanggal harian harus memakai format YYYY-MM-DD yang valid.",
                false,
            ),
            DailySeedError::DateBeforeRelease => Self::new(
                IpcErrorCode::InvalidInput,
                "Tanggal berada sebelum hari rilis pertama Daily Challenge.",
                false,
            ),
            DailySeedError::FutureDate => Self::new(
                IpcErrorCode::InvalidInput,
                "Tanggal mendatang belum tersedia untuk dimainkan.",
                false,
            ),
            DailySeedError::InvalidMode => Self::new(
                IpcErrorCode::InvalidInput,
                "Mode permainan untuk seed harian tidak dikenal.",
                false,
            ),
            DailySeedError::InvalidGeneratorVersion => Self::new(
                IpcErrorCode::InvalidInput,
                "Versi generator untuk seed harian tidak valid.",
                false,
            ),
        }
    }
}

impl From<DailyGenerationError> for IpcErrorDto {
    fn from(error: DailyGenerationError) -> Self {
        match error {
            DailyGenerationError::Seed(err) => err.into(),
            DailyGenerationError::Generation(err) => err.into(),
        }
    }
}

impl From<StoreError> for IpcErrorDto {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::UnsupportedSchemaVersion(version) => Self::with_details(
                IpcErrorCode::StorageUnsupportedSchema,
                format!(
                    "Versi basis data lokal ({version}) tidak didukung oleh aplikasi ini. Hapus data lokal atau perbarui aplikasi untuk melanjutkan."
                ),
                false,
                format!("schema_version={version}"),
            ),
            StoreError::Serialization(err) => Self::with_details(
                IpcErrorCode::StorageCorruptData,
                "Data permainan tersimpan rusak dan tidak dapat dibaca. Mulai ulang atau hapus data permainan yang rusak.",
                false,
                err.to_string(),
            ),
            StoreError::InvalidSnapshot(reason) => Self::with_details(
                IpcErrorCode::StorageCorruptData,
                "Snapshot permainan lokal tidak valid atau rusak. Mulai ulang atau hapus data permainan yang rusak.",
                false,
                reason,
            ),
            StoreError::InvalidInput(reason) => Self::new(
                IpcErrorCode::InvalidInput,
                format!("Input penyimpanan tidak valid: {reason}."),
                false,
            ),
            StoreError::Sql(err) => Self::with_details(
                IpcErrorCode::StorageFailed,
                "Gagal mengakses penyimpanan SQLite lokal pada perangkat.",
                true,
                err.to_string(),
            ),
            StoreError::PoisonedLock => Self::new(
                IpcErrorCode::StorageFailed,
                "Koneksi penyimpanan lokal sedang tidak tersedia.",
                true,
            ),
        }
    }
}

impl From<BoardValidationError> for IpcErrorDto {
    fn from(error: BoardValidationError) -> Self {
        match error {
            BoardValidationError::NoEmptyCellAvailable => Self::new(
                IpcErrorCode::InvalidInput,
                "Tidak ada sel kosong yang tersedia untuk petunjuk.",
                false,
            ),
            BoardValidationError::LockedCellModified { index } => Self::with_details(
                IpcErrorCode::InvalidInput,
                "Sel angka awal terkunci tidak dapat diubah.",
                false,
                format!("cell_index={index}"),
            ),
            other => Self::with_details(
                IpcErrorCode::InvalidInput,
                "Keadaan papan Classic tidak valid untuk diproses.",
                false,
                format!("{other:?}"),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ts_rs::TS;

    #[test]
    fn maps_domain_and_storage_errors_to_typed_ipc_codes() {
        let exhausted = IpcErrorDto::from(RatedGenerationError::AttemptsExhausted {
            difficulty: ClassicDifficulty::Master,
            attempts: 1000,
        });
        assert_eq!(exhausted.code, IpcErrorCode::AttemptsExhausted);
        assert!(exhausted.retryable);
        assert!(exhausted.message.contains("Master"));

        let cancelled = IpcErrorDto::from(KillerRatingError::Cancelled);
        assert_eq!(cancelled.code, IpcErrorCode::Cancelled);
        assert!(cancelled.retryable);

        let schema = IpcErrorDto::from(StoreError::UnsupportedSchemaVersion(99));
        assert_eq!(schema.code, IpcErrorCode::StorageUnsupportedSchema);
        assert!(!schema.retryable);
        assert_eq!(schema.details.as_deref(), Some("schema_version=99"));

        let corrupt = IpcErrorDto::from(StoreError::InvalidSnapshot("bad shape"));
        assert_eq!(corrupt.code, IpcErrorCode::StorageCorruptData);
        assert!(!corrupt.retryable);

        let daily = IpcErrorDto::from(DailySeedError::InvalidDate);
        assert_eq!(daily.code, IpcErrorCode::InvalidInput);
        assert!(!daily.retryable);
    }

    #[test]
    fn exports_typescript_ipc_error_dtos() {
        IpcErrorCode::export(&ts_rs::Config::default())
            .expect("IpcErrorCode TypeScript export should succeed");
        IpcErrorDto::export(&ts_rs::Config::default())
            .expect("IpcErrorDto TypeScript export should succeed");
    }
}
