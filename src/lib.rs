#![forbid(unsafe_code)]

//! VAJRA
//!
//! A cross-platform URL encryption and authentication library.
//!
//! VAJRA provides a reusable cryptographic engine that can be
//! integrated into Rust applications and other platforms.

pub mod crypto;
pub mod encoding;
pub mod error;
pub mod token;

pub use error::VajraError;
