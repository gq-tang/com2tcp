use std::{fs, path::Path};

use serde::de::DeserializeOwned;
pub struct PathSplitter {
    dir: String,
    file_name: String,
}

impl PathSplitter {
    pub fn new(path: &str, default_dir: &str) -> Self {
        let dir = Path::new(path)
            .parent()
            .unwrap_or(Path::new(default_dir))
            .to_string_lossy()
            .to_string();
        let file_name = Path::new(path)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        Self { dir, file_name }
    }

    pub fn dir(&self) -> String {
        self.dir.clone()
    }

    pub fn file_name(&self) -> String {
        self.file_name.clone()
    }
}

pub fn init_config<T>(cfg_path: &str) -> T
where
    T: DeserializeOwned + Default,
{
    let content = match fs::read_to_string(cfg_path) {
        Ok(content) => content,
        Err(e) => {
            println!("read config file failed: {}", e);
            return T::default();
        }
    };

    let cfg = match toml::from_str(&content) {
        Ok(cfg) => cfg,
        Err(e) => {
            println!("parse config file failed: {}", e);
            return T::default();
        }
    };

    cfg
}
