use url::Url;

use crate::error::VajraError;

/// Validates an absolute HTTP or HTTPS URL.
pub(crate) fn validate_url(value: &str) -> Result<(), VajraError> {
    let parsed = Url::parse(value).map_err(|_| VajraError::InvalidUrl)?;

    match parsed.scheme() {
        "http" | "https" => {}
        _ => return Err(VajraError::InvalidUrl),
    }

    if parsed.host_str().is_none() {
        return Err(VajraError::InvalidUrl);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_https_url() {
        assert!(validate_url("https://example.com").is_ok());
    }

    #[test]
    fn accepts_http_url() {
        assert!(validate_url("http://example.com").is_ok());
    }

    #[test]
    fn rejects_invalid_url() {
        assert!(validate_url("not-a-url").is_err());
    }

    #[test]
    fn rejects_unsupported_scheme() {
        assert!(validate_url("ftp://example.com").is_err());
    }

    #[test]
    fn rejects_url_without_host() {
        assert!(validate_url("https:///").is_err());
    }
}
