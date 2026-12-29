/**
 * @author : Ahmad Odeh 
 * @about  : this is like fastfetch but for chess
 * 
 * 
 * 
 */


use image::imageops::FilterType;
use serde::Deserialize;
use chrono::{DateTime, Local};

const API: &str = "https://api.chess.com/pub/player";
const SIZE: u32 = 48; 


#[derive(Deserialize, Debug)]
struct Stats {
    chess_rapid: Option<Mode>,
    chess_blitz: Option<Mode>,
    chess_bullet: Option<Mode>,
}

#[derive(Deserialize, Debug)]
struct Mode {
    last: Rating,
    record: Record,
}

#[derive(Deserialize, Debug)]
struct Rating {
    rating: u32, // "u 32?" no i am 19
}

#[derive(Deserialize, Debug)]
struct Record {
    win: u32,
    loss: u32,
    draw: u32,
}

#[derive(Deserialize, Debug)]
struct Profile{
    avatar: Option<String>,
    name: Option<String>,
    followers: u32,
    last_online: u64,
    joined: u64,
    league: Option<String>,
    player_id: u64,
    country: String,
}

#[derive(Deserialize, Debug)]
struct Country {
    name: String,
}




// unix -> local time
fn get_time(timestamp : u64) -> String {
    if let Some(utc_dt) = DateTime::from_timestamp(timestamp as i64, 0) {
        let local_dt: DateTime<Local> = utc_dt.into();
        return local_dt.format("%Y-%m-%d %H:%M:%S").to_string();
    }
    else {
        "Invalid timestamp !".to_string()
    }
}



fn fetch_stats(username: &str) -> Result<Stats, ureq::Error> {
    ureq::get(&format!("{API}/{username}/stats"))
        .header("User-Agent", "chessfetch")
        .call()?
        .body_mut()
        .read_json()
}

fn fetch_profile(username: &str) -> Result<Profile, ureq::Error> {
    ureq::get(&format!("{API}/{username}"))
        .header("User-Agent", "chessfetch")
        .call()?
        .body_mut()
        .read_json()
}

fn fetch_country(url: &str) -> Result<Country, ureq::Error> {
    ureq::get(url)
        .header("User-Agent", "chessfetch")
        .call()?
        .body_mut()
        .read_json()
}

fn fetch_picture(url: &str) -> Result<Vec<u8>, ureq::Error> {
    ureq::get(url)
        .header("User-Agent", "chessfetch")
        .call()?
        .body_mut()
        .read_to_vec()
}



fn avatar_lines(bytes: &[u8]) -> Result<Vec<String>, image::ImageError> {
    let picture = image::load_from_memory(bytes)?
        .resize_to_fill(SIZE, SIZE, FilterType::Lanczos3)
        .unsharpen(0.6, 1)
        .adjust_contrast(12.0)
        .to_rgb8();

    let mut lines = Vec::new();
    for y in (0..SIZE).step_by(2) {
        let mut line = String::new();
        for x in 0..SIZE {
            let [r1, g1, b1] = picture.get_pixel(x, y).0;
            let [r2, g2, b2] = picture.get_pixel(x, y + 1).0;
            line += &format!("\x1b[38;2;{r1};{g1};{b1}m\x1b[48;2;{r2};{g2};{b2}m▀");
        }
        line += "\x1b[0m";
        lines.push(line);
    }
    Ok(lines)
}

fn mode_line(name: &str, mode: &Option<Mode>) -> String {
    match mode {
        Some(m) => {
            let r = &m.record;
            format!(
                "{name:<10} \x1b[1m{:>5}\x1b[0m   \x1b[32m{}W\x1b[0m \x1b[31m{}L\x1b[0m \x1b[90m{}D\x1b[0m",
                m.last.rating, r.win, r.loss, r.draw
            )
        }
        None => format!("{name:<10} \x1b[90mnot played\x1b[0m"),
    }
}

fn stats_lines(username: &str, stats: &Stats, profile: &Profile) -> Result<Vec<String>,ureq::Error> {
    Ok(vec![
        format!("\x1b[1;33m♟ {username}\x1b[0m"),
        "─────────────────────────".to_string(),
        format!("{:<10} \x1b[1m{:>5}\x1b[0m", "Name", profile.name.as_deref().unwrap_or("")), // idk if i should remove it or not
        format!("{:<10} \x1b[1m{:>5}\x1b[0m", "Country", fetch_country(&profile.country)?.name),
        format!("{:<10} \x1b[1m{:>5}\x1b[0m", "League", profile.league.as_deref().unwrap_or("no leagues")),
        mode_line("Rapid", &stats.chess_rapid),
        mode_line("Blitz", &stats.chess_blitz),
        mode_line("Bullet", &stats.chess_bullet),
        format!("{:<10} \x1b[1m{:>5}\x1b[0m", "Followers", profile.followers),
        format!("{:<10} \x1b[1m{:>5}\x1b[0m", "Joined", get_time(profile.joined)),
        format!("{:<10} \x1b[1m{:>5}\x1b[0m", "Last", get_time(profile.last_online)),
        format!("{:<10} \x1b[1m{:>5}\x1b[0m", "ID", profile.player_id),
    ])
}

fn print_side_by_side(left: &[String], right: &[String]) {
    let top = left.len().saturating_sub(right.len()) / 2; 

    println!();
    for (i, picture) in left.iter().enumerate() {
        let text = if i >= top { right.get(i - top) } else { None };
        match text {
            Some(text) => println!("  {picture}   {text}"),
            None => println!("  {picture}"),
        }
    }
    println!();
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let username = match std::env::args().nth(1) {
    Some(name) => name.to_lowercase(),
    None => {
        println!("usage: chessfetch <username>");
        return Ok(());
    }
};

    let profile = fetch_profile(&username)?;
    let stats = fetch_stats(&username)?;

    let picture = profile
        .avatar
        .as_deref()
        .and_then(|url| fetch_picture(url).ok())
        .unwrap_or_else(|| include_bytes!("default.png").to_vec());

    print_side_by_side(&avatar_lines(&picture)?, &stats_lines(&username, &stats,&profile)?);
    Ok(())
}
