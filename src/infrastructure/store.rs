//! 本地配置持久化层：把连接、历史、片段、收藏与设置保存为 JSON 文件。
//! 配置文件位置遵循各平台约定（见 `dirs_data`）。

use crate::domain::model::Connection; // 引入连接配置类型
use anyhow::{Context, Result}; // 引入错误上下文
use serde::{Deserialize, Serialize}; // 引入 serde 序列化/反序列化派生宏
use std::io::Write; // 引入文件写入
use std::path::PathBuf; // 引入路径类型

/// 应用的全部可持久化状态。
#[derive(Clone, Serialize, Deserialize, Debug, Default)] // 派生：可克隆、可序列化、可调试、可默认
pub struct Store {
    // 顶层存储结构
    #[serde(default)] // 缺失字段时使用默认值（兼容旧配置）
    pub connections: Vec<Connection>, // 连接列表
    #[serde(default)] // 缺失字段时使用默认值
    pub history: Vec<String>, // SQL 执行历史
    #[serde(default)] // 缺失字段时使用默认值
    pub snippets: Vec<Snippet>, // 代码片段
    #[serde(default)] // 缺失字段时使用默认值
    pub favorites: Vec<String>, // 收藏项（对象名/连接 id）
    #[serde(default)] // 缺失字段时使用默认值
    pub dark_mode: bool, // 是否深色模式（旧字段，兼容用）
    #[serde(default)] // 缺失字段时使用默认值
    pub settings: Settings, // 应用设置
} // 结构体结束

/// 一条可复用的 SQL 代码片段。
#[derive(Clone, Serialize, Deserialize, Debug)] // 派生：可克隆、可序列化、可调试
pub struct Snippet {
    // 片段结构体
    pub name: String, // 片段名称
    pub sql: String,  // 片段内容（SQL 文本）
} // 结构体结束

/// 应用级设置项。
#[derive(Clone, Serialize, Deserialize, Debug)] // 派生：可克隆、可序列化、可调试
pub struct Settings {
    // 设置结构体
    #[serde(default = "default_true")] // 缺失时使用 default_true
    pub confirm_delete: bool, // 删除前是否二次确认
    #[serde(default = "default_page")] // 缺失时使用 default_page
    pub page_size: usize, // 每页显示行数
    #[serde(default)] // 缺失时使用默认值
    pub auto_commit: bool, // 是否自动提交
    #[serde(default = "default_zoom")] // 缺失时使用 default_zoom
    pub tree_zoom: f32, // 对象树缩放比例
    #[serde(default)] // 缺失时使用默认值
    pub theme: String, // 主题 key
} // 结构体结束

impl Default for Settings {
    // 为 Settings 提供默认实现
    fn default() -> Self {
        // 返回默认设置
        Settings {
            confirm_delete: true,
            page_size: 200,
            auto_commit: true,
            tree_zoom: 1.0,
            theme: String::new(),
        } // 各字段默认值
    } // default 结束
} // impl 结束
fn default_true() -> bool {
    // serde 默认值函数：布尔默认 true
    true // 返回 true
} // 结束
fn default_page() -> usize {
    // serde 默认值函数：每页 200 行
    200 // 返回 200
} // 结束
fn default_zoom() -> f32 {
    // serde 默认值函数：缩放系数 1.0
    1.0 // 返回 1.0
} // 结束

impl Store {
    // 为 Store 实现读写方法
    /// 返回配置目录路径，并确保其存在。
    pub fn dir() -> PathBuf {
        // 计算并创建配置目录
        let base = dirs_data(); // 计算平台相关目录
        let _ = crate::infrastructure::fsutil::create_private_dir(&base); // 创建目录并收紧权限
        base // 返回目录路径
    } // dir 结束
    /// 返回配置文件的完整路径。
    pub fn path() -> PathBuf {
        // 计算配置文件路径
        Self::dir().join("navicat-rs.json") // 目录 + 固定文件名
    } // path 结束
    /// 从磁盘读取配置；文件不存在或解析失败时返回默认值。
    pub fn load() -> Self {
        // 载入配置
        let path = Self::path(); // 配置文件路径
        let raw = match std::fs::read_to_string(&path) {
            // 读取文件内容
            Ok(s) => {
                // 读取成功
                crate::infrastructure::fsutil::restrict_file_permissions(&path); // 修复旧版本可能留下的宽松权限
                s // 读取内容
            } // 块结束
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Store::default(), // 首次启动
            Err(_) => return Store::default(), // 其它读取错误
        }; // match 结束
        let mut store: Store = match serde_json::from_str(&raw) {
            // 解析 JSON
            Ok(s) => s, // 解析成功
            Err(_) => {
                // 解析失败：保留损坏文件现场，避免随后保存时彻底覆盖
                let _ = std::fs::copy(&path, path.with_extension("json.corrupt")); // 保留损坏副本
                return Store::default(); // 返回默认值
            } // 分支结束
        }; // match 结束
        store.sanitize(); // 限幅异常配置值
        #[cfg(windows)] // 旧配置可能是明文，需要主动迁移为 DPAPI 密文
        let mut legacy_plaintext = false; // 是否存在旧的明文密码
        for c in &mut store.connections {
            // 处理连接密码
            if !c.save_password {
                // 用户选择不保存密码
                c.password.clear(); // 清空
            } else if crate::infrastructure::secrets::is_protected(&c.password) {
                // 受保护密文
                c.password =
                    crate::infrastructure::secrets::unprotect(&c.password).unwrap_or_default();
            // 解密；损坏则清空
            } else if !c.password.is_empty() {
                // 旧版本的明文密码
                #[cfg(windows)] // Windows 可立即加密迁移
                {
                    // 语句
                    legacy_plaintext = true; // 标记需要写回
                } // 分支结束
            } // if 结束
        } // for 结束
        #[cfg(windows)] // 启动时完成旧明文迁移，而不是等下次手动保存
        if legacy_plaintext {
            // 需要迁移
            if let Err(e) = store.save() {
                // 写回加密后的 JSON
                eprintln!("navicat-rs: 旧密码迁移失败: {e}"); // 记录错误但不阻断启动
            } // if 结束
        } // if 结束
        store // 返回配置
    } // load 结束
    /// 将配置美化后原子写回磁盘，并保留上一份配置备份。
    pub fn save(&self) -> Result<()> {
        // 保存配置
        let mut persisted = self.clone(); // 克隆后改写密码，不改内存状态
        for c in &mut persisted.connections {
            // 遍历连接
            if !c.save_password {
                // 不保存密码
                c.password.clear(); // 从落盘数据中移除
            } else if !c.password.is_empty() {
                // 需要保存密码
                c.password = crate::infrastructure::secrets::protect(&c.password)?;
                // 加密/平台保护
            } // if 结束
        } // for 结束
        let json = serde_json::to_string_pretty(&persisted)?; // 序列化
        let path = Self::path(); // 目标路径
        let dir = path.parent().context("配置路径没有父目录")?; // 配置目录
        std::fs::create_dir_all(dir)?; // 确保目录存在
        let stamp = std::time::SystemTime::now() // 生成唯一临时文件名
            .duration_since(std::time::UNIX_EPOCH) // 从 Unix 纪元起
            .map(|d| d.as_nanos()) // 纳秒
            .unwrap_or(0); // 失败时用 0
        let tmp = dir.join(format!(
            "navicat-rs.json.tmp-{}-{stamp}",
            std::process::id()
        )); // 临时文件
        let mut opts = std::fs::OpenOptions::new(); // 打开选项
        opts.write(true).create(true).truncate(true); // 写入模式
        #[cfg(unix)] // Unix：创建时即设 0600
        {
            // 语句
            use std::os::unix::fs::OpenOptionsExt; // 引入扩展
            opts.mode(0o600); // 仅当前用户可读写
        } // 分支结束
        let result = (|| -> Result<()> {
            // 写入临时文件
            let mut file = opts.open(&tmp)?; // 打开临时文件
            file.write_all(json.as_bytes())?; // 写入内容
            file.sync_all()?; // 确保落盘
            drop(file); // 关闭文件
            if path.exists() {
                // 已有配置
                let backup = path.with_extension("json.bak"); // 备份路径
                std::fs::copy(&path, &backup).ok(); // 尽力保留上一份配置
                crate::infrastructure::fsutil::restrict_file_permissions(&backup);
                // 备份同样只允许当前用户读取
            } // if 结束
            crate::infrastructure::fsutil::replace_file(&tmp, &path)?; // 原子替换已有配置
            crate::infrastructure::fsutil::restrict_file_permissions(&path); // 修复继承的权限
            Ok(()) // 成功
        })(); // 执行闭包
        if result.is_err() {
            // 失败时清理临时文件
            let _ = std::fs::remove_file(&tmp); // 忽略清理错误
        } // if 结束
        result // 返回结果
    } // save 结束
    fn sanitize(&mut self) {
        // 修复损坏或被手工篡改的配置值
        self.settings.page_size = self.settings.page_size.clamp(10, 5000); // 每页行数
        if !self.settings.tree_zoom.is_finite() {
            // 非有限值
            self.settings.tree_zoom = 1.0; // 复位
        } // if 结束
        self.settings.tree_zoom = self.settings.tree_zoom.clamp(0.7, 1.9); // 树缩放
        if self.history.len() > 50 {
            // 历史过长
            self.history.truncate(50); // 截断
        } // if 结束
    } // sanitize 结束
    /// 兼容旧调用点：失败时记录到标准错误，调用方仍可继续。
    pub fn save_ignore_error(&self) {
        // 保存且不传播错误
        if let Err(e) = self.save() {
            // 尝试保存
            eprintln!("navicat-rs: 配置保存失败: {e}"); // 写到标准错误
        } // if 结束
    } // save 结束
} // impl 结束

/// 计算跨平台配置目录。
fn dirs_data() -> PathBuf {
    // 依据平台返回配置目录
    // 跨平台配置目录：
    //  - Windows: %APPDATA%\navicat-rs
    //  - macOS:   ~/Library/Application Support/navicat-rs
    //  - Linux:   $XDG_CONFIG_HOME/navicat-rs 或 ~/.config/navicat-rs
    #[cfg(target_os = "windows")] // Windows 分支
    {
        // 语句
        if let Ok(p) = std::env::var("APPDATA") {
            // 读取 APPDATA 环境变量
            if !p.trim().is_empty() {
                // 非空
                return PathBuf::from(p).join("navicat-rs"); // 返回 %APPDATA%\navicat-rs
            } // if 结束
        } // if 结束
        if let Ok(p) = std::env::var("USERPROFILE") {
            // 旧环境兜底
            if !p.trim().is_empty() {
                // 非空
                return PathBuf::from(p)
                    .join("AppData")
                    .join("Roaming")
                    .join("navicat-rs"); // 用户配置目录
            } // if 结束
        } // if 结束
    } // windows 分支结束
    #[cfg(target_os = "macos")] // macOS 分支
    {
        // 语句
        if let Ok(home) = std::env::var("HOME") {
            // 读取 HOME 环境变量
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("navicat-rs"); // 返回标准应用支持目录
        } // if 结束
    } // macos 分支结束
    #[cfg(all(unix, not(target_os = "macos")))] // Linux 及其它 unix 分支
    {
        // 语句
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            // 优先 XDG_CONFIG_HOME
            return PathBuf::from(xdg).join("navicat-rs"); // 返回 XDG 配置目录
        } // if 结束
        if let Ok(home) = std::env::var("HOME") {
            // 其次 HOME
            return PathBuf::from(home).join(".config").join("navicat-rs"); // 返回 ~/.config/navicat-rs
        } // if 结束
    } // unix 分支结束
    std::env::temp_dir().join("navicat-rs-data") // 兜底：临时目录（避免当前目录可能被其他用户共享）
} // dirs_data 结束
