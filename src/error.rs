use std::fmt;

/// Represents error that can occur within VAJRA
#[derive(Debug)]
pub enum VajraError {
    /// The supplied token has an invalid character
    InvalidToken,

    /// The supplied token uses an unsupported version
    UnsupportedToken,

    /// Authentication failed, possibly due to an incorrect password
    AuthenticationFailed,

    /// The supplied URL is invalid
    InvalidUrl,

    /// An encoding or decoding operation failed
    EncodingError(String),

    /// A cryptographic operation failed
    CryptographicError(String),
}

impl fmt::Display for VajraError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidToken => write!(f, "Invalid VAJRA token"),
            Self::UnsupportedToken => write!(f, "Unsupported token version"),
            Self::AuthenticationFailed => write!(f, "Authentication failed"),
            Self::InvalidUrl => write!(f, "Invalid URL"),
            Self::EncodingError(message) => {
                write!(f, "Encoding error: {message}")
            }
            Self::CryptographicError(message) => {
                write!(f, "Cryptographic error: {message}")
            }
        }
    }
}

impl std::error::Error for VajraError {}
