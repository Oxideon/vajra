use crate::error::VajraError;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

/// Encodes binary data in to URL-safe Base64 without padding
pub(crate) fn encode(data: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(data)
}

/// Decodes the URL-safe Base64 string to binary data
pub(crate) fn decode(data: &str) -> Result<Vec<u8>, VajraError> {
    URL_SAFE_NO_PAD
        .decode(data)
        .map_err(|_| VajraError::EncodingError("Invalid Base64 URL-safe payload".to_string()))
}
