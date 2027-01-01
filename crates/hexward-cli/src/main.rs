//! The `hexward` binary.
//!
//! Subcommands are added by the issues that implement them, milestone by milestone; until
//! then the binary only reports its version and usage.

use clap::Parser;

/// Command-line arguments for `hexward`.
#[derive(Debug, Parser)]
#[command(name = "hexward", version, arg_required_else_help = true)]
struct Cli {}

fn main() {
    let Cli {} = Cli::parse();
}
