mod cli;
mod models;
mod storage;
mod commands;
mod templates;

use anyhow::Result;
use clap::Parser;

fn main() -> Result<()> {
    let cli = cli::Cli::parse();
    commands::run(cli)
}
