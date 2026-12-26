//! VAJRA cryptographic engine.
//!
//! Responsible for key derivation,
//! authenticated encryption, and decryption.

mod aad;
mod decrypt;
mod encrypt;
mod kdf;
mod key;
mod random;

use crate::token::format::decode_payload;
use crate::{
    error::VajraError,
    token::format::{TOKEN_PREFIX, TOKEN_VERSION, TokenPayload, encode_payload},
};

/// Encrypts a URL and produces a VAJRA token.
pub fn encrypt_url(url: &str, password: &str) -> Result<String, VajraError> {
    crate::validate_url::validate_url(url)?;

    // Generate a fresh salt and encryption key.
    let (salt, key) = key::generate_key(password.as_bytes())?;

    // Build authenticated metadata.
    let associated_data = aad::build_aad(&salt);

    // Encrypt the URL and generate a fresh nonce.
    let (nonce, ciphertext) = encrypt::encrypt(url.as_bytes(), &key, &associated_data)?;

    // Assemble the token payload.
    let payload = TokenPayload {
        version: TOKEN_VERSION,
        salt,
        nonce,
        ciphertext,
    };

    // Encode the binary payload.
    let encoded_payload = encode_payload(&payload);

    // Construct the final VAJRA token.
    Ok(format!("{TOKEN_PREFIX}.{encoded_payload}"))
}

/// Decrypts a VAJRA token and recovers its original URL.
pub fn decrypt_url(token: &str, password: &str) -> Result<String, VajraError> {
    crate::token::validation::validate_token_structure(token)?;

    // Separate the token prefix from its encoded payload.
    let (prefix, encoded_payload) = token.split_once('.').ok_or(VajraError::InvalidToken)?;

    if prefix != TOKEN_PREFIX {
        return Err(VajraError::InvalidToken);
    }

    // Decode and deserialize the token payload.
    let payload = decode_payload(encoded_payload)?;

    // Derive the original encryption key using the stored salt.
    let key = kdf::derive_key(password.as_bytes(), &payload.salt)?;

    // Reconstruct the authenticated metadata.
    let associated_data = aad::build_aad(&payload.salt);

    // Authenticate and decrypt the ciphertext.
    let plaintext = decrypt::decrypt(&payload.ciphertext, &key, &payload.nonce, &associated_data)?;

    // Convert the recovered bytes into a UTF-8 URL.
    let url = String::from_utf8(plaintext).map_err(|_| VajraError::InvalidUrl)?;

    crate::validate_url::validate_url(&url)?;

    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::{decrypt::decrypt, encrypt::encrypt, kdf::derive_key};

    #[test]
    fn encryption_and_decryption_round_trip() {
        let password = b"vajra-test-password";
        let salt = b"0123456789abcdef";
        let plaintext = b"https://example.com/private";

        let key = derive_key(password, salt).unwrap();

        let associated_data = b"VJ1-test-metadata";

        let (nonce, ciphertext) = encrypt(plaintext, &key, associated_data).unwrap();

        let decrypted = decrypt(&ciphertext, &key, &nonce, associated_data).unwrap();

        assert_eq!(plaintext.to_vec(), decrypted);
    }

    #[test]
    fn incorrect_key_fails_authentication() {
        let password = b"correct-password";
        let wrong_password = b"incorrect-password";
        let salt = b"0123456789abcdef";
        let plaintext = b"https://example.com";

        let correct_key = derive_key(password, salt).unwrap();
        let wrong_key = derive_key(wrong_password, salt).unwrap();

        let associated_data = b"VJ1-test-metadata";

        let (nonce, ciphertext) = encrypt(plaintext, &correct_key, associated_data).unwrap();

        let result = decrypt(&ciphertext, &wrong_key, &nonce, associated_data);

        assert!(result.is_err());
    }

    #[test]
    fn modified_ciphertext_fails_authentication() {
        let password = b"vajra-test-password";
        let salt = b"0123456789abcdef";
        let plaintext = b"https://example.com";

        let key = derive_key(password, salt).unwrap();

        let associated_data = b"VJ1-test-metadata";

        let (nonce, mut ciphertext) = encrypt(plaintext, &key, associated_data).unwrap();

        ciphertext[0] ^= 0x01;

        let result = decrypt(&ciphertext, &key, &nonce, associated_data);

        assert!(result.is_err());
    }
}

#[test]
fn encrypt_url_produces_valid_vajra_token() {
    let token = encrypt_url("https://example.com/private", "my-secret-password").unwrap();

    assert!(token.starts_with("VJ1."));
}

#[test]
fn encryption_and_decryption_round_trip() {
    let original_url = "https://example.com/private";
    let password = "my-secret-password";

    let token = encrypt_url(original_url, password).unwrap();

    let decrypted_url = decrypt_url(&token, password).unwrap();

    assert_eq!(original_url, decrypted_url);
}

#[test]
fn incorrect_password_fails_decryption() {
    let token = encrypt_url("https://example.com/private", "correct-password").unwrap();

    let result = decrypt_url(&token, "wrong-password");

    assert!(matches!(result, Err(VajraError::AuthenticationFailed)));
}

#[test]
fn invalid_token_prefix_is_rejected() {
    let result = decrypt_url("INVALID.somepayload", "password");

    assert!(matches!(result, Err(VajraError::InvalidToken)));
}

#[test]
fn modified_ciphertext_is_rejected() {
    let token = encrypt_url("https://example.com/private", "my-password").unwrap();

    let (prefix, encoded) = token.split_once('.').unwrap();

    let mut payload = crate::token::format::decode_payload(encoded).unwrap();

    payload.ciphertext[0] ^= 0x01;

    let modified_token = format!(
        "{prefix}.{}",
        crate::token::format::encode_payload(&payload)
    );

    let result = decrypt_url(&modified_token, "my-password");

    assert!(matches!(result, Err(VajraError::AuthenticationFailed)));
}

#[test]
fn modified_nonce_is_rejected() {
    let token = encrypt_url("https://example.com/private", "my-password").unwrap();

    let (prefix, encoded) = token.split_once('.').unwrap();

    let mut payload = crate::token::format::decode_payload(encoded).unwrap();

    payload.nonce[0] ^= 0x01;

    let modified_token = format!(
        "{prefix}.{}",
        crate::token::format::encode_payload(&payload)
    );

    let result = decrypt_url(&modified_token, "my-password");

    assert!(matches!(result, Err(VajraError::AuthenticationFailed)));
}

#[test]
fn modified_salt_is_rejected() {
    let token = encrypt_url("https://example.com/private", "my-password").unwrap();

    let (prefix, encoded) = token.split_once('.').unwrap();

    let mut payload = crate::token::format::decode_payload(encoded).unwrap();

    payload.salt[0] ^= 0x01;

    let modified_token = format!(
        "{prefix}.{}",
        crate::token::format::encode_payload(&payload)
    );

    let result = decrypt_url(&modified_token, "my-password");

    assert!(matches!(result, Err(VajraError::AuthenticationFailed)));
}

#[test]
fn encrypting_same_url_twice_produces_different_tokens() {
    let url = "https://example.com/private";
    let password = "my-password";

    let token1 = encrypt_url(url, password).unwrap();
    let token2 = encrypt_url(url, password).unwrap();

    assert_ne!(token1, token2);
}
