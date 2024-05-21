use std::io::{Cursor};

//#[macro_use]
use rouille;

/*
use std::env::args;
use rouille::{Request, websocket};
use crate::commands;
use crate::commands::history;
use log_buffer::LogBuffer;
use crate::commands::Command::History;
use std::io::{Seek};
use crate::commands::data::DataArgs;
use log_buffer;
use json;

// App Identifiers
const QAL: &str = "wishget";
const ORG: &str = "moe.launcher";
*/

extern crate serde;
use serde::{Serialize};

use rouille::Response;
use rouille::router;
use maud::{html, PreEscaped, DOCTYPE};

use strum::Display;
extern crate reqwest;
use colored::Colorize;

use std::path::PathBuf;
use clap::{Args, ValueEnum};
use crate::commands::history::{HistoryArgs, Mode};

// App Identifiers
const WTT: &str = "A Gacha Wish Tracking Tool";

use std::io::{Read};
use log;
use log::LevelFilter;
use simplelog::{ColorChoice, CombinedLogger, Config, ConfigBuilder, TerminalMode, TermLogger, WriteLogger};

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

#[derive(Serialize)]
struct DaemonJsonOutStruct {
    url: String
}

impl DaemonArgs {
    fn generate_addr(&self) -> String {
        let mut target : String = self.hostname.clone();
        target.push(':');
        target.push_str(self.port.to_string().as_str());
        eprintln!("http://{target}/");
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

    fn get_json(incoming: String) {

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

    fn get_landing_html() -> PreEscaped<String> {
        html!{
            html {
                head {
                    (DOCTYPE)
                    title {
                        (WTT)
                    }
                    link
                        rel="stylesheet"
                        href="https://fonts.googleapis.com/css?family=Open+Sans"
                    ;
                    (PreEscaped("<style>body {font-family: \"Open Sans\", serif;}</style>"))
                }
                body {
                    h2 { "Data Commands" }
                    ul {
                        li {
                            h4 { "History" }
                            ul {
                                li {a
                                    href="/history/json"
                                    target="_blank"
                                    rel="noopener noreferrer" {
                                        "json"
                                    }
                                }
                                li {a
                                    href="/history/html"
                                    target="_blank"
                                    rel="noopener noreferrer" {
                                        "HTML"
                                    }
                                }
                                li {a
                                    href="/history/text"
                                    target="_blank"
                                    rel="noopener noreferrer" {
                                        "Text"
                                    }
                                }
                            }
                        }
                        li {
                            h4 { "Data" }
                            ul {
                                li { "unsupported" }
                            }
                        }
                    }
                }
            }
        }
    }

    fn get_html(history: String) -> PreEscaped<String> {
        html!{
            html {
                head {
                    (DOCTYPE)
                    title {
                        (WTT)
                    }
                    link
                        rel="stylesheet"
                        href="https://fonts.googleapis.com/css?family=Open+Sans"
                    ;
                    (PreEscaped("<style>body {font-family: \"Open Sans\", serif;}</style>"))
                    meta charset="utf-8";
                    meta id="historyurl" content=(history);
                }
                body {
                    h2 { "Target Links" }
                    ul {
                        li {a
                            href=(history)
                            target="_blank"
                            rel="noopener noreferrer" {
                                "Basic"
                            }
                        }
                        li {a
                            href=(history+"#/log")
                            target="_blank"
                            rel="noopener noreferrer" {
                                "Direct Log"
                            }
                        }
                    }
                    p {
                        input   type="button"
                                value="Copy Link to Clipboard"
                                onclick="navigator.clipboard.writeText(\
                                            document.getElementsByTagName('meta')\
                                                    .namedItem('historyurl')\
                                                    .content\
                                            );";
                    }
                    p {
                        input   type="button"
                                value="Reload wish URL"
                                onclick="window.location.reload();";
                    }
                }
            }
        }
    }

    pub fn execute(&self) -> anyhow::Result<Vec<String>> {
        let mut target = Vec::with_capacity(1024);
        let mut cur : Cursor<Vec<u8>> = Cursor::new(target.clone());
        let cpath : PathBuf = self.game_path.clone();
        self.init_logger(cur.clone());
        cur.read(&mut target).expect("oops").to_string();
        eprintln!("{}\n---", "Starting Daemon".bold().green());
        rouille::start_server(self.generate_addr(), move |request| {
            router!(request,
                (GET) (/) => {
                    Response::html(Self::get_landing_html())
                },
                (GET) (/history/json) => {
                    Response::json(&DaemonJsonOutStruct {url: Self::get_history(cpath.clone())})
                },
                (GET) (/history/text) => {
                    Response::text(Self::get_history(cpath.clone()))
                },
                (GET) (/history/html) => {
                    Response::html(Self::get_html(Self::get_history(cpath.clone())).into_string())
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
    }
}