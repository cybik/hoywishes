use std::path::PathBuf;
//use lazy_static::lazy_static;
//use std::path::{Path, PathBuf};
use clap::Args;
//use dioxus::html::{rect, summary};
use log::{info, LevelFilter};
use simplelog::{ColorChoice, CombinedLogger, ConfigBuilder, TerminalMode, TermLogger};

use crate::commands::data::Game;

//use url::{Url};

use native_dialog::{FileDialog/*, MessageDialog, MessageType*/};

use freya::prelude::*;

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
            (0, "History"),
            (1, "Cache Data"),
            (2, "Background Daemon")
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
                height: "10%",
                width: "100%",
                name: "path_select",
                direction: "horizontal",
                main_align: "justified",
                cross_align: "justified",
                label {
                    "Target Path: "
                }
                label {
                    "{path_string.read()}"
                }
                Button {
                    onclick: move |_| {
                        path_sig.set(run_file_dialog().clone());
                        path_string.set(extract_path_from_signal(path_sig).unwrap().display().to_string());
                    },
                    label { "Change Target Directory" }
                }
            }
            rect {
                height: "10%",
                width: "100%",
                name: "game_select",
                direction: "horizontal",
                main_align: "justified",
                cross_align: "justified",
                label {
                    "Game"
                }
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
            rect {
                height: "10%",
                width: "100%",
                name: "function_select",
                direction: "horizontal",
                main_align: "justified",
                cross_align: "justified",
                label {
                    "Tool Mode"
                }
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
            Button {
                onclick: move |_| {
                    info!("GFY");
                    //snack_show.toggle();
                },
                label { "Run the shit" }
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

        launch(
            freya
        );

        Ok(Vec::new())
    }
}