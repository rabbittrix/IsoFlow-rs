//! IsoFlow-rs core library.
//!
//! Business logic for parsing and validating financial messages lives here.
//! UI and CLI crates depend on this crate only.

#![forbid(unsafe_code)]

pub mod error;
pub mod message;
pub mod validator;

pub use error::IsoFlowError;
pub use message::FinancialMessage;
pub use validator::{BasicValidator, Validator};