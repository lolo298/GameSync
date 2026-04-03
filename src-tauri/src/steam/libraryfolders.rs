use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::Result;

pub struct LibraryFoldersVdf {
    pub libraries: Vec<LibraryVdf>,
}

#[allow(dead_code)]
pub struct LibraryVdf {
    pub apps: Vec<String>,
    pub content_id: String,
    pub label: String,
    pub path: PathBuf,
    pub time_last_update_verified: String,
    pub total_size: String,
    pub update_clean_bytes_tally: String,
}

impl LibraryFoldersVdf {
    pub fn new() -> Self {
        Self {
            libraries: Vec::new(),
        }
    }

    pub fn from_vdf(path: &Path) -> Result<Self> {
        let mut library_folders = Self::new();

        if path.exists() {
            let raw_data = fs::read_to_string(path).expect("Failed to red libraryfolders.vdf");
            let vdf = keyvalues_parser::parse(&raw_data)?;
            for (_, value) in vdf.value.unwrap_obj().iter() {
                let apps = &value[0].get_obj().unwrap().0.get("apps").unwrap()[0]
                    .get_obj()
                    .unwrap()
                    .0;
                let apps = apps
                    .iter()
                    .map(|(k, _)| k.to_string())
                    .collect::<Vec<String>>();

                let content_id = value[0].get_obj().unwrap().0.get("contentid").unwrap()[0]
                    .get_str()
                    .unwrap();
                let label = value[0].get_obj().unwrap().0.get("label").unwrap()[0]
                    .get_str()
                    .unwrap();
                let path = value[0].get_obj().unwrap().0.get("path").unwrap()[0]
                    .get_str()
                    .unwrap();
                let time_last_update_verified = value[0]
                    .get_obj()
                    .unwrap()
                    .0
                    .get("time_last_update_verified")
                    .unwrap()[0]
                    .get_str()
                    .unwrap();
                let total_size = value[0].get_obj().unwrap().0.get("totalsize").unwrap()[0]
                    .get_str()
                    .unwrap();
                let update_clean_bytes_tally = value[0]
                    .get_obj()
                    .unwrap()
                    .0
                    .get("update_clean_bytes_tally")
                    .unwrap()[0]
                    .get_str()
                    .unwrap();

                library_folders.libraries.push(LibraryVdf {
                    apps,
                    content_id: content_id.to_string(),
                    label: label.to_string(),
                    path: PathBuf::from(path),
                    time_last_update_verified: time_last_update_verified.to_string(),
                    total_size: total_size.to_string(),
                    update_clean_bytes_tally: update_clean_bytes_tally.to_string(),
                });
            }
        }

        Ok(library_folders)
    }
}
