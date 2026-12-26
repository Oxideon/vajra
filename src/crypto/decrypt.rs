use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit, Payload},
};

use crate::error::VajraError;
use crate::token::format::NONCE_LENGTH;

use super::kdf::KEY_LENGTH;

/// Decrypts and authenticates ciphertext using AES-256-GCM.
pub(super) fn decrypt(
    ciphertext: &[u8],
    key: &[u8; KEY_LENGTH],
    nonce_bytes: &[u8; NONCE_LENGTH],
    associated_data: &[u8],
) -> Result<Vec<u8>, VajraError> {
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| VajraError::AuthenticationFailed)?;

    let nonce = Nonce::from_slice(nonce_bytes);

    cipher
        .decrypt(
            nonce,
            Payload {
                msg: ciphertext,
                aad: associated_data,
            },
        )
        .map_err(|_| VajraError::AuthenticationFailed)
}
