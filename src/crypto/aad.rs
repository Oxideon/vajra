use crate::token::format::{SALT_LENGTH, TOKEN_VERSION};

/// Builds authenticated metadata for a VAJRA token.
pub(super) fn build_aad(salt: &[u8; SALT_LENGTH]) -> Vec<u8> {
    let mut aad = Vec::with_capacity(4 + 1 + SALT_LENGTH);

    // Domain separation.
    aad.extend_from_slice(b"VAJRA");

    // Token format version.
    aad.push(TOKEN_VERSION);

    // Bind the salt to the authenticated metadata.
    aad.extend_from_slice(salt);

    aad
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aad_contains_domain_and_version() {
        let salt = [1u8; SALT_LENGTH];
        let aad = build_aad(&salt);

        assert_eq!(&aad[..5], b"VAJRA");
        assert_eq!(aad[5], TOKEN_VERSION);
    }

    #[test]
    fn aad_contains_the_salt() {
        let salt = [7u8; SALT_LENGTH];
        let aad = build_aad(&salt);

        assert_eq!(&aad[6..], &salt);
    }

    #[test]
    fn different_salts_produce_different_aad() {
        let salt1 = [1u8; SALT_LENGTH];
        let salt2 = [2u8; SALT_LENGTH];

        assert_ne!(build_aad(&salt1), build_aad(&salt2));
    }
}
