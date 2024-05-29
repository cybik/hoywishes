use std::path::PathBuf;
use crate::commands::data::Game;
use crate::commands::history::Mode;

pub mod hoyoverse;
//pub mod kuro;

pub trait PullDataProvider {
    fn print_url(prompt: &str, url: &String, mode: Mode);

    fn filter_filesystem(game_path: &PathBuf) -> String;
}

pub fn get_handler(buf: &PathBuf, game: Option<Game>) -> &dyn PullDataProvider {
    // right now, always genshin for testing
    match game {
        None => "", Some(the_game) => match the_game {
            Game::Genshin => hoyoverse::GenshinPullData{path},
            Game::HSR => hoyoverse::HSRPullData(buf),
            //Game::WuWa => "",
            Game::Unsupported => ""
        }
    }
}