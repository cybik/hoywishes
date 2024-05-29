use clap::{Parser, Subcommand};

pub mod history;
pub mod history2;
pub mod data;
pub mod daemon;
pub mod consts;
mod providers;


#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command
}

#[derive(Subcommand)]
pub enum Command {
    /// Extract wishes history from the web cache
    History(history::HistoryArgs),
    /// Extract wishes history from the web cache - Refactor
    History2(history2::History2Args),

    /// Extract web cache data
    Data(data::DataArgs),

    /// Remote-Control Data and History
    Daemonize(daemon::DaemonArgs),
}

impl Command {
    #[inline]
    pub fn execute(&self) -> anyhow::Result<Vec<String>> {
        match self {
            Self::History(args) => args.execute(),
            Self::History2(args) => args.execute(),
            Self::Data(args) => args.execute(),
            Self::Daemonize(args) => args.execute()
        }
    }
}
