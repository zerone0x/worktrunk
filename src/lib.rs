//! Git worktree management for parallel workflows.
//!
//! Worktrunk (`wt`) is a CLI tool that makes git worktrees practical for everyday
//! development. It handles the complexity of managing multiple worktrees so you can
//! focus on your work.
//!
//! # This is a CLI tool
//!
//! While this crate exposes a library API, worktrunk is primarily designed as a
//! command-line tool. Install it with:
//!
//! ```bash
//! cargo install worktrunk
//! ```
//!
//! Then run `wt --help` to get started, or visit <https://worktrunk.dev> for
//! full documentation.
//!
//! # Key features
//!
//! - **Quick switching**: `wt switch feature-branch` creates or switches to a worktree
//! - **Smart listing**: `wt list` shows all worktrees with branch status
//! - **Clean merging**: `wt merge` squashes, pushes, and cleans up in one command
//! - **Shell integration**: Optional shell wrapper for seamless directory changes
//!
//! # Library API
//!
//! The public modules provide access to:
//!
//! - [`git`] — Repository operations, worktree management, branch utilities
//! - [`config`] — User and project configuration (`wt.toml`)
//! - [`shell`] — Shell detection and integration helpers
//! - [`shell_exec`] — Command execution with logging and concurrency control
//!
//! The library API is not yet stable. If you're building tooling that integrates
//! with worktrunk, please open an issue to discuss your use case.

pub mod config;
pub mod git;
pub mod path;
pub mod shell;
pub mod shell_exec;
pub mod styling;
pub mod sync;
pub mod trace;
pub mod utils;

// Re-export HookType for convenience
pub use git::HookType;
