//! Scraper Error Types
//!
//! Domain-specific error types for job board scrapers with detailed context
//! for better debugging and user-friendly error messages.

use jobsentinel_security::sanitize_url_for_logging;
use std::fmt;

/// Comprehensive error type for scraper operations
#[derive(Debug)]
pub enum ScraperError {
    /// HTTP error status code
    HttpStatus {
        status: u16,
        url: String,
        message: String,
    },

    /// Failed to parse HTML/JSON response
    ParseError {
        format: String, // "HTML", "JSON", "XML"
        url: String,
        source: Box<dyn std::error::Error + Send + Sync>,
    },

    /// Required HTML selector not found
    SelectorNotFound { url: String, selector: String },

    /// Invalid or malformed URL
    InvalidUrl { url: String, reason: String },

    /// Request timeout
    Timeout { timeout_secs: u64 },

    /// Network connectivity issue
    Network,

    /// Invalid configuration for scraper
    InvalidConfiguration { scraper: String, message: String },

    /// The source's paced request window is not open yet
    RateLimited { scraper: String },

    /// Generic scraper error with context
    Generic { scraper: String, message: String },
}

impl fmt::Display for ScraperError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HttpStatus {
                status,
                url,
                message,
            } => {
                write!(
                    f,
                    "HTTP {} from {}: {}",
                    status,
                    Self::sanitize_url(url),
                    message
                )
            }
            Self::ParseError {
                format,
                url,
                source: _,
            } => {
                write!(
                    f,
                    "Failed to parse {} from {}",
                    format,
                    Self::sanitize_url(url)
                )
            }
            Self::SelectorNotFound { url, selector } => {
                write!(
                    f,
                    "Selector not found in {}: {}",
                    Self::sanitize_url(url),
                    selector
                )
            }
            Self::InvalidUrl { url, reason } => {
                write!(f, "Invalid URL: {} - {}", Self::sanitize_url(url), reason)
            }
            Self::Timeout { timeout_secs } => write!(f, "Request timeout after {timeout_secs}s"),
            Self::Network => write!(f, "Network request failed"),
            Self::InvalidConfiguration { scraper, message } => {
                write!(f, "Invalid configuration for {scraper}: {message}")
            }
            Self::RateLimited { scraper } => {
                write!(f, "Request pacing for {scraper} stopped this check")
            }
            Self::Generic { scraper, message } => {
                write!(f, "Scraper error for {scraper}: {message}")
            }
        }
    }
}

impl std::error::Error for ScraperError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::ParseError { source, .. } => Some(source.as_ref()),
            _ => None,
        }
    }
}

impl ScraperError {
    pub fn from_external(
        scraper: impl Into<String>,
        error: jobsentinel_network::ExternalFetchError,
    ) -> Self {
        match error {
            jobsentinel_network::ExternalFetchError::Timeout => Self::Timeout { timeout_secs: 30 },
            jobsentinel_network::ExternalFetchError::Request
            | jobsentinel_network::ExternalFetchError::Client => Self::Network,
            jobsentinel_network::ExternalFetchError::InvalidTarget(reason) => Self::InvalidUrl {
                url: "configured source".to_string(),
                reason,
            },
            jobsentinel_network::ExternalFetchError::Body(_) => Self::Generic {
                scraper: scraper.into(),
                message: "Job source response could not be read".to_string(),
            },
        }
    }

    pub fn parse_json<T>(url: &str, body: &str) -> Result<T, Self>
    where
        T: serde::de::DeserializeOwned,
    {
        serde_json::from_str(body).map_err(|source| Self::parse("JSON", url, source))
    }

    /// Create an HTTP status error
    pub fn http_status(status: u16, url: impl Into<String>, message: impl Into<String>) -> Self {
        Self::HttpStatus {
            status,
            url: url.into(),
            message: message.into(),
        }
    }

    /// Create a parse error
    pub fn parse<E>(format: impl Into<String>, url: impl Into<String>, source: E) -> Self
    where
        E: std::error::Error + Send + Sync + 'static,
    {
        Self::ParseError {
            format: format.into(),
            url: url.into(),
            source: Box::new(source),
        }
    }

    /// Sanitize URL for display (remove sensitive query params)
    fn sanitize_url(url: &str) -> String {
        sanitize_url_for_logging(url)
    }
}

#[cfg(test)]
mod tests;
