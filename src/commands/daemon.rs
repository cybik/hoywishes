use std::env::args;
use std::io::{Cursor, Seek};
#[macro_use]
use rouille;

/*
use rouille::{Request, websocket};
use crate::commands;
use crate::commands::history;
use log_buffer::LogBuffer;
use crate::commands::Command::History;
*/
use rouille::Response;
use rouille::router;
use maud::html;

use strum::Display;
extern crate reqwest;
use colored::Colorize;

use std::path::PathBuf;
use clap::{Args, ValueEnum};
use json;
use crate::commands::history::{HistoryArgs, Mode};

// App Identifiers
const QAL: &str = "wishget";
const ORG: &str = "moe.launcher";
const WTT: &str = "A Gacha Wish Tracking Tool";

use std::io::{Read};
use log;
use log::LevelFilter;
use simplelog::{ColorChoice, CombinedLogger, Config, ConfigBuilder, TerminalMode, TermLogger, WriteLogger};
use log_buffer;
use crate::commands::data::DataArgs;

#[derive(Args)]
pub struct DaemonArgs {
    #[arg(short = 'g', long)]
    /// Path to the game installation
    pub game_path: PathBuf,
    #[arg(short = 'p', long, default_value_t = 6384)]
    /// Maximum number of URLs to return
    pub port: u16,
    #[arg(short = 'n', long, default_value_t = String::from("localhost"))]
    /// Maximum number of URLs to return
    pub hostname: String,

}

#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, ValueEnum, Display)]
pub enum Game {
    /// Genshin Impact
    #[strum(serialize = "yuanshen")]
    Genshin,

    /// Honkai: Star Rail
    #[strum(serialize = "hkrpg")]
    HSR,

    #[strum(serialize = "auto")]
    Autodetect,

    /// Unsupported
    Unsupported,
}

impl DaemonArgs {
    fn generate_addr(&self) -> String {
        let mut target : String = self.hostname.clone();
        target.push(':');
        target.push_str(self.port.to_string().as_str());
        eprintln!("http://{target}/history/html");
        return target;
    }
    fn init_logger(&self, cur: Cursor<Vec<u8>>) {
        let _ = CombinedLogger::init(
            vec![
                TermLogger::new(
                    LevelFilter::Info,
                    ConfigBuilder::new()
                        .set_time_level(LevelFilter::Off)
                        .set_max_level(LevelFilter::Off)
                        .build(),
                    TerminalMode::Mixed,
                    ColorChoice::Auto
                ),
                WriteLogger::new(
                    LevelFilter::Info,
                    Config::default(),
                    cur
                )
            ]
        );
    }

    fn get_history(copy_path: PathBuf) -> String {
        //let mut history : History
        //let mut response_str : String = String::from("");
        let history_result = HistoryArgs {
            game_path: copy_path.clone(),
            max_return_num: 1,
            open_url: false,
            reverse_order: false,
            url_mode: Mode::History
        }.execute();
        match history_result {
            Ok(res) => {
                return res[0].clone();
                /*for result_str in res {
                    // Giving ALL. Fix this.
                    response_str += result_str.as_str();
                    response_str += "\r\n";
                }*/
            },
            Err(_) => {
                String::from("")
            }
        }
        //response_str
    }

    pub fn execute(&self) -> anyhow::Result<Vec<String>> {
        let mut target = Vec::with_capacity(1024);
        let mut cur : Cursor<Vec<u8>> = Cursor::new(target.clone());
        let copy_path : PathBuf = self.game_path.clone();
        self.init_logger(cur.clone());
        cur.read(&mut target).expect("oops").to_string();
        eprintln!("{}\n---", "Starting Daemon".bold().green());
        rouille::start_server(self.generate_addr(), move |request| {
            router!(request,
                (GET) (/) => {
                    eprintln!("oom");
                    Response::empty_404()
                },
                (GET) (/history/text) => {
                    eprintln!("moo");
                    let history = Self::get_history(copy_path.clone());
                    Response::text(format!("{history}"))
                },
                (GET) (/history/html) => {
                    eprintln!("moo");
                    let history = Self::get_history(copy_path.clone());
                    let history_log = format!("{history}#/log");
                    let quickhtml = html!{
                        html {
                            body {
                                h1 { "Target Links" }
                                ul {
                                    li {a
                                        href=(history)
                                        target="_blank"
                                        rel="noopener noreferrer" {
                                            "Basic"
                                        }
                                    }
                                    li {a
                                        href=(history_log)
                                        target="_blank"
                                        rel="noopener noreferrer" {
                                            "Direct Log"
                                        }
                                    }
                                }
                            }
                        }
                    };
                    Response::html(quickhtml.into_string())
                },
                (GET) (/data) => {
                    Response::text("Data Cache Preview is unimplemented for now")
                },
                (GET) (/data/run) => {
                    Response::text("Data Fetch Trigger is unimplemented for now")
                },
                _ => Response::empty_404()
            )
        });
        Ok(Vec::with_capacity(256))
    }
}