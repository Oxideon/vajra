use crate::encoding;
use crate::error::VajraError;

/// Current VAJRA token version
pub(crate) const TOKEN_VERSION: u8 = 1;

/// VAJRA token prefix
pub(super) const TOKEN_PREFIX: &str = "VJ1";

/// Salt length in byte
pub(crate) const SALT_LENGTH: usize = 16;

/// Nonce length in byte for AES-256-GCM.
pub(crate) const NONCE_LENGTH: usize = 12;

/// Authentication tag length in bytes
pub(super) const TAG_LENGTH: usize = 16;

/// Represents the binary content of a VAJRA token.
pub(super) struct TokenPayload {
    pub version: u8,
    pub salt: [u8; SALT_LENGTH],
    pub nonce: [u8; NONCE_LENGTH],
    pub ciphertext: Vec<u8>,
}

/// Serializes a token payload into its binary representation.
pub(super) fn serialize_payload(payload: &TokenPayload) -> Vec<u8> {
    let mut output = Vec::with_capacity(1 + SALT_LENGTH + NONCE_LENGTH + payload.ciphertext.len());

    output.push(payload.version);
    output.extend_from_slice(&payload.salt);
    output.extend_from_slice(&payload.nonce);
    output.extend_from_slice(&payload.ciphertext);

    output
}

/// Deserializes binary data into a token payload.
pub(super) fn deserialize_payload(data: &[u8]) -> Result<TokenPayload, VajraError> {
    let minimum_length = 1 + SALT_LENGTH + NONCE_LENGTH + TAG_LENGTH;

    if data.len() < minimum_length {
        return Err(VajraError::InvalidToken);
    }

    let version = data[0];

    if version != TOKEN_VERSION {
        return Err(VajraError::UnsupportedToken);
    }

    let salt_start = 1;
    let nonce_start = salt_start + SALT_LENGTH;
    let ciphertext_start = nonce_start + NONCE_LENGTH;

    let salt = data[salt_start..nonce_start]
        .try_into()
        .map_err(|_| VajraError::InvalidToken)?;

    let nonce = data[nonce_start..ciphertext_start]
        .try_into()
        .map_err(|_| VajraError::InvalidToken)?;

    let ciphertext = data[ciphertext_start..].to_vec();

    Ok(TokenPayload {
        version,
        salt,
        nonce,
        ciphertext,
    })
}

/// Encodes a token payload into URL-safe Base64.
pub(super) fn encode_payload(payload: &TokenPayload) -> String {
    let serialized = serialize_payload(payload);
    encoding::encode(&serialized)
}

/// Decodes URL-safe Base64 into a token payload.
pub(super) fn decode_payload(encoded: &str) -> Result<TokenPayload, VajraError> {
    let decoded = encoding::decode(encoded)?;
    deserialize_payload(&decoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_serialization_round_trip() {
        let payload = TokenPayload {
            version: TOKEN_VERSION,
            salt: [1u8; SALT_LENGTH],
            nonce: [2u8; NONCE_LENGTH],
            ciphertext: vec![3u8; 32],
        };

        let serialized = serialize_payload(&payload);
        let decoded = deserialize_payload(&serialized).unwrap();

        assert_eq!(decoded.version, payload.version);
        assert_eq!(decoded.salt, payload.salt);
        assert_eq!(decoded.nonce, payload.nonce);
        assert_eq!(decoded.ciphertext, payload.ciphertext);
    }

    #[test]
    fn encoded_payload_round_trip() {
        let payload = TokenPayload {
            version: TOKEN_VERSION,
            salt: [1u8; SALT_LENGTH],
            nonce: [2u8; NONCE_LENGTH],
            ciphertext: vec![3u8; 32],
        };

        let encoded = encode_payload(&payload);
        let decoded = decode_payload(&encoded).unwrap();

        assert_eq!(decoded.version, payload.version);
        assert_eq!(decoded.salt, payload.salt);
        assert_eq!(decoded.nonce, payload.nonce);
        assert_eq!(decoded.ciphertext, payload.ciphertext);
    }

    #[test]
    fn rejects_payload_with_invalid_version() {
        let mut serialized = vec![0u8; 1 + SALT_LENGTH + NONCE_LENGTH + TAG_LENGTH];

        serialized[0] = 99;

        let result = deserialize_payload(&serialized);

        assert!(matches!(result, Err(VajraError::UnsupportedToken)));
    }

    #[test]
    fn rejects_payload_that_is_too_short() {
        let serialized = vec![0u8; 10];

        let result = deserialize_payload(&serialized);

        assert!(matches!(result, Err(VajraError::InvalidToken)));
    }
}
