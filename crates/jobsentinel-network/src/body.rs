//! Bounded HTTP response body readers for external fetches.

use jobsentinel_security::sanitize_url_for_logging;
use std::fmt;

/// Default maximum decoded HTTP response body size for scraper and import fetches.
const DEFAULT_MAX_HTTP_BODY_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug)]
pub enum HttpBodyReadError {
    ResponseTooLarge { url: String, max_bytes: usize },

    Read { url: String, source: reqwest::Error },
}

impl fmt::Display for HttpBodyReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ResponseTooLarge { url, max_bytes } => write!(
                f,
                "HTTP response body from {} exceeded {} byte limit",
                sanitized_url(url),
                max_bytes
            ),
            Self::Read { url, source: _ } => {
                write!(
                    f,
                    "Failed to read HTTP response body from {}",
                    sanitized_url(url)
                )
            }
        }
    }
}

impl std::error::Error for HttpBodyReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            Self::ResponseTooLarge { .. } => None,
        }
    }
}

fn sanitized_url(url: &str) -> String {
    sanitize_url_for_logging(url)
}

/// Read a response body as text while enforcing a decoded byte limit.
pub(crate) async fn read_text_with_limit(
    mut response: reqwest::Response,
    url: &str,
) -> Result<String, HttpBodyReadError> {
    read_text_with_custom_limit(&mut response, url, DEFAULT_MAX_HTTP_BODY_BYTES).await
}

async fn read_text_with_custom_limit(
    response: &mut reqwest::Response,
    url: &str,
    max_bytes: usize,
) -> Result<String, HttpBodyReadError> {
    let url = sanitized_url(url);

    if let Some(content_length) = response.content_length() {
        if content_length > max_bytes as u64 {
            return Err(HttpBodyReadError::ResponseTooLarge { url, max_bytes });
        }
    }

    let mut body = Vec::new();

    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|source| HttpBodyReadError::Read {
            url: url.clone(),
            source,
        })?
    {
        if body.len().saturating_add(chunk.len()) > max_bytes {
            return Err(HttpBodyReadError::ResponseTooLarge { url, max_bytes });
        }

        body.extend_from_slice(&chunk);
    }

    match String::from_utf8(body) {
        Ok(text) => Ok(text),
        Err(error) => Ok(String::from_utf8_lossy(&error.into_bytes()).into_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn read_text_with_limit_accepts_body_under_limit() {
        let server = MockServer::start().await;
        let url = format!("{}/small", server.uri());

        Mock::given(method("GET"))
            .and(path("/small"))
            .respond_with(ResponseTemplate::new(200).set_body_string("small body"))
            .mount(&server)
            .await;

        let mut response = reqwest::Client::new()
            .get(&url)
            .send()
            .await
            .expect("request should succeed");

        let body = read_text_with_custom_limit(&mut response, &url, 32)
            .await
            .expect("body under limit should read");

        assert_eq!(body, "small body");
    }

    #[tokio::test]
    async fn read_text_with_limit_rejects_body_over_limit() {
        let server = MockServer::start().await;
        let url = format!("{}/large", server.uri());

        Mock::given(method("GET"))
            .and(path("/large"))
            .respond_with(ResponseTemplate::new(200).set_body_string("too large"))
            .mount(&server)
            .await;

        let mut response = reqwest::Client::new()
            .get(&url)
            .send()
            .await
            .expect("request should succeed");

        let error = read_text_with_custom_limit(&mut response, &url, 4)
            .await
            .expect_err("body over limit should fail");

        assert!(matches!(
            error,
            HttpBodyReadError::ResponseTooLarge { max_bytes: 4, .. }
        ));
    }

    #[tokio::test]
    async fn read_text_with_limit_rejects_content_length_over_limit() {
        let server = MockServer::start().await;
        let url = format!("{}/declared-large", server.uri());

        Mock::given(method("GET"))
            .and(path("/declared-large"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("content-length", "4096")
                    .set_body_string("x".repeat(4096)),
            )
            .mount(&server)
            .await;

        let mut response = reqwest::Client::new()
            .get(&url)
            .send()
            .await
            .expect("request should succeed");

        let error = read_text_with_custom_limit(&mut response, &url, 128)
            .await
            .expect_err("declared body over limit should fail");

        assert!(matches!(
            error,
            HttpBodyReadError::ResponseTooLarge { max_bytes: 128, .. }
        ));
    }

    #[test]
    fn display_sanitizes_raw_urls_for_direct_errors() {
        let raw_url = "https://user:pass@example.com/jobs?token=secret123&query=private#fragment";
        let message = HttpBodyReadError::ResponseTooLarge {
            url: raw_url.to_string(),
            max_bytes: 128,
        }
        .to_string();

        assert!(message.contains("https://example.com/jobs"));
        assert!(!message.contains("secret123"));
        assert!(!message.contains("query=private"));
        assert!(!message.contains("user"));
        assert!(!message.contains("pass"));
        assert!(!message.contains("fragment"));
    }
}
