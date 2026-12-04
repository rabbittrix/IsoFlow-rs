//! Error types for IsoFlow-rs core operations.

use thiserror::Error;

/// Top-level error type for parsing and validation in `isoflow-core`.
#[derive(Debug, Error)]
pub enum IsoFlowError {
    /// An underlying I/O operation failed.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Input was not well-formed XML or could not be read as XML.
    #[error("XML parsing error: {0}")]
    XmlParsing(String),

    /// Structural or business validation failed.
    #[error("Validation failed: {0}")]
    ValidationFailed(String),

    /// The payload does not match a supported financial message format.
    #[error("Unsupported message format: {0}")]
    UnsupportedFormat(String),
}