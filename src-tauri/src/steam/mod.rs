mod libraryfolders;

use anyhow::{anyhow, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};

use winreg::{HKCU, HKLM};

use crate::{
    steam::libraryfolders::LibraryFoldersVdf,
    Game,
};

struct Library {
    path: PathBuf,
    games: Vec<Game>,
}

pub struct SteamLibrary {
    init: bool,
    install_path: Option<PathBuf>,
    libraries: Vec<Library>,
}

impl Default for SteamLibrary {
    fn default() -> Self {
        SteamLibrary {
            init: false,
            install_path: None,
            libraries: Vec::new(),
        }
    }
}

impl SteamLibrary {
    pub fn init(&mut self) {
        self.init_install_path().expect("Failed to init steam path");
        self.init_libs_path().expect("Failed to init libs path");
        self.init = true;
    }

    fn init_install_path(&mut self) -> Result<()> {
        if cfg!(windows) {
            let current_steam = HKCU
                .open_subkey("Software\\Valve\\Steam")
                .or_else(|_| HKLM.open_subkey("Software\\Valve\\Steam"))?;

            let path: String = current_steam.get_value("SteamPath")?;

            self.install_path = Some(PathBuf::from(path));
            Ok(())
        } else {
            Err(anyhow!("Unsupported OS"))
        }
    }

    fn init_libs_path(&mut self) -> Result<()> {
        if let Some(root) = &self.install_path {
            // Read initial libraryfolders.vdf to get all steam library paths
            let root_vdf_path = Path::join(root, "steamapps\\libraryfolders.vdf");
            let library_folders = LibraryFoldersVdf::from_vdf(&root_vdf_path)?;

            for lib in library_folders.libraries {
                println!("Found steam library at {}", lib.path.display());
                let mut library = Library {
                    path: PathBuf::from(&lib.path),
                    games: Vec::new(),
                };
                
                let games = &mut library.games;
                for id in &lib.apps {                    
                    let mut game = Game {
                        id: id.parse::<i32>().unwrap_or(0),
                        name: String::new(),
                        path: PathBuf::new(),
                        install_type: "steam".to_string(),
                    };
                    
                    // Read each game's appmanifest.acf to get the game name and install path
                    if let Some(manifest_path) =
                        Path::join(&library.path, format!("steamapps/appmanifest_{}.acf", id)).to_str()
                    {
                        if let Ok(manifest_data) = fs::read_to_string(manifest_path) {
                            let manifest_vdf = keyvalues_parser::parse(&manifest_data)?;
                            for (k, v) in manifest_vdf.value.unwrap_obj().iter() {
                                if k == "installdir" {
                                    if let Some(path) = v[0].get_str() {
                                        game.path = PathBuf::from(&library.path).join("steamapps").join("common").join(path);
                                    }
                                }
                                if k == "name" && game.name.is_empty() {
                                    if let Some(name) = v[0].get_str() {
                                        game.name = name.to_string();
                                    }
                                }
                            }
                        }
                    }

                    println!("Game name for id {}: {}", id, game.name);
                    games.push(game);
                }

                self.libraries.push(library);
            }

            println!("Finished scanning steam libraries");
        }
        Ok(())
    }

    pub fn get_install_path(&self) -> Option<PathBuf> {
        if let Some(path) = &self.install_path {
            Some(path.clone())
        } else {
            None
        }
    }

    pub fn is_installed(&self) -> bool {
        if cfg!(windows) && self.init {
            if let Some(path) = &self.install_path {
                path.exists()
            } else {
                false
            }
        } else {
            false
        }
    }

    pub fn get_installed_games(&self) -> Result<Vec<Game>> {
        let mut games = Vec::new();
        for lib in &self.libraries {
            games.extend(lib.games.clone());
        }

        Ok(games)
    }
}
