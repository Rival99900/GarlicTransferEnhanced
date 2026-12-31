//! GarlicTransfer Enhanced without its window: settings, library, transfers,
//! GarlicSaves and save editors. src-tauri shows it; `gte-cli` runs one
//! command of the save editors from a terminal.
// The steps of a save job need all these details; a struct would only move them.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]
pub mod accounts;
pub mod app;
pub mod cancel;
pub mod cloud;
pub mod console;
pub mod data;
pub mod editor;
pub mod error;
pub mod extra;
pub mod extras;
pub mod files;
pub mod garlic;
pub mod guided;
pub mod host;
pub mod hosted;
pub mod http;
pub mod i18n;
pub mod js;
pub mod kraken;
pub mod layout;
pub mod link;
pub mod migration;
pub mod network;
pub mod oracle;
pub mod pairings;
pub mod platform;
pub mod process;
pub mod project;
pub mod python;
pub mod queue;
pub mod report;
pub mod save_editors;
pub mod session_log;
pub mod settings;
pub mod skins;
pub mod storage;
pub mod temp;
pub mod testing;
pub mod titles;
pub mod transfer;
pub mod updates;
pub mod watch;
pub mod worker;
pub mod workspace;
