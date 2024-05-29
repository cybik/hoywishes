use std::path::PathBuf;
use std::process::abort;
use log::{error, info};
use crate::commands::consts;
use crate::commands::data::Game;
use crate::commands::history::Mode;
use crate::commands::providers::PullDataProvider;
use crate::url::build_data_url;

pub struct GenshinPullData {
    pub path: PathBuf
}
pub struct HSRPullData {
    pub path: PathBuf
}

fn hoyo_cache_dir() -> String {
    String::from("**/webCaches/**/Cache/Cache_Data/data_2")
}

fn print_data_url(prompt: &str, url: &String) {
    error!("{prompt}");
    let (_game, data_url, gacha_type) = build_data_url(url).unwrap();
    info!("{data_url}&gacha_type={gacha_type}");
}

fn print_history_url(prompt: &str, url: &String, game: Option<Game>) {
    eprint!("{prompt}");
    info!("{url}{}", match game {
        None => "", Some(the_game) => match the_game {
            Game::Genshin => "#/log",
            Game::HSR => "",
            Game::Unsupported => abort() // should never reach this.
        }
    });
}

fn get_filter(game_path: &PathBuf) -> String {
    game_path.to_str().unwrap().to_owned() + format!("/{}", hoyo_cache_dir()).as_str()
}

impl Default for GenshinPullData {
    fn default() -> Self {
        todo!()
    }
}

impl From<&PathBuf> for GenshinPullData {
    fn from(value: &PathBuf) -> Self {
        let default = Self::default();
        Self {
            path: value.clone()
        }
    }
}

impl PullDataProvider for GenshinPullData {
    fn print_url(prompt: &str, url: &String, mode: Mode) {
        match mode {
            Mode::History => {
                print_history_url(prompt, url, Some(Game::Genshin));
            },
            Mode::Data => {
                print_data_url(prompt, url);
            },
            Mode::All => {
                print_history_url("- ", url, Some(Game::Genshin));
                print_data_url("- " , url);
                error!("-------------"); // separator
            },
        }
    }

    fn filter_filesystem(game_path: &PathBuf) -> String {
        get_filter(game_path)
    }
}


impl Default for HSRPullData {
    fn default() -> Self {
        todo!()
    }
}

impl From<&PathBuf> for HSRPullData {
    fn from(value: &PathBuf) -> Self {
        let default = Self::default();
        Self {
            path: value.clone()
        }
    }
}

impl PullDataProvider for HSRPullData {
    fn print_url(prompt: &str, url: &String, mode: Mode) {
        match mode {
            Mode::History => {
                print_history_url(prompt, url, Some(Game::HSR));
            },
            Mode::Data => {
                print_data_url(prompt, url);
            },
            Mode::All => {
                print_history_url("- ", url, Some(Game::HSR));
                print_data_url("- " , url);
                error!("-------------"); // separator
            },
        }
    }

    fn filter_filesystem(game_path: &PathBuf) -> String {
        get_filter(game_path)
    }
}