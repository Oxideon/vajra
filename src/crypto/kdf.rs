use crate::error::VajraError;
use scrypt::{Params, scrypt};
use zeroize::Zeroizing;

/// Length of teh derived encryption key
pub(super) const KEY_LENGTH: usize = 32;

/// Scrypt configuration for VAJRA V1.
///
/// N = 2^15
/// r = 8
/// p = 1
const LOG_N: u8 = 15;
const R: u32 = 8;
const P: u32 = 1;

pub(super) fn derive_key(
    password: &[u8],
    salt: &[u8],
) -> Result<Zeroizing<[u8; KEY_LENGTH]>, VajraError> {
    let params = Params::new(LOG_N, R, P, KEY_LENGTH)
        .map_err(|_| VajraError::CryptographicError("Invalid Scrypt paramters".to_string()))?;

    let mut key = Zeroizing::new([0u8; KEY_LENGTH]);

    scrypt(password, salt, &params, &mut *key)
        .map_err(|_| VajraError::CryptographicError("Key derivation failed".to_string()))?;

    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_password_and_salt_produce_same_key() {
        let password = b"vajra-test-password";
        let salt = b"0123456789abcdef";

        let key1 = derive_key(password, salt).unwrap();
        let key2 = derive_key(password, salt).unwrap();

        assert_eq!(key1, key2);
    }

    #[test]
    fn different_salts_produce_different_keys() {
        let password = b"vajra-test-password";

        let salt1 = b"0123456789abcdef";
        let salt2 = b"abcdef0123456789";

        let key1 = derive_key(password, salt1).unwrap();
        let key2 = derive_key(password, salt2).unwrap();

        assert_ne!(key1, key2);
    }

    #[test]
    fn derived_key_has_correct_length() {
        let password = b"vajra-test-password";
        let salt = b"0123456789abcdef";

        let key = derive_key(password, salt).unwrap();

        assert_eq!(key.len(), 32);
    }
}

#[cfg(test)]
mod benchmark {
    use super::*;
    use std::hint::black_box;
    use std::time::Instant;

    #[test]
    #[ignore = "manual Scrypt performance benchmark"]
    fn benchmark_scrypt() {
        let password = b"vajra-benchmark-password";
        let salt = b"0123456789abcdef";

        let iterations = 10;

        let start = Instant::now();

        for _ in 0..iterations {
            let key = derive_key(black_box(password), black_box(salt)).unwrap();

            black_box(key);
        }

        let elapsed = start.elapsed();
        let average = elapsed / iterations;

        println!("Scrypt benchmark");
        println!("Iterations: {iterations}");
        println!("Total time: {elapsed:?}");
        println!("Average time per derivation: {average:?}");
    }
}
