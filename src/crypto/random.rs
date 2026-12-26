use rand::{RngCore, rngs::OsRng};

use crate::error::VajraError;

use crate::token::format::SALT_LENGTH;

/// Generates a cryptographically secure random salt.
pub(super) fn generate_salt() -> Result<[u8; SALT_LENGTH], VajraError> {
    let mut salt = [0u8; SALT_LENGTH];

    OsRng
        .try_fill_bytes(&mut salt)
        .map_err(|_| VajraError::CryptographicError("Random salt generation failed".to_string()))?;

    Ok(salt)
}
