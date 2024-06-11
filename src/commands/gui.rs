use std::path::PathBuf;
use std::process::abort;
//use lazy_static::lazy_static;
//use std::path::{Path, PathBuf};
use clap::{Args, ValueEnum};
//use dioxus::html::{rect, summary};
use log::{info, LevelFilter};
use simplelog::{ColorChoice, CombinedLogger, ConfigBuilder, TerminalMode, TermLogger};

use crate::commands::data::{DataArgs, Game};

//use url::{Url};

use native_dialog::{FileDialog/*, MessageDialog, MessageType*/};

use freya::prelude::*;
use strum::Display;
use crate::commands::consts::WTT;
use crate::commands::daemon::DaemonArgs;
use crate::commands::history::{HistoryArgs, Mode};

#[derive(Args)]
pub struct GuiArgs {
}

fn run_file_dialog() -> Option<PathBuf> {
    FileDialog::new()
        .set_title("Get Dir :: SIG")
        .set_location("${HOME}")
        .show_open_single_dir()
        .unwrap()
}

fn extract_path_from_signal(path_sig: Signal<Option<PathBuf>>) -> Option<PathBuf> {
    match path_sig() {
        Some(path) => {
            let pathed = path.to_str().unwrap();
            info!("Directory selected: {pathed}");
            Some(path)
        },
        None => {
            // noop
            None
        },
    }
}

fn run_history(game: Game, path: String) -> String {
    info!("History {}", path);
    let history_result = HistoryArgs {
        game_path: PathBuf::from(path),
        max_return_num: 1,
        open_url: false,
        reverse_order: false,
        url_mode: Mode::History
    }.execute();
    match history_result {
        Ok(res) => {
            return res[0].clone();
        },
        Err(_) => {
            String::from("")
        }
    }
}

fn run_data(game: Game, path: String) -> String {
    info!("Data {}", path);
    let data_result = DataArgs {
        game_path: PathBuf::from(path),
        ignore_cache: true,
        skip_write_cache: true,
        process_all_banners: true,
        known_url: String::from("")
    }.execute();
    match data_result {
        Ok(res) => {
            return res[0].clone();
        },
        Err(_) => {
            String::from("")
        }
    }
}

fn run_daemon(game: Game, path: String) -> String{
    info!("Daemon {}", path);
    let data_result = DaemonArgs {
        game_path: PathBuf::from(path),
        port: 6384,
        hostname: String::from("localhost")
    }.execute();
    match data_result {
        Ok(res) => {
            return res[0].clone();
        },
        Err(_) => {
            String::from("")
        }
    }

}
fn run_the_thing(function_type: FunctionType, game: Game, path: String) {
    match function_type {
        FunctionType::History => {
            info!("{}", run_history(game, path));
        },
        FunctionType::CacheData => {
            info!("{}", run_history(game, path));
            //run_data(game, path);
        },
        FunctionType::BackgroundDaemon => {
            info!("{}", run_history(game, path));
            //run_daemon(game,path);
        },
        FunctionType::Unsupported => {
            abort()
        }
    }
}

#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, ValueEnum, Display)]
pub enum FunctionType {
    /// History mode
    #[strum(serialize = "history")]
    History,

    /// Caching data mode
    #[strum(serialize = "cache")]
    CacheData,

    /// Run Background Daemon
    #[strum(serialize = "daemon")]
    BackgroundDaemon,


    /// Hell nah.
    Unsupported
}

fn freya() -> Element {
    let mut path_sig = use_signal(|| run_file_dialog() );
    let path = extract_path_from_signal(path_sig);
    let mut path_string = use_signal(||path.unwrap().display().to_string());

    let game_sel_values = use_hook(|| {
        vec![
            (Game::Genshin, "Genshin Impact"),
            (Game::HSR, "Honkai: Star Rail")
        ]
    });
    let function_values = use_hook(|| {
        vec![
            (FunctionType::History, "History"),
            (FunctionType::CacheData, "Cache Data"),
            (FunctionType::BackgroundDaemon, "Background Daemon")
        ]
    });
    let mut selected_dropdown = use_signal(|| game_sel_values[0].clone());
    let mut function_dropdown = use_signal(|| function_values[0].clone());
    //let mut snack_show = use_signal(|| false);
    rsx!(
        rect {
            height: "25%",
            width: "100%",
            main_align: "center",
            cross_align: "center",
            background: "rgb(0, 119, 182)",
            color: "white",
            shadow: "0 4 20 5 rgb(0, 0, 0, 80)",
            label {
                font_size: "25",
                font_weight: "bold",
                "Pick your poison"
            }
        }
        rect {
            height: "75%",
            width: "100%",
            main_align: "center",
            cross_align: "center",
            direction: "Vertical",
            opacity: "100%",
            rect {
                height: "20%",
                width: "100%",
                rect {
                    name: "path_select",
                    direction: "horizontal",
                    main_align: "justified",
                    cross_align: "justified",
                    rect {
                        width: "20%",
                        name: "path_select",
                        direction: "Vertical",
                        main_align: "start",
                        cross_align: "start",
                        background: "orange",
                        label {
                            "Target Path: "
                        }
                    }
                    rect {
                        width: "80%",
                        name: "path_string",
                        direction: "Vertical",
                        main_align: "end",
                        cross_align: "end",
                        background: "blue",
                        label {
                            "{path_string.read()}"
                        }
                    }
                }
                rect {
                    width: "100%",
                    name: "path_select",
                    direction: "horizontal",
                    main_align: "end",
                    cross_align: "center",
                    background: "red",
                    Button {
                        theme: theme_with!(
                            ButtonTheme {
                                margin: "0".into()
                            }
                        ),
                        onclick: move |_| {
                            path_sig.set(run_file_dialog().clone());
                            path_string.set(extract_path_from_signal(path_sig).unwrap().display().to_string());
                        },
                        label { "Change Target Directory" }
                    }
                }
            }

            rect {
                height: "10%",
                width: "100%",
                name: "game_select",
                direction: "horizontal",
                main_align: "justified",
                cross_align: "justified",
                background: "green",
                rect {
                    width: "20%",
                    name: "path_select",
                    direction: "Vertical",
                    main_align: "start",
                    cross_align: "start",
                    label {
                        "Game"
                    }
                }
                rect {
                    width: "80%",
                    name: "path_string",
                    direction: "Vertical",
                    main_align: "end",
                    cross_align: "end",
                    Dropdown {
                        value: selected_dropdown.read().1,
                        for ch in game_sel_values {
                            DropdownItem {
                                value: ch.1,
                                onclick: {
                                    to_owned![ch];
                                    move |_| {
                                        selected_dropdown.set(ch.clone());
                                        //info!("{ch.1}");
                                    }
                                },
                                label { "{ch.1}" }
                            }
                        }
                    }
                }
            }
            rect {
                height: "10%",
                width: "100%",
                name: "function_select",
                direction: "horizontal",
                main_align: "justified",
                cross_align: "justified",
                background: "#58d68d",
                rect {
                    width: "20%",
                    name: "path_select",
                    direction: "Vertical",
                    main_align: "start",
                    cross_align: "start",
                    label {
                        "Tool Mode"
                    }
                }
                rect {
                    width: "80%",
                    name: "path_string",
                    direction: "Vertical",
                    main_align: "end",
                    cross_align: "end",
                    Dropdown {
                        value: function_dropdown.read().1,
                        for ch in function_values {
                            DropdownItem {
                                value: ch.1,
                                onclick: {
                                    to_owned![ch];
                                    move |_| {
                                        function_dropdown.set(ch.clone());
                                        //info!("{ch.1}");
                                    }
                                },
                                label { "{ch.1}" }
                            }
                        }
                    }
                }
            }
            rect {
                name: "the_rest",
                direction: "Vertical",
                main_align: "center",
                cross_align: "center",
                Button {
                    onclick: move |_| {
                        run_the_thing(
                            function_dropdown.read().0,
                            selected_dropdown.read().0,
                            path_string.read().to_string()
                        );
                        //snack_show.toggle();
                    },
                    label { "Run the shit" }
                }
            }
            /*
            SnackBar {
                show: snack_show,
                label {
                    "Get fuuuuuuuuuucked"
                }
            }
            */
        }
    )
}

impl GuiArgs {
    fn init_logger(&self) {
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
                )
            ]
        );
    }

    pub fn execute(&self) -> anyhow::Result<Vec<String>> {
        self.init_logger();

        launch_with_props(freya, WTT, (600.0, 600.0));

        Ok(Vec::new())
    }
}