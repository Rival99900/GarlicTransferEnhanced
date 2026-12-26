//! Reader and writer of the saves of The Witcher 3.
//!
//! From the `w3save` crate of Another Life for The Witcher 3 (awarebayes,
//! MIT or Apache-2.0): see data/save-editors/witcher-3/LICENSE-MIT. Changed here:
//! the errors, the tests and the parts this app does not use were left out.
#![allow(dead_code)]
pub mod character;
pub mod container;
pub mod diag;
pub mod document;
pub mod error;
pub mod facts;
pub mod newgameplus;
pub mod packed;
pub mod payload;
pub mod reader;
pub mod token;
