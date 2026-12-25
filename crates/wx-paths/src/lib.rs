use std::path::PathBuf;

pub struct AppPaths {
    config_dir: PathBuf,
}

#[derive(Debug, thiserror::Error)]
#[error("cannot determine home directory")]
pub struct NoHome;

impl AppPaths {
    pub fn new() -> Result<Self, NoHome> {
        let home = dirs::home_dir().ok_or(NoHome)?;
        Ok(Self {
            config_dir: home.join("Library/Application Support/wxread-offline/config"),
        })
    }

    pub fn config_dir(&self) -> &std::path::Path {
        &self.config_dir
    }

    pub fn settings_file(&self) -> PathBuf {
        self.config_dir.join("settings.toml")
    }
}
