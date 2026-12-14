use std::collections::HashMap;
use std::sync::Mutex;

use crate::domain::cancellation::CancellationToken;

pub mod classic;
pub mod daily;
pub mod error;
pub mod killer;
pub mod storage;
pub mod warmer;

use error::IpcErrorDto;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistryError {
    InvalidRequestId,
    DuplicateRequestId,
    LockUnavailable,
}

#[derive(Default)]
pub struct GenerationRegistry {
    active: Mutex<HashMap<String, CancellationToken>>,
}

impl GenerationRegistry {
    pub fn begin(&self, request_id: &str) -> Result<CancellationToken, RegistryError> {
        if request_id.is_empty() || request_id.len() > 128 {
            return Err(RegistryError::InvalidRequestId);
        }
        let mut active = self
            .active
            .lock()
            .map_err(|_| RegistryError::LockUnavailable)?;
        if active.contains_key(request_id) {
            return Err(RegistryError::DuplicateRequestId);
        }
        let token = CancellationToken::default();
        active.insert(request_id.to_owned(), token.clone());
        Ok(token)
    }

    pub fn finish(&self, request_id: &str) -> Result<(), RegistryError> {
        self.active
            .lock()
            .map_err(|_| RegistryError::LockUnavailable)?
            .remove(request_id);
        Ok(())
    }

    pub fn cancel(&self, request_id: &str) -> Result<bool, RegistryError> {
        let active = self
            .active
            .lock()
            .map_err(|_| RegistryError::LockUnavailable)?;
        let Some(token) = active.get(request_id) else {
            return Ok(false);
        };
        token.cancel();
        Ok(true)
    }
}

#[tauri::command]
pub fn cancel_generation(
    request_id: String,
    registry: tauri::State<'_, GenerationRegistry>,
) -> Result<bool, IpcErrorDto> {
    registry.cancel(&request_id).map_err(IpcErrorDto::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_cancels_only_an_active_generation() {
        let registry = GenerationRegistry::default();
        let token = registry.begin("request-1").expect("request should start");
        assert!(
            registry
                .cancel("request-1")
                .expect("cancel should be handled")
        );
        assert!(token.is_cancelled());
        assert!(
            !registry
                .cancel("missing")
                .expect("missing request is not active")
        );
        registry.finish("request-1").expect("request should finish");
        assert!(registry.begin("").is_err());
    }
}
