mod steam;
use std::{path::PathBuf, sync::Mutex};

use tauri::Manager;

use crate::steam::SteamLibrary;

#[derive(Debug, serde::Serialize, Clone)]
struct Game {
    id: i32,
    name: String,
    path: PathBuf,
    install_type: String,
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
        .setup(|app| {
            app.manage(Mutex::new(State::default()));

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_installed_games, reset])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn reset(state: tauri::State<'_, Mutex<State>>) {
    let mut s = state.lock().unwrap();
    *s = State::default()
}

#[tauri::command]
fn get_installed_games(state: tauri::State<'_, Mutex<State>>) -> Result<Vec<Game>, String> {
    let mut s = state.lock().unwrap();

    if s.init_run {
        return Ok(s.games.clone());
    }

    s.steam_library.init();

    if s.steam_library.is_installed() {
        println!(
            "Steam installed at {}, checking library",
            s.steam_library
                .get_install_path()
                .unwrap()
                .into_os_string()
                .into_string()
                .unwrap()
        );
        let mut steam_games = s
            .steam_library
            .get_installed_games()
            .expect("Failed to scan steam games");
        s.games.append(&mut steam_games)
    }

    s.init_run = true;
    Ok(s.games.clone())
}
