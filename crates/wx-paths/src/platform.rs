use std::path::{Path, PathBuf};

use crate::PathsError;

pub(crate) struct PlatformBaseDirs {
    pub config_root: PathBuf,
    pub cache_root: PathBuf,
    pub state_root: PathBuf,
    pub logs_root: PathBuf,
}

impl PlatformBaseDirs {
    pub(crate) fn resolve(_home: &Path) -> Result<Self, PathsError> {
        #[cfg(target_os = "macos")]
        {
            Ok(Self {
                config_root: _home.join("Library/Application Support/wxread/config"),
                cache_root: _home.join("Library/Caches/wxread"),
                state_root: _home.join("Library/Application Support/wxread/state"),
                logs_root: _home.join("Library/Logs/wxread"),
            })
        }

        #[cfg(target_os = "linux")]
        {
            let config_root = dirs::config_dir()
                .ok_or(PathsError::NoConfig)?
                .join("wxread");
            let cache_root = dirs::cache_dir().ok_or(PathsError::NoCache)?.join("wxread");
            let state_root = dirs::state_dir()
                .or_else(dirs::data_local_dir)
                .or_else(dirs::data_dir)
                .ok_or(PathsError::NoState)?
                .join("wxread");
            let logs_root = state_root.join("logs");
            Ok(Self {
                config_root,
                cache_root,
                state_root,
                logs_root,
            })
        }

        #[cfg(target_os = "windows")]
        {
            let config_root = absolute_env_path("APPDATA")
                .or_else(dirs::config_dir)
                .ok_or(PathsError::NoConfig)?
                .join("wxread");
            let local_data = absolute_env_path("LOCALAPPDATA")
                .or_else(dirs::data_local_dir)
                .ok_or(PathsError::NoState)?
                .join("wxread");
            let state_root = local_data.join("state");
            let logs_root = local_data.join("logs");
            Ok(Self {
                config_root,
                cache_root: local_data,
                state_root,
                logs_root,
            })
        }

        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        {
            // Fallback: use XDG-like conventions
            let config_root = dirs::config_dir()
                .ok_or(PathsError::NoConfig)?
                .join("wxread");
            let cache_root = dirs::cache_dir().ok_or(PathsError::NoCache)?.join("wxread");
            let state_root = dirs::state_dir()
                .or_else(dirs::data_local_dir)
                .or_else(dirs::data_dir)
                .ok_or(PathsError::NoState)?
                .join("wxread");
            let logs_root = state_root.join("logs");
            Ok(Self {
                config_root,
                cache_root,
                state_root,
                logs_root,
            })
        }
    }
}

#[cfg(windows)]
pub(crate) fn absolute_env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}
