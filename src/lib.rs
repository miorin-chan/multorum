// sirno:witness:core-model:begin
//! Typed runtime and schema surfaces for Multorum.
//!
//! Multorum models a repository through rulebooks, perspectives,
//! candidate groups, worker worktrees, mailbox bundles, and merge
//! records.
// sirno:witness:core-model:end

/// High-level agent methodology shipped with the Multorum binary.
pub mod methodology;
pub mod bundle;
pub mod cli;
pub mod mcp;
pub mod runtime;
pub mod schema;
pub mod vcs;
