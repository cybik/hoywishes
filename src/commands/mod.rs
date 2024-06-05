use clap::{Parser, Subcommand};

pub mod history;
pub mod data;
pub mod daemon;
pub mod consts;
pub mod gui;


#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>
}

#[derive(Subcommand)]
pub enum Command {
    /// Extract wishes history from the web cache
    History(history::HistoryArgs),

    /// Extract web cache data
    Data(data::DataArgs),

    /// Show a GUI to run commands.
    GUI(gui::GuiArgs),

    /// Remote-Control Data and History
    Daemonize(daemon::DaemonArgs),
}

impl Command {
    #[inline]
    pub fn execute(&self) -> anyhow::Result<Vec<String>> {
        match self {
            Self::History(args) => args.execute(),
            Self::Data(args) => args.execute(),
            Self::GUI(args) => args.execute(),
            Self::Daemonize(args) => args.execute()
        }
    }
}
