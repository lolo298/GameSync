mod libraryfolders;

use anyhow::{anyhow, Result};
use http_cache_reqwest::{CACacheManager, Cache, CacheMode, HttpCache, HttpCacheOptions};
use regex::Regex;
use reqwest;
use reqwest::Client;
use reqwest_middleware::ClientBuilder;
use std::{
    fs,
    path::{Path, PathBuf},
};

use winreg::{HKCU, HKLM};

use crate::{steam::libraryfolders::LibraryFoldersVdf, Game, Save};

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

struct LoggerCacheMiddleware {
    cache: Cache<CACacheManager>,
}

impl LoggerCacheMiddleware {
    fn new() -> Self {
        LoggerCacheMiddleware {
            cache: Cache(HttpCache {
                mode: CacheMode::Default,
                manager: CACacheManager::new(std::env::temp_dir().join("http_cache"), false),
                options: HttpCacheOptions::default(),
            }),
        }
    }
}

// TODO: Rewrite a custom middleware for caching with CaCache
#[async_trait::async_trait]
impl reqwest_middleware::Middleware for LoggerCacheMiddleware {
    async fn handle(
        &self,
        req: reqwest::Request,
        extensions: &mut http::Extensions,
        next: reqwest_middleware::Next<'_>,
    ) -> reqwest_middleware::Result<reqwest::Response> {
        println!("Request URL: {}", req.url());

        // Edit the response Cache-Control header to ensure it is cacheable before passing it to the cache middleware
        let mut res = next.run(req, extensions).await?;

        if let Some(cache_control) = res.headers().get("Cache-Control") {
            println!(
                "Cache-Control header: {}",
                cache_control.to_str().unwrap_or("")
            );
            let new_cache_control = cache_control
                .to_str()
                .unwrap_or("")
                .replace("no-cache", "max-age=3600");
            res.headers_mut()
                .insert("Cache-Control", new_cache_control.parse().unwrap());
        }

        Ok(res)
    }
}
impl SteamLibrary {
    pub async fn init(&mut self) {
        self.init_install_path().expect("Failed to init steam path");
        self.init_libs_path()
            .await
            .expect("Failed to init libs path");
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

    async fn init_libs_path(&mut self) -> Result<()> {
        let client = ClientBuilder::new(Client::new())
            // .with(LoggerCacheMiddleware::new())
            .build();

        let mut throttle = RequestThrottle::new(10000); // 10 second delay between requests to avoid hitting rate limits Thanks PCGW !!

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
                        saves: Vec::new(),
                    };

                    // Read each game's appmanifest.acf to get the game name and install path
                    if let Some(manifest_path) =
                        Path::join(&library.path, format!("steamapps/appmanifest_{}.acf", id))
                            .to_str()
                    {
                        if let Ok(manifest_data) = fs::read_to_string(manifest_path) {
                            let manifest_vdf = keyvalues_parser::parse(&manifest_data)?;
                            for (k, v) in manifest_vdf.value.unwrap_obj().iter() {
                                if k == "installdir" {
                                    if let Some(path) = v[0].get_str() {
                                        game.path = PathBuf::from(&library.path)
                                            .join("steamapps")
                                            .join("common")
                                            .join(path);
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

                    throttle.throttle().await;
                    let mut res = client
                    .get(&format!("https://www.pcgamingwiki.com/w/api.php?action=parse&format=json&page={}&prop=wikitext", game.name))
                    .send()
                    .await?;
                    let mut status = res.status().as_u16();

                    while status != 200 {
                        println!(
                            "Failed to fetch wiki data for {}: HTTP {}, retrying in 10 seconds...",
                            game.name, status
                        );
                        throttle.throttle().await;
                        res = client
                            .get(&format!("https://www.pcgamingwiki.com/w/api.php?action=parse&format=json&page={}&prop=wikitext", game.name))
                            .send()
                            .await?;
                        status = res.status().as_u16();
                    }

                    if status != 200 {
                        println!(
                            "Failed to fetch wiki data for {}: HTTP {}",
                            game.name,
                            res.status()
                        );
                        continue;
                    }

                    let wiki_info = res.json::<serde_json::Value>().await?;

                    println!("{:?}", wiki_info);

                    let wiki_text = wiki_info["parse"]["wikitext"]["*"].as_str().unwrap_or("");
                    let r = Regex::new(r"\{\{Game data/saves\|(?P<OS>Windows|OS X|Linux)\|(?P<path>(?P<root>\{\{.*?\}\})?(?P<save_path>.*?))\}\}").unwrap();

                    for caps in r.captures_iter(wiki_text) {
                        let os = caps.name("OS").unwrap().as_str().to_string();
                        let path = caps.name("save_path").unwrap().as_str().to_string();
                        let root = caps.name("root").map(|m| m.as_str().to_string());
                        let save = Save {
                            os,
                            path,
                            root: root.unwrap_or_default(),
                        };
                        game.saves.push(save);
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

struct RequestThrottle {
    last_request: std::time::Instant,
    delay: std::time::Duration,
}

impl RequestThrottle {
    fn new(delay_ms: u64) -> Self {
        RequestThrottle {
            last_request: std::time::Instant::now() - std::time::Duration::from_millis(delay_ms),
            delay: std::time::Duration::from_millis(delay_ms),
        }
    }

    async fn throttle(&mut self) {
        let now = std::time::Instant::now();
        if now.duration_since(self.last_request) < self.delay {
            let wait_time = self.delay - now.duration_since(self.last_request);
            println!(
                "Throttling request, waiting for {} ms",
                wait_time.as_millis()
            );
            tokio::time::sleep(wait_time).await;
        }
        self.last_request = std::time::Instant::now();
    }
}
