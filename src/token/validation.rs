use crate::{encoding, error::VajraError, token::format::TOKEN_VERSION};

use super::format::{NONCE_LENGTH, SALT_LENGTH, TAG_LENGTH, TOKEN_PREFIX};

pub(super) fn validate_token_structure(token: &str) -> Result<(), VajraError> {
    let (prefix, encoded_payload) = token.split_once(".").ok_or(VajraError::InvalidToken)?;

    if prefix != TOKEN_PREFIX {
        return Err(VajraError::InvalidToken);
    }

    let payload = encoding::decode(encoded_payload)?;

    // Minimum binary payload:
    // Version + Salt + Nonce + Authentication Tag.
    let minimum_length = 1 + SALT_LENGTH + NONCE_LENGTH + TAG_LENGTH;

    if payload.len() < minimum_length {
        return Err(VajraError::InvalidToken);
    }

    // Verify the binary format version
    if payload[0] != TOKEN_VERSION {
        return Err(VajraError::InvalidToken);
    }

    Ok(())
}
