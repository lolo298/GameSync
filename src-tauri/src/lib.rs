mod steam;
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

use tauri::{plugin, Manager};

use crate::steam::SteamLibrary;

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
struct Game {
    id: i32,
    name: String,
    path: PathBuf,
    install_type: String,
    saves: Vec<Save>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
struct Save {
    path: String,
    os: String,
    root: String,
}

impl Game {
    fn display_os_save(&self) -> Option<String> {
        println!("Saves for {} on {}", self.name, std::env::consts::OS);
        let os_mapped = match std::env::consts::OS {
            "windows" => "Windows",
            "macos" => "OS X",
            "linux" => "Linux",
            _ => "Linux",
        };

        let saves_for_os = self.saves.iter().find(|s| s.os == os_mapped);
        if let Some(save) = saves_for_os {
            Some(PathBuf::from(self.expand_path(&save.root)).join(save.path.clone()).to_str().unwrap_or("").to_string())
        } else {
            None
        }
    }
    fn expand_path(&self, path: &str) -> String {
        // Path from format "{{P|appdata}}\Local\GameName\Saves" to "C:\Users\Username\AppData\Local\GameName\Saves"
        match path.to_lowercase().as_str() {
            "{{p|game}}" => self.path.to_str().unwrap_or("").to_string(),
            "{{p|steam}}" | "{{p|steamlibrary}}" => self
                .path
                .parent()
                .unwrap_or(Path::new(""))
                .to_str()
                .unwrap_or("")
                .to_string(),
            "{{p|localappdata}}" => {
                if let Some(local_appdata) = dirs::data_local_dir() {
                    local_appdata.to_str().unwrap_or("").to_string()
                } else {
                    path.to_string()
                }
            }
            "{{p|userprofile\\appdata\\locallow}}" => {
                if let Some(local_appdata) = dirs::data_local_dir() {
                    local_appdata
                        .parent()
                        .unwrap_or(Path::new(""))
                        .join("LocalLow")
                        .to_str()
                        .unwrap_or("")
                        .to_string()
                } else {
                    path.to_string()
                }
            }
            "{{p|appdata}}" => {
                if let Some(appdata) = dirs::data_dir() {
                    appdata.to_str().unwrap_or("").to_string()
                } else {
                    path.to_string()
                }
            }
            "{{p|userprofile}}" | "{{p|osxhome}}" | "{{p|linuxhome}}" => {
                if let Some(home) = dirs::home_dir() {
                    home.to_str().unwrap_or("").to_string()
                } else {
                    path.to_string()
                }
            }
            "{{p|userprofile\\documents}}" => {
                if let Some(documents) = dirs::document_dir() {
                    documents.to_str().unwrap_or("").to_string()
                } else {
                    path.to_string()
                }
            }
            _ => path.to_string(),
        }
    }
}

#[derive(Default)]
struct State {
    init_run: bool,
    games: Vec<Game>,
    steam_library: SteamLibrary,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .setup(|app| {
            app.manage(Mutex::new(State::default()));

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_installed_games, reset, get_game_saves])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn reset(state: tauri::State<'_, Mutex<State>>) {
    let mut s = state.lock().unwrap();
    *s = State::default()
}

#[tauri::command]
async fn get_installed_games(state: tauri::State<'_, Mutex<State>>) -> Result<Vec<Game>, String> {
    {
        let s = state.lock().unwrap();
        if s.init_run {
            return Ok(s.games.clone());
        }
    }

    let mut steam_library = SteamLibrary::default();

    steam_library.init().await;

    let mut steam_games = Vec::new();
    if steam_library.is_installed() {
        println!(
            "Steam installed at {}, checking library",
            steam_library
                .get_install_path()
                .unwrap()
                .into_os_string()
                .into_string()
                .unwrap()
        );
        steam_games = steam_library
            .get_installed_games()
            .expect("Failed to scan steam games");
    }

    let mut s = state.lock().unwrap();
    s.steam_library = steam_library;
    s.games.append(&mut steam_games);
    s.init_run = true;
    Ok(s.games.clone())
}

#[tauri::command]
fn get_game_saves(game: Game) -> Option<String> {
    game.display_os_save()
}