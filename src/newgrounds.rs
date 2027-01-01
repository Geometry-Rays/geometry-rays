use base64::{Engine, engine::general_purpose::STANDARD};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;
use ureq::Agent;

const SONG_INFO_API: &str = "https://games.lncvrt.xyz/api/newgrounds/info/";

pub struct SongInfo {
    pub id: String,
    pub name: String,
    pub author_id: String,
    pub author: String,
    pub size_mb: String,
    pub url: String,
}

pub struct CachedSong {
    pub id: String,
    pub name: String,
    pub author: String,
    pub path: PathBuf,
}

pub fn newgrounds_songs_dir(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("newgrounds_songs")
}

pub fn is_valid_song_id(song_id: &str) -> bool {
    !song_id.is_empty() && song_id.len() <= 16 && song_id.bytes().all(|b| b.is_ascii_digit())
}

fn load_cached_song(songs_dir: &Path, song_id: &str) -> Option<CachedSong> {
    let path = songs_dir.join(format!("{song_id}.mp3"));
    if !path.is_file() {
        return None;
    }

    let info_text = std::fs::read_to_string(songs_dir.join(format!("{song_id}.txt"))).ok()?;
    let fields: Vec<&str> = info_text.trim_end().splitn(6, ';').collect();
    if fields.len() != 6 {
        return None;
    }

    let name = String::from_utf8(STANDARD.decode(fields[1]).ok()?).ok()?;
    let author = String::from_utf8(STANDARD.decode(fields[3]).ok()?).ok()?;

    Some(CachedSong {
        id: song_id.to_string(),
        name,
        author,
        path,
    })
}

pub fn get_newgrounds_song(song_id: &str) -> Result<SongInfo, String> {
    let config = Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(2)))
        .timeout_global(Some(Duration::from_secs(5)))
        .build();

    let agent: Agent = config.into();
    let url = format!("{SONG_INFO_API}{song_id}");

    let body = agent
        .get(&url)
        .call()
        .map_err(|_| "Could not fetch song info".to_string())?
        .body_mut()
        .read_to_string()
        .map_err(|_| "Could not fetch song info".to_string())?;

    let json: serde_json::Value = serde_json::from_str(&body)
        .map_err(|_| "Could not read song info".to_string())?;

    let text = |key: &str| -> Result<String, String> {
        json.get(key)
            .and_then(|value| value.as_str())
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .ok_or_else(|| "Could not read song info".to_string())
    };

    let number = |key: &str| -> Result<String, String> {
        json.get(key)
            .filter(|value| value.is_number())
            .map(|value| value.to_string())
            .ok_or_else(|| "Could not read song info".to_string())
    };

    Ok(SongInfo {
        id: number("id")?,
        name: text("name")?,
        author_id: number("authorId")?,
        author: text("authorName")?,
        size_mb: number("sizeMb")?,
        url: text("downloadUrl")?,
    })
}

fn download_newgrounds_song(songs_dir: &Path, song_id: &str) -> Result<CachedSong, String> {
    let info = get_newgrounds_song(song_id)?;

    let config = Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_global(Some(Duration::from_secs(120)))
        .build();
    let agent: Agent = config.into();

    let audio = agent
        .get(&info.url)
        .call()
        .map_err(|_| "Could not download song".to_string())?
        .body_mut()
        .with_config()
        .limit(200 * 1024 * 1024)
        .read_to_vec()
        .map_err(|_| "Could not read song data".to_string())?;

    std::fs::create_dir_all(songs_dir)
        .map_err(|_| "Could not create newgrounds_songs folder".to_string())?;

    let path = songs_dir.join(format!("{song_id}.mp3"));
    let partial_path = songs_dir.join(format!("{song_id}.mp3.part"));
    std::fs::write(&partial_path, &audio)
        .map_err(|_| "Could not save song".to_string())?;
    std::fs::rename(&partial_path, &path)
        .map_err(|_| "Could not save song".to_string())?;

    let info_text = format!(
        "{};{};{};{};{};{}\n",
        info.id,
        STANDARD.encode(&info.name),
        info.author_id,
        STANDARD.encode(&info.author),
        info.size_mb,
        info.url,
    );
    let mut info_file = std::fs::File::create(songs_dir.join(format!("{song_id}.txt")))
        .map_err(|_| "Could not save song info".to_string())?;
    info_file
        .write_all(info_text.as_bytes())
        .map_err(|_| "Could not save song info".to_string())?;

    Ok(CachedSong {
        id: song_id.to_string(),
        name: info.name,
        author: info.author,
        path,
    })
}

pub fn ensure_newgrounds_song(songs_dir: &Path, song_id: &str) -> Result<CachedSong, String> {
    if !is_valid_song_id(song_id) {
        return Err("Invalid song ID".to_string());
    }

    if let Some(cached) = load_cached_song(songs_dir, song_id) {
        return Ok(cached);
    }

    download_newgrounds_song(songs_dir, song_id)
}

pub fn song_file_path(songs_dir: &Path, song: &str, song_type: i32) -> Result<String, String> {
    if song_type == 1 {
        let cached = ensure_newgrounds_song(songs_dir, song)?;
        Ok(cached.path.to_string_lossy().into_owned())
    } else {
        Ok(song.to_string())
    }
}

pub fn downloaded_song_label(songs_dir: &Path, song_id: &str) -> Option<String> {
    if !is_valid_song_id(song_id) {
        return None;
    }
    load_cached_song(songs_dir, song_id).map(|song| format!("{} by {}", song.name, song.author))
}

pub fn level_song_id(level_data: &str) -> Option<String> {
    let metadata = level_data.split(";;;").next()?;
    let mut song_id = None;
    let mut is_newgrounds = false;

    for pair in metadata.split(';') {
        match pair.split_once(':') {
            Some(("song", value)) => song_id = Some(value.to_string()),
            Some(("song_type", "1")) => is_newgrounds = true,
            _ => {}
        }
    }

    song_id.filter(|id| is_newgrounds && is_valid_song_id(id))
}

pub fn spawn_song_download(
    songs_dir: PathBuf,
    song_id: String,
    sender: crossbeam::channel::Sender<Result<CachedSong, String>>,
) {
    std::thread::spawn(move || {
        let _ = sender.send(ensure_newgrounds_song(&songs_dir, &song_id));
    });
}
