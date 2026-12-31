//! 本地配置持久化层：把连接、历史、片段、收藏与设置保存为 JSON 文件。
//! 配置文件位置遵循各平台约定（见 `dirs_data`）。

use anyhow::{Context, Result}; // 引入模块 anyhow::
pub use navicat_domain::model::{Settings, Snippet, StoreData}; // 引入模块 navicat_domain::model::
use std::io::Write; // 引入模块 std::io::Write
use std::path::PathBuf; // 引入模块 std::path::PathBuf

/// 本地配置读写门面（复用 `navicat_domain::StoreData`）。
pub struct Store; // 定义结构体 Store

impl Store { // 实现方法或特征
    /// 返回配置目录路径，并确保其存在。
    pub fn dir() -> PathBuf { // 定义公开函数 dir
        let base = dirs_data(); // 绑定变量 base
        let _ = crate::fsutil::create_private_dir(&base); // 绑定变量 _
        base // 执行语句
    } // 结束代码块

    /// 返回配置文件的完整路径。
    pub fn path() -> PathBuf { // 定义公开函数 path
        Self::dir().join("navicat-rs.json") // 执行语句
    } // 结束代码块

    /// 从磁盘读取配置；文件不存在或解析失败时返回默认值。
    pub fn load() -> StoreData { // 定义公开函数 load
        let path = Self::path(); // 绑定变量 path
        let raw = match std::fs::read_to_string(&path) { // 绑定变量 raw
            Ok(s) => { // 返回成功结果
                crate::fsutil::restrict_file_permissions(&path); // 字段/参数 crate
                s // 执行语句
            } // 结束代码块
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return StoreData::default(), // 返回错误结果
            Err(_) => return StoreData::default(), // 返回错误结果
        }; // 结束代码块
        let mut store: StoreData = match serde_json::from_str(&raw) { // 声明可变变量 store
            Ok(s) => s, // 返回成功结果
            Err(_) => { // 返回错误结果
                let _ = std::fs::copy(&path, path.with_extension("json.corrupt")); // 绑定变量 _
                return StoreData::default(); // 返回结果
            } // 结束代码块
        }; // 结束代码块
        store.sanitize(); // 执行语句
        #[cfg(windows)] // 条件编译属性
        let mut legacy_plaintext = false; // 声明可变变量 legacy_plaintext
        for c in &mut store.connections { // 遍历循环
            if !c.save_password { // 条件判断
                c.password.clear(); // 执行语句
            } else if crate::secrets::is_protected(&c.password) { // 否则若满足条件
                c.password = crate::secrets::unprotect(&c.password).unwrap_or_default(); // 赋值 c.password
            } else if !c.password.is_empty() { // 否则若满足条件
                #[cfg(windows)] // 条件编译属性
                { // 开始代码块
                    legacy_plaintext = true; // 赋值 legacy_plaintext
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        #[cfg(windows)] // 条件编译属性
        if legacy_plaintext { // 条件判断
            if let Err(e) = Self::save(&store) { // 模式匹配条件分支
                eprintln!("navicat-rs: 旧密码迁移失败: {e}"); // 输出控制台信息
            } // 结束代码块
        } // 结束代码块
        store // 执行语句
    } // 结束代码块

    /// 将配置美化后原子写回磁盘，并保留上一份配置备份。
    pub fn save(data: &StoreData) -> Result<()> { // 定义公开函数 save
        let mut persisted = data.clone(); // 声明可变变量 persisted
        for c in &mut persisted.connections { // 遍历循环
            if !c.save_password { // 条件判断
                c.password.clear(); // 执行语句
            } else if !c.password.is_empty() { // 否则若满足条件
                c.password = crate::secrets::protect(&c.password)?; // 赋值 c.password
            } // 结束代码块
        } // 结束代码块
        let json = serde_json::to_string_pretty(&persisted)?; // 绑定变量 json
        let path = Self::path(); // 绑定变量 path
        let dir = path.parent().context("配置路径没有父目录")?; // 绑定变量 dir
        std::fs::create_dir_all(dir)?; // 字段/参数 std
        let stamp = std::time::SystemTime::now() // 绑定变量 stamp
            .duration_since(std::time::UNIX_EPOCH) // 调用方法 duration_since
            .map(|d| d.as_nanos()) // 映射转换值
            .unwrap_or(0); // 调用方法 unwrap_or
        let tmp = dir.join(format!( // 绑定变量 tmp
            "navicat-rs.json.tmp-{}-{stamp}", // 执行语句
            std::process::id() // 字段/参数 std
        )); // 执行语句
        let mut opts = std::fs::OpenOptions::new(); // 声明可变变量 opts
        opts.write(true).create(true).truncate(true); // 执行语句
        #[cfg(unix)] // 条件编译属性
        { // 开始代码块
            use std::os::unix::fs::OpenOptionsExt; // 引入模块 std::os::unix::fs::OpenOptionsExt
            opts.mode(0o600); // 执行语句
        } // 结束代码块
        let result = (|| -> Result<()> { // 绑定变量 result
            let mut file = opts.open(&tmp)?; // 声明可变变量 file
            file.write_all(json.as_bytes())?; // 错误向上传播
            file.sync_all()?; // 错误向上传播
            drop(file); // 调用 drop
            if path.exists() { // 条件判断
                let backup = path.with_extension("json.bak"); // 绑定变量 backup
                std::fs::copy(&path, &backup).ok(); // 字段/参数 std
                crate::fsutil::restrict_file_permissions(&backup); // 字段/参数 crate
            } // 结束代码块
            crate::fsutil::replace_file(&tmp, &path)?; // 字段/参数 crate
            crate::fsutil::restrict_file_permissions(&path); // 字段/参数 crate
            Ok(()) // 返回成功结果
        })(); // 执行语句
        if result.is_err() { // 条件判断
            let _ = std::fs::remove_file(&tmp); // 绑定变量 _
        } // 结束代码块
        result // 执行语句
    } // 结束代码块

    /// 兼容旧调用点：失败时记录到标准错误，调用方仍可继续。
    pub fn save_ignore_error(data: &StoreData) { // 定义公开函数 save_ignore_error
        if let Err(e) = Self::save(data) { // 模式匹配条件分支
            eprintln!("navicat-rs: 配置保存失败: {e}"); // 输出控制台信息
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 计算跨平台配置目录。
fn dirs_data() -> PathBuf { // 定义函数 dirs_data
    #[cfg(target_os = "windows")] // 条件编译属性
    { // 开始代码块
        if let Ok(p) = std::env::var("APPDATA") { // 模式匹配条件分支
            if !p.trim().is_empty() { // 条件判断
                return PathBuf::from(p).join("navicat-rs"); // 返回结果
            } // 结束代码块
        } // 结束代码块
        if let Ok(p) = std::env::var("USERPROFILE") { // 模式匹配条件分支
            if !p.trim().is_empty() { // 条件判断
                return PathBuf::from(p) // 返回结果
                    .join("AppData") // 调用方法 join
                    .join("Roaming") // 调用方法 join
                    .join("navicat-rs"); // 调用方法 join
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    #[cfg(target_os = "macos")] // 条件编译属性
    { // 开始代码块
        if let Ok(home) = std::env::var("HOME") { // 模式匹配条件分支
            return PathBuf::from(home) // 返回结果
                .join("Library") // 调用方法 join
                .join("Application Support") // 调用方法 join
                .join("navicat-rs"); // 调用方法 join
        } // 结束代码块
    } // 结束代码块
    #[cfg(all(unix, not(target_os = "macos")))] // 条件编译属性
    { // 开始代码块
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") { // 模式匹配条件分支
            return PathBuf::from(xdg).join("navicat-rs"); // 返回结果
        } // 结束代码块
        if let Ok(home) = std::env::var("HOME") { // 模式匹配条件分支
            return PathBuf::from(home).join(".config").join("navicat-rs"); // 返回结果
        } // 结束代码块
    } // 结束代码块
    std::env::temp_dir().join("navicat-rs-data") // 字段/参数 std
} // 结束代码块

/// 计算跨平台默认导出目录。
pub fn default_export_dir() -> PathBuf { // 定义公开函数 default_export_dir
    let d = home_dir() // 绑定变量 d
        .map(|p| p.join("Documents").join("navicat-rs")) // 映射转换值
        .unwrap_or_else(|| PathBuf::from(".").join("navicat-rs")); // 调用方法 unwrap_or_else
    let _ = crate::fsutil::create_private_dir(&d); // 绑定变量 _
    d // 执行语句
} // 结束代码块

fn home_dir() -> Option<PathBuf> { // 定义函数 home_dir
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        if let Some(p) = std::env::var_os("USERPROFILE") { // 模式匹配条件分支
            if !p.is_empty() { // 条件判断
                return Some(PathBuf::from(p)); // 返回结果
            } // 结束代码块
        } // 结束代码块
        let drive = std::env::var_os("HOMEDRIVE")?; // 绑定变量 drive
        let path = std::env::var_os("HOMEPATH")?; // 绑定变量 path
        let mut full = PathBuf::from(drive); // 声明可变变量 full
        full.push(path); // 执行语句
        return Some(full); // 返回结果
    } // 结束代码块
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        std::env::var_os("HOME").map(PathBuf::from) // 字段/参数 std
    } // 结束代码块
} // 结束代码块

pub fn default_export_path() -> String { // 定义公开函数 default_export_path
    default_export_dir() // 调用 default_export_dir
        .join("export.csv") // 调用方法 join
        .to_string_lossy() // 调用方法 to_string_lossy
        .to_string() // 类型/字符串转换
} // 结束代码块

pub fn default_backup_path() -> String { // 定义公开函数 default_backup_path
    default_export_dir() // 调用 default_export_dir
        .join("backup.sqlite") // 调用方法 join
        .to_string_lossy() // 调用方法 to_string_lossy
        .to_string() // 类型/字符串转换
} // 结束代码块
