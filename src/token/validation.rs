use crate::{encoding, error::VajraError, token::format::TOKEN_VERSION};

use super::format::{NONCE_LENGTH, SALT_LENGTH, TAG_LENGTH, TOKEN_PREFIX};

pub(crate) fn validate_token_structure(token: &str) -> Result<(), VajraError> {
    let (prefix, encoded_payload) = token.split_once(".").ok_or(VajraError::InvalidToken)?;

    if prefix != TOKEN_PREFIX {
        return Err(VajraError::InvalidToken);
    }

    let payload = encoding::decode(encoded_payload).map_err(|_| VajraError::InvalidToken)?;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_token_without_separator() {
        assert!(validate_token_structure("VJ1invalid").is_err());
    }

    #[test]
    fn rejects_invalid_prefix() {
        assert!(validate_token_structure("XX1.aGVsbG8").is_err());
    }

    #[test]
    fn rejects_invalid_base64_payload() {
        assert!(matches!(
            validate_token_structure("VJ1.!!!"),
            Err(VajraError::InvalidToken)
        ));
    }

    #[test]
    fn rejects_truncated_payload() {
        use crate::encoding;

        let payload = vec![1u8; 10];
        let encoded = encoding::encode(&payload);

        let token = format!("VJ1.{encoded}");

        assert!(validate_token_structure(&token).is_err());
    }

    #[test]
    fn rejects_unsupported_version() {
        use crate::encoding;

        let mut payload = vec![0u8; 1 + SALT_LENGTH + NONCE_LENGTH + TAG_LENGTH];

        payload[0] = 99;

        let encoded = encoding::encode(&payload);
        let token = format!("VJ1.{encoded}");

        assert!(matches!(
            validate_token_structure(&token),
            Err(VajraError::InvalidToken)
        ));
    }
}
