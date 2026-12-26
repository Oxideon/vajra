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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_salt_has_correct_length() {
        let salt = generate_salt().unwrap();

        assert_eq!(salt.len(), 16);
    }

    #[test]
    fn generated_salts_are_different() {
        let salt1 = generate_salt().unwrap();
        let salt2 = generate_salt().unwrap();

        assert_ne!(salt1, salt2);
    }

    #[test]
    fn generated_salt_is_not_all_zeros() {
        let salt = generate_salt().unwrap();

        assert_ne!(salt, [0u8; 16]);
    }
}
