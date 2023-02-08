mod builtin;
mod parser;
mod typed;
pub mod vm;

use std::io;

pub use parser::*;
pub use typed::*;

use clap::{CommandFactory, Parser};
use cli::Cli;
mod cli;

fn main() -> core::result::Result<(), io::Error> {
    let cli = Cli::parse();
    if let Some(_) = cli.file {
        println!("Soon");
    } else {
        Cli::command().print_help()?;
    };

    Ok(())
}
