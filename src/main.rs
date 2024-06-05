extern crate rouille;
extern crate simplelog;

use clap::Parser;

pub mod url;
pub mod commands;

use commands::*;


// TODO: use tracing library

fn main() -> anyhow::Result<()> {
    _ = match Cli::parse().command {
        Some(command) => {
            command.execute()
        },
        None => {
            Command::GUI(gui::GuiArgs {}).execute()
        }
    };

    //let _ = Cli::parse().command.execute();
    Ok(())
}
