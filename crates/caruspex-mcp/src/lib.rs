//! An MCP server (Model Context Protocol) for Caruspex: AI programs such as
//! Claude Desktop, Claude Code, VS Code or Cursor start `caruspex_cli mcp`
//! and read a car through a few tools. `docs/mcp.md` is the manual.
//!
//! What it holds to:
//!
//! - It reads. There is no tool for commands typed by hand, for coding,
//!   adaptations, actuator tests or service resets, and everything goes
//!   through the driver with its list of allowed services.
//! - Clearing fault codes is the one exception. The tool only exists when
//!   the server was started with a folder for the backups, and it clears
//!   nothing before the person said yes in a form of the AI program.
//! - The VIN leaves shortened, serial numbers not at all, texts out of the car are cut
//!   and cleaned ([`clean`]), files come from released folders only.
//! - The connection of the running app is only used while the person has
//!   switched that on in the app, and only to read ([`lend`]).
//! - It costs nothing while nobody asks: one thread waits for a line on the
//!   standard input, the other for work.
//!
//! The protocol is written by hand: over stdio it is one JSON object per
//! line, and `serde_json` is already in the program.
#![forbid(unsafe_code)]

mod app;
mod clean;
mod clear;
mod health;
mod lookup;
mod prompts;
mod read;
mod rpc;
mod server;
mod session;
mod sources;
mod tools;
mod units;

use std::path::PathBuf;
use std::time::Duration;

pub use app::{Ask, Leads, Lender, Loan, Over, lend};
pub use caruspex_local as local;
pub use server::serve;
pub use sources::{Adapter, Hardware, NoHardware, Opened};

/// What the person decided when starting the server.
#[derive(Clone, Debug)]
pub struct Config {
    /// Give out VIN and serial numbers in full.
    pub full_ids: bool,
    /// Clearing fault codes is allowed, and the codes are saved here first.
    /// `None`: there is no such tool.
    pub clear_dir: Option<PathBuf>,
    /// Folders and files whose recordings may be opened.
    pub recordings: Vec<PathBuf>,
    /// Never try CAN, whatever the AI asks for.
    pub no_can: bool,
    /// Where the running app lends its connection. `None`: it is not looked
    /// for.
    pub app: Option<caruspex_local::Place>,
    /// A connection nobody used for this long is closed, so that the adapter
    /// is free for other programs again.
    pub idle_limit: Duration,
    /// The longest one tool may work.
    pub call_limit: Duration,
    /// How long the person has for a question.
    pub answer_limit: Duration,
    /// After a no the same question is not asked again for this long, so
    /// that nobody is worn down by an AI that keeps trying.
    pub ask_pause: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            full_ids: false,
            clear_dir: None,
            recordings: Vec::new(),
            no_can: false,
            app: None,
            idle_limit: Duration::from_secs(600),
            call_limit: Duration::from_secs(240),
            answer_limit: Duration::from_secs(300),
            ask_pause: Duration::from_secs(600),
        }
    }
}
