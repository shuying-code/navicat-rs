//! 本地配置持久化层：把连接、历史、片段、收藏与设置保存为 JSON 文件。
//! 配置文件位置遵循各平台约定（见 `dirs_data`）。

use anyhow::{Context, Result};
pub use navicat_domain::model::{Settings, Snippet, StoreData};
use std::io::Write;
use std::path::PathBuf;

/// 本地配置读写门面（复用 `navicat_domain::StoreData`）。
pub struct Store;

impl Store {
    /// 返回配置目录路径，并确保其存在。
    pub fn dir() -> PathBuf {
        let base = dirs_data();
        let _ = crate::fsutil::create_private_dir(&base);
        base
    }

    /// 返回配置文件的完整路径。
    pub fn path() -> PathBuf {
        Self::dir().join("navicat-rs.json")
    }

    /// 从磁盘读取配置；文件不存在或解析失败时返回默认值。
    pub fn load() -> StoreData {
        let path = Self::path();
        let raw = match std::fs::read_to_string(&path) {
            Ok(s) => {
                crate::fsutil::restrict_file_permissions(&path);
                s
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return StoreData::default(),
            Err(_) => return StoreData::default(),
        };
        let mut store: StoreData = match serde_json::from_str(&raw) {
            Ok(s) => s,
            Err(_) => {
                let _ = std::fs::copy(&path, path.with_extension("json.corrupt"));
                return StoreData::default();
            }
        };
        store.sanitize();
        #[cfg(windows)]
        let mut legacy_plaintext = false;
        for c in &mut store.connections {
            if !c.save_password {
                c.password.clear();
            } else if crate::secrets::is_protected(&c.password) {
                c.password = crate::secrets::unprotect(&c.password).unwrap_or_default();
            } else if !c.password.is_empty() {
                #[cfg(windows)]
                {
                    legacy_plaintext = true;
                }
            }
        }
        #[cfg(windows)]
        if legacy_plaintext {
            if let Err(e) = Self::save(&store) {
                eprintln!("navicat-rs: 旧密码迁移失败: {e}");
            }
        }
        store
    }

    /// 将配置美化后原子写回磁盘，并保留上一份配置备份。
    pub fn save(data: &StoreData) -> Result<()> {
        let mut persisted = data.clone();
        for c in &mut persisted.connections {
            if !c.save_password {
                c.password.clear();
            } else if !c.password.is_empty() {
                c.password = crate::secrets::protect(&c.password)?;
            }
        }
        let json = serde_json::to_string_pretty(&persisted)?;
        let path = Self::path();
        let dir = path.parent().context("配置路径没有父目录")?;
        std::fs::create_dir_all(dir)?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp = dir.join(format!(
            "navicat-rs.json.tmp-{}-{stamp}",
            std::process::id()
        ));
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let result = (|| -> Result<()> {
            let mut file = opts.open(&tmp)?;
            file.write_all(json.as_bytes())?;
            file.sync_all()?;
            drop(file);
            if path.exists() {
                let backup = path.with_extension("json.bak");
                std::fs::copy(&path, &backup).ok();
                crate::fsutil::restrict_file_permissions(&backup);
            }
            crate::fsutil::replace_file(&tmp, &path)?;
            crate::fsutil::restrict_file_permissions(&path);
            Ok(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        result
    }

    /// 兼容旧调用点：失败时记录到标准错误，调用方仍可继续。
    pub fn save_ignore_error(data: &StoreData) {
        if let Err(e) = Self::save(data) {
            eprintln!("navicat-rs: 配置保存失败: {e}");
        }
    }
}

/// 计算跨平台配置目录。
fn dirs_data() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(p) = std::env::var("APPDATA") {
            if !p.trim().is_empty() {
                return PathBuf::from(p).join("navicat-rs");
            }
        }
        if let Ok(p) = std::env::var("USERPROFILE") {
            if !p.trim().is_empty() {
                return PathBuf::from(p)
                    .join("AppData")
                    .join("Roaming")
                    .join("navicat-rs");
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("navicat-rs");
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            return PathBuf::from(xdg).join("navicat-rs");
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".config").join("navicat-rs");
        }
    }
    std::env::temp_dir().join("navicat-rs-data")
}

/// 计算跨平台默认导出目录。
pub fn default_export_dir() -> PathBuf {
    let d = home_dir()
        .map(|p| p.join("Documents").join("navicat-rs"))
        .unwrap_or_else(|| PathBuf::from(".").join("navicat-rs"));
    let _ = crate::fsutil::create_private_dir(&d);
    d
}

fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        if let Some(p) = std::env::var_os("USERPROFILE") {
            if !p.is_empty() {
                return Some(PathBuf::from(p));
            }
        }
        let drive = std::env::var_os("HOMEDRIVE")?;
        let path = std::env::var_os("HOMEPATH")?;
        let mut full = PathBuf::from(drive);
        full.push(path);
        return Some(full);
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}

pub fn default_export_path() -> String {
    default_export_dir()
        .join("export.csv")
        .to_string_lossy()
        .to_string()
}

pub fn default_backup_path() -> String {
    default_export_dir()
        .join("backup.sqlite")
        .to_string_lossy()
        .to_string()
}
