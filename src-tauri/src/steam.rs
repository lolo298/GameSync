use anyhow::{anyhow, Result};
use std::{fs, path::{Path, PathBuf}};

use winreg::{HKCU, HKLM};

use crate::Game;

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

    //{ key: "libraryfolders", value: Obj({"0": Obj({"apps": Obj({"228980": Str("343770015"), "250820": Str("5721031626")}), "contentid": Str("5780954215172331436"), "label": Str(""), "path": Str("C:\\Program Files (x86)\\Steam"), "time_last_update_verified": Str("1772267976"), "totalsize": Str("0"), "update_clean_bytes_tally": Str("2148861712")}), "1": Obj({"apps": Obj({"1030300": Str("8206193969"), "105600": Str("801432759"), "1141580": Str("341449849"), "1197260": Str("416222790"), "1216710": Str("3820814285"), "1229490": Str("3847538373"), "1241700": Str("104108096"), "1260520": Str("202741387"), "1281930": Str("206505497"), "1366540": Str("4671596534"), "1384020": Str("12444672"), "1397920": Str("403555968"), "1399720": Str("328743155"), "1451940": Str("1351511068"), "1454400": Str("226758747"), "1468260": Str("66094807"), "1476970": Str("315704599"), "1482860": Str("380327630"), "1628350": Str("0"), "1690730": Str("320975568"), "1690940": Str("199670327"), "1794680": Str("758291041"), "1796470": Str("6631464228"), "1801110": Str("442049137"), "1812820": Str("401395803"), "1827980": Str("187245109"), "1878910": Str("451958917"), "1988550": Str("145172443"), "2113850": Str("4137792737"), "2289450": Str("132589078"), "2302990": Str("384378195"), "2357570": Str("68620059612"), "2381620": Str("90317341"), "2547140": Str("287922195"), "2659900": Str("416230354"), "2763740": Str("132228216"), "2905170": Str("82086139"), "2919650": Str("151302560"), "3107330": Str("103305039"), "3135530": Str("35959507"), "3147430": Str("186866858"), "3187030": Str("161189728"), "3207930": Str("171374602"), "322170": Str("328394076"), "3226750": Str("149113720"), "3267900": Str("151560224"), "3361470": Str("121468687"), "3372980": Str("106591112"), "3606890": Str("157063128"), "367520": Str("5197398400"), "3694480": Str("234478788"), "3763830": Str("4518818765"), "3767740": Str("154998560"), "387290": Str("11058189790"), "3993510": Str("247243831"), "4009730": Str("628358316"), "4035270": Str("340147874"), "4038320": Str("462777827"), "420530": Str("770298580"), "427520": Str("5032109718"), "4302620": Str("311637123"), "431960": Str("660149815"), "466630": Str("2376293773"), "504210": Str("404906730"), "504230": Str("1164449173"), "526870": Str("27415722863"), "620980": Str("1654636498"), "734750": Str("268818057"), "837380": Str("1468185262"), "911430": Str("1234494290"), "977400": Str("630002907")}), "contentid": Str("6708985441649512040"), "label": Str(""), "path": Str("E:\\SteamLibrary"), "time_last_update_verified": Str("1773735063"), "totalsize": Str("890167619584"), "update_clean_bytes_tally": Str("2149495621")})}), bases: [] }

    fn init_libs_path(&mut self) -> Result<()>{
        if let Some(root) = &self.install_path {
            let root_vdf_path = Path::join(root, "steamapps\\libraryfolders.vdf");
            if root_vdf_path.exists() {
                let raw_data = fs::read_to_string(&root_vdf_path).expect("Failed to red libraryfolders.vdf");
                let vdf = keyvalues_parser::parse(&raw_data)?;

                for (_, value) in vdf.value.unwrap_obj().iter() {
                    let games = &value[0].get_obj().unwrap().0.get("apps").unwrap()[0].get_obj().unwrap().0;
                    println!("Found {} games in library", games.len());
                    let games = games.iter().map(|(id, _)| Game {
                        id: id.parse::<i32>().unwrap_or(0),
                        name: String::new(),
                        path: PathBuf::new(),
                        install_type: "steam".to_string(),
                    }).collect::<Vec<Game>>();
                    
                    let path = value[0].get_obj().unwrap().0.get("path").unwrap()[0].get_str().unwrap();
                    self.libraries.push(Library { path: PathBuf::from(path), games });
                    println!("Found steam library at {}", path);
                }
            }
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
        Ok(vec![])
    }
}
