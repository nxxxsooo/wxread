use std::path::{Path, PathBuf};

use crate::ContextError;

pub struct AccountContext {
    pub account_id: String,
    pub base_wxid: String,
    db_root: PathBuf,
    key: Option<[u8; 32]>,
}

impl AccountContext {
    pub fn resolve(data_dir: &Path, key: Option<&str>) -> Result<Self, ContextError> {
        let dir = data_dir.canonicalize()?;
        let db_root = dir.join("db_storage");
        if !db_root.metadata()?.is_dir() {
            return Err(ContextError::NoAccount(
                "--data-dir must contain a db_storage directory".into(),
            ));
        }
        let account_id = dir
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| ContextError::NoAccount("invalid --data-dir".into()))?
            .to_owned();
        let base_wxid = wx_keychain::account_id::canonical_base_for_account_dir(&account_id);
        Ok(Self {
            account_id,
            base_wxid,
            db_root,
            key: key.map(parse_raw_key).transpose()?,
        })
    }

    pub fn open_all(&self) -> Result<wx_db::WechatDb, ContextError> {
        match self.key {
            Some(key) => Ok(wx_db::WechatDb::open_encrypted(&self.db_root, key)?),
            None => Ok(wx_db::WechatDb::open(&self.db_root)?),
        }
    }

    pub fn open_core(&self) -> Result<wx_db::WechatDb, ContextError> {
        match self.key {
            Some(key) => Ok(wx_db::WechatDb::open_encrypted_core(&self.db_root, key)?),
            None => Ok(wx_db::WechatDb::open_core(&self.db_root)?),
        }
    }
}

fn parse_raw_key(value: &str) -> Result<[u8; 32], ContextError> {
    let mut key = [0; 32];
    hex::decode_to_slice(value, &mut key).map_err(|_| ContextError::InvalidKey)?;
    Ok(key)
}
