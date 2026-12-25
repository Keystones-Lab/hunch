//! Everything the UI can ask for, one module per area. Commands stay thin: they
//! check arguments, get a database connection and call the module that does the
//! work. Each one is listed in `run()` in `lib.rs` and has a typed wrapper in
//! `src/api/commands.ts`.
//!
//! Quick reads lock the shared connection (`Db`). Searches and other long work
//! open their own, on a worker thread, so they never wait for it.

pub mod activity;
pub mod ai;
pub mod app;
pub mod indexing;
pub mod library;
pub mod search;
pub mod settings;
pub mod spotlight;
pub mod system;
