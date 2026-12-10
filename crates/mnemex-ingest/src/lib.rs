//! Ingest pipeline: scan, parse, chunk.
//!
//! The CLI writes scan results to storage.
//!
//! Text, Markdown, and Rust scanning are implemented. Scan pages without a text
//! layer are marked and skipped, never routed to a vision model by default
//! (ADR-012); PDF extraction is not in this crate yet.

mod error;
mod git_bind;
mod reconcile;

pub mod chunk;
pub mod parse;
pub mod rust_index;
pub mod scan;

pub use error::IngestError;
pub use git_bind::bind_text_commits;
pub use reconcile::{
    ChunkInsert, SectionCommitUpdate, SectionHashUpdate, StoredSection, TextSyncPlan,
    plan_text_sync,
};
pub use scan::{TextChunk, TextScan, TextSection, scan_text};
