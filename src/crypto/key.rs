use crate::error::VajraError;
use crate::token::format::SALT_LENGTH;
use zeroize::Zeroizing;

use super::{
    kdf::{KEY_LENGTH, derive_key},
    random::generate_salt,
};

/// Generates a random salt and derives an encryption key.
pub(super) fn generate_key(
    password: &[u8],
) -> Result<([u8; SALT_LENGTH], Zeroizing<[u8; KEY_LENGTH]>), VajraError> {
    let salt = generate_salt()?;
    let key = derive_key(password, &salt)?;

    Ok((salt, key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_key_has_correct_length() {
        let (_, key) = generate_key(b"vajra-test-password").unwrap();

        assert_eq!(key.len(), 32);
    }

    #[test]
    fn generated_keys_are_different() {
        let (_, key1) = generate_key(b"vajra-test-password").unwrap();
        let (_, key2) = generate_key(b"vajra-test-password").unwrap();

        assert_ne!(key1, key2);
    }

    #[test]
    fn generated_salts_are_different() {
        let (salt1, _) = generate_key(b"vajra-test-password").unwrap();
        let (salt2, _) = generate_key(b"vajra-test-password").unwrap();

        assert_ne!(salt1, salt2);
    }
}
