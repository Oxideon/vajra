/// Current VAJRA token version
pub(super) const TOKEN_VERSION: u8 = 1;

/// VAJRA token prefix
pub(super) const TOKEN_PREFIX: &str = "VJ1";

/// Salt length in byte
pub(super) const SALT_LENGTH: usize = 16;

/// Nonce length in byte for AES-256-GCM.
pub(super) const NONCE_LENGTH: usize = 12;

/// Authentication tag length in bytes
pub(super) const TAG_LENGTH: usize = 16;

/// Represents the binary content of a VAJRA token.
pub(super) struct TokenPayload {
    pub version: u8,
    pub salt: [u8; SALT_LENGTH],
    pub nonce: [u8; NONCE_LENGTH],
    pub ciphertext: Vec<u8>,
}
