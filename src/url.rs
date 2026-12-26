use std::path::Path;

use crate::commands::data::Game;

use url::{Url};

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn parse_wishes_urls_bytes(data: &[u8]) -> (Vec<String>, Option<Game>) {
    let urls = data
        .rsplit(|&b| b == b'\n')
        .filter_map(|line| {
            line.split(|&b| b == 0)
                .find(|part| part.starts_with(b"1/0/"))
                .and_then(|part| part.strip_prefix(b"1/0/"))
        })
        .filter(|url| contains_bytes(url, b"gacha-v") && contains_bytes(url, b"index.html"))
        .map(|url| String::from_utf8_lossy(url).into_owned())
        .collect::<Vec<String>>();

    let game = urls
        .first()
        .map(|first| get_game(&Url::parse(first.as_str()).expect("Could not parse.")));

    (urls, game)
}

/// Try to parse wishes URLs from the given data_2 file path
///
/// Return values from most recent to the oldest cached URL
pub fn parse_wishes_urls(data_path: impl AsRef<Path>) -> anyhow::Result<(Vec<String>, Option<Game>)> {
    let data = std::fs::read(data_path)?;
    Ok(parse_wishes_urls_bytes(&data))
}

fn get_game(_url : &Url) -> Game {
    if _url.path().contains("hkrpg") {
        return Game::HSR;
    } else if _url.path().contains("genshin") {
        return Game::Genshin;
    }
    return Game::Unsupported;
}

pub fn build_data_url(history_url: impl AsRef<str>) -> Option<(Game, String, String)> {
    let Some(query) = history_url.as_ref().split("/index.html?").last() else {
        return None;
    };
    match Url::parse(history_url.as_ref()) {
        Ok(base_url) => {
            #[inline]
            fn get_gacha_type<'a>(query: &'a str, key: &str) -> Option<&'a str> {
                // Split arguments string by key get request
                query.split(key)

                    // Take second value (something&key=[value]&something)
                    .nth(1)

                    // And split this value again by & and take the first part
                    // If there weren't & - then we'll get the value itself.
                    // Otherwise only needed query value
                    .and_then(|value| value.split('&').next())
            }
            match get_game(&base_url) {
                Game::Genshin => get_gacha_type(query, "init_type=")
                    .map(|value| (Game::Genshin, format!("https://hk4e-api-os.hoyoverse.com/gacha_info/api/getGachaLog?{query}"), String::from(value))),

                Game::HSR => get_gacha_type(query, "default_gacha_type=")
                    .map(|value| (Game::HSR, format!("https://api-os-takumi.mihoyo.com/common/gacha_record/api/getGachaLog?{query}"), String::from(value))),

                Game::Unsupported => {
                    panic!("Unsupported game. FOH.")
                }
            }
        }
        Err(_) => {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_wishes_urls_bytes;
    use crate::commands::data::Game;

    fn ref_parse(data: &[u8]) -> Vec<String> {
        let data = String::from_utf8_lossy(data);
        let urls_meta = data
            .split('\n')
            .rev()
            .filter_map(|url| url.split('\0').find(|part| part.starts_with("1/0/")))
            .filter_map(|url| url.strip_prefix("1/0/"))
            .map(|url| url.to_string())
            .collect::<Vec<String>>();
        urls_meta
            .iter()
            .filter(|line| line.contains("gacha-v") && line.contains("index.html"))
            .map(|url| url.to_string())
            .collect()
    }

    #[test]
    fn byte_scan_matches_reference_with_binary_garbage() {
        let mut buf = Vec::new();
        buf.extend_from_slice(&[0xFF, 0xFE, 0x80, b'\n', 0]);
        buf.extend_from_slice(b"1/0/https://static.example.com/ignored.png\0\n");
        buf.extend_from_slice(
            b"\xFF\x001/0/https://webstatic-sea.hoyoverse.com/genshin/event/e20190909gacha-v2/index.html?init_type=301\0\n",
        );
        buf.extend_from_slice(
            b"\x001/0/https://webstatic-sea.hoyoverse.com/hkrpg/event/e20211215gacha-v2/index.html?default_gacha_type=11\0\n",
        );

        let (urls, game) = parse_wishes_urls_bytes(&buf);
        assert_eq!(urls, ref_parse(&buf));
        assert_eq!(urls.len(), 2);
        assert!(matches!(game, Some(Game::HSR)));
    }
}
