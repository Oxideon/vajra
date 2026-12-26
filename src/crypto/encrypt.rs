use super::kdf::KEY_LENGTH;
use crate::error::VajraError;
use crate::token::format::NONCE_LENGTH;
use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit, Payload},
};
use rand::{RngCore, rngs::OsRng};

/// Encrypts plaintext using AES-256-GCM.
///
/// Generates a fresh random nonce for every encryption operation.
///
/// Returns:
/// - The generated nonce.
/// - Ciphertext with the authentication tag appended.
pub(super) fn encrypt(
    plaintext: &[u8],
    key: &[u8; KEY_LENGTH],
    associated_data: &[u8],
) -> Result<([u8; NONCE_LENGTH], Vec<u8>), VajraError> {
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|_| VajraError::CryptographicError("Invalid encryption key".to_string()))?;

    let mut nonce_bytes = [0u8; NONCE_LENGTH];

    OsRng.try_fill_bytes(&mut nonce_bytes).map_err(|_| {
        VajraError::CryptographicError("Random nonce generation failed".to_string())
    })?;

    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(
            nonce,
            Payload {
                msg: plaintext,
                aad: associated_data,
            },
        )
        .map_err(|_| VajraError::CryptographicError("Encryption failed".to_string()))?;

    Ok((nonce_bytes, ciphertext))
}
