use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Format file tidak didukung: {0}. Format yang didukung: MP3, WAV, OGG, FLAC, M4A.")]
    UnsupportedFormat(String),

    #[error("Path file tidak valid atau tidak diizinkan: {0}")]
    InvalidPath(String),

    #[error("Gagal membaca/mendekode file audio: {0}")]
    DecodeFailed(String),

    #[error("Kesalahan I/O: {0}")]
    Io(#[from] std::io::Error),

    #[error("Kesalahan format data JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Kesalahan perangkat audio: {0}")]
    AudioDevice(String),

    #[error("Konflik shortcut: {accelerator} sudah digunakan oleh \"{owner}\".")]
    HotkeyConflict { accelerator: String, owner: String },

    #[error("Gagal mendaftarkan shortcut global \"{accelerator}\": {reason}")]
    HotkeyRegistration { accelerator: String, reason: String },

    #[error("Data tidak ditemukan: {0}")]
    NotFound(String),

    #[error("Validasi gagal: {0}")]
    Validation(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
