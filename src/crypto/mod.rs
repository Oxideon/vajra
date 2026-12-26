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
