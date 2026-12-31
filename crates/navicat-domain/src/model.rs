//! 数据模型层：定义数据库引擎种类、连接配置、数据库对象、列与查询结果等核心结构体。
//! 这些类型既用于程序的运行时内存状态，也用于 JSON 持久化（通过 serde 派生）。

use egui::Color32;
use serde::{Deserialize, Serialize};

/// 交互界面单次查询最多加载的行数，避免大结果集耗尽老设备内存。
pub const UI_ROW_LIMIT: usize = 5_000;

/// 支持的数据库引擎种类枚举。
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum DbKind {
    Sqlite,
    MySql,
    MariaDb,
    PostgreSql,
    Oracle,
    SqlServer,
    MongoDb,
    Redis,
    Snowflake,
    Dameng,
    Odbc,
}

impl DbKind {
    /// 返回全部引擎种类（用于新建连接时的下拉列表）。
    pub fn all() -> Vec<DbKind> {
        vec![
            DbKind::MySql,
            DbKind::MariaDb,
            DbKind::PostgreSql,
            DbKind::Oracle,
            DbKind::SqlServer,
            DbKind::Sqlite,
            DbKind::MongoDb,
            DbKind::Redis,
            DbKind::Snowflake,
            DbKind::Dameng,
            DbKind::Odbc,
        ]
    }
    /// 返回面向用户展示的完整名称。
    pub fn label(&self) -> &'static str {
        match self {
            DbKind::Sqlite => "SQLite",
            DbKind::MySql => "MySQL",
            DbKind::MariaDb => "MariaDB",
            DbKind::PostgreSql => "PostgreSQL",
            DbKind::Oracle => "Oracle",
            DbKind::SqlServer => "SQL Server",
            DbKind::MongoDb => "MongoDB",
            DbKind::Redis => "Redis",
            DbKind::Snowflake => "Snowflake",
            DbKind::Dameng => "达梦 Dameng",
            DbKind::Odbc => "ODBC",
        }
    }
    /// 返回用于树形控件节点的两字缩写。
    pub fn short(&self) -> &'static str {
        match self {
            DbKind::Sqlite => "SQ",
            DbKind::MySql => "MY",
            DbKind::MariaDb => "MA",
            DbKind::PostgreSql => "PG",
            DbKind::Oracle => "OR",
            DbKind::SqlServer => "MS",
            DbKind::MongoDb => "MO",
            DbKind::Redis => "RE",
            DbKind::Snowflake => "SF",
            DbKind::Dameng => "DM",
            DbKind::Odbc => "OD",
        }
    }
    /// 返回该引擎的默认端口号（0 表示不适用，如 SQLite）。
    pub fn default_port(&self) -> u16 {
        match self {
            DbKind::MySql | DbKind::MariaDb => 3306,
            DbKind::PostgreSql => 5432,
            DbKind::Oracle => 1521,
            DbKind::SqlServer => 1433,
            DbKind::MongoDb => 27017,
            DbKind::Redis => 6379,
            DbKind::Snowflake => 443,
            DbKind::Dameng => 5236,
            DbKind::Sqlite => 0,
            DbKind::Odbc => 0,
        }
    }
    /// 返回该引擎的品牌标识色。
    pub fn color(&self) -> Color32 {
        match self {
            DbKind::Sqlite => Color32::from_rgb(0x2E, 0x86, 0xC1),
            DbKind::MySql => Color32::from_rgb(0xE0, 0x8A, 0x1E),
            DbKind::MariaDb => Color32::from_rgb(0x8E, 0x44, 0xAD),
            DbKind::PostgreSql => Color32::from_rgb(0x33, 0x6F, 0x9E),
            DbKind::Oracle => Color32::from_rgb(0xC7, 0x46, 0x34),
            DbKind::SqlServer => Color32::from_rgb(0xB7, 0x2E, 0x2E),
            DbKind::MongoDb => Color32::from_rgb(0x4E, 0xA5, 0x38),
            DbKind::Redis => Color32::from_rgb(0xD1, 0x3B, 0x35),
            DbKind::Snowflake => Color32::from_rgb(0x29, 0xB5, 0xE8),
            DbKind::Dameng => Color32::from_rgb(0x2F, 0x9E, 0x8F),
            DbKind::Odbc => Color32::from_rgb(0x7A, 0x7F, 0x88),
        }
    }
    /// 判断是否为 SQLite 引擎。
    pub fn is_sqlite(&self) -> bool {
        matches!(self, DbKind::Sqlite)
    }
}

/// 一条数据库连接的完整配置。
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Connection {
    pub id: String,
    pub name: String,
    pub kind: DbKind,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub database: String,
    #[serde(default)]
    pub sqlite_path: String,
    #[serde(default)]
    pub schema: String,
    #[serde(default)]
    pub ssl: bool,
    #[serde(default)]
    pub ssh_tunnel: bool,
    #[serde(default)]
    pub ssh_host: String,
    #[serde(default)]
    pub ssh_port: u16,
    #[serde(default)]
    pub ssh_user: String,
    #[serde(default = "default_save_password")]
    pub save_password: bool,
    #[serde(default)]
    pub color: [u8; 3],
}

fn default_save_password() -> bool {
    true
}

impl Connection {
    /// 基于引擎种类创建一条带默认值的连接配置。
    pub fn new(kind: DbKind) -> Self {
        let mut c = Connection {
            id: uuid::Uuid::new_v4().to_string(),
            name: String::new(),
            kind,
            host: "localhost".into(),
            port: kind.default_port(),
            username: String::new(),
            password: String::new(),
            database: String::new(),
            sqlite_path: String::new(),
            schema: String::new(),
            ssl: false,
            ssh_tunnel: false,
            ssh_host: "localhost".into(),
            ssh_port: 22,
            ssh_user: String::new(),
            save_password: true,
            color: [kind.color().r(), kind.color().g(), kind.color().b()],
        };
        c.name = match kind {
            DbKind::Sqlite => "SQLite".into(),
            other => format!("{} localhost", other.label()),
        };
        c
    }
    /// 返回当前连接的自定义标识色。
    pub fn color32(&self) -> Color32 {
        Color32::from_rgb(self.color[0], self.color[1], self.color[2])
    }
    /// 返回连接目标的简短描述（用于标题 / 状态栏）。
    pub fn target_desc(&self) -> String {
        if self.kind.is_sqlite() {
            if self.sqlite_path.is_empty() {
                "(memory)".into()
            } else {
                self.sqlite_path.clone()
            }
        } else {
            format!("{}:{}/{}", self.host, self.port, self.database)
        }
    }
}

/// 数据库对象类型（表 / 视图 / 索引 / 触发器）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ObjKind {
    Table,
    View,
    Index,
    Trigger,
}

impl ObjKind {
    /// 返回对象类型的中文显示名。
    pub fn label(&self) -> &'static str {
        match self {
            ObjKind::Table => "表",
            ObjKind::View => "视图",
            ObjKind::Index => "索引",
            ObjKind::Trigger => "触发器",
        }
    }
}

/// 一个数据库对象（名称 + 类型）。
#[derive(Clone, Debug)]
pub struct DbObject {
    pub name: String,
    pub kind: ObjKind,
}

/// 一张表的一列（来自 PRAGMA table_info）。
#[derive(Clone, Debug, Default)]
pub struct Column {
    pub cid: i64,
    pub name: String,
    pub decl_type: String,
    pub notnull: bool,
    pub default: Option<String>,
    pub pk: bool,
}

/// 统一的查询结果结构体。
#[derive(Clone, Debug, Default)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Option<String>>>,
    pub affected: i64,
    pub elapsed_ms: f64,
    pub error: Option<String>,
    pub statement: String,
    pub is_select: bool,
    pub last_insert_rowid: i64,
    pub truncated: bool,
}

impl QueryResult {
    /// 构造一个错误结果。
    pub fn err(statement: &str, e: impl std::fmt::Display) -> Self {
        QueryResult {
            error: Some(e.to_string()),
            statement: statement.to_string(),
            ..Default::default()
        }
    }
}

/// 一条可复用的 SQL 代码片段。
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Snippet {
    pub name: String,
    pub sql: String,
}

/// 应用级设置项。
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Settings {
    #[serde(default = "default_true")]
    pub confirm_delete: bool,
    #[serde(default = "default_page")]
    pub page_size: usize,
    #[serde(default)]
    pub auto_commit: bool,
    #[serde(default = "default_zoom")]
    pub tree_zoom: f32,
    #[serde(default)]
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            confirm_delete: true,
            page_size: 200,
            auto_commit: true,
            tree_zoom: 1.0,
            theme: String::new(),
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_page() -> usize {
    200
}

fn default_zoom() -> f32 {
    1.0
}

/// 应用的全部可持久化状态数据（纯数据结构；磁盘读写由 `navicat-infra-storage` 承担）。
#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct StoreData {
    #[serde(default)]
    pub connections: Vec<Connection>,
    #[serde(default)]
    pub history: Vec<String>,
    #[serde(default)]
    pub snippets: Vec<Snippet>,
    #[serde(default)]
    pub favorites: Vec<String>,
    #[serde(default)]
    pub dark_mode: bool,
    #[serde(default)]
    pub settings: Settings,
}

impl StoreData {
    /// 修复损坏或被手工篡改的配置值。
    pub fn sanitize(&mut self) {
        self.settings.page_size = self.settings.page_size.clamp(10, 5000);
        if !self.settings.tree_zoom.is_finite() {
            self.settings.tree_zoom = 1.0;
        }
        self.settings.tree_zoom = self.settings.tree_zoom.clamp(0.7, 1.9);
        if self.history.len() > 50 {
            self.history.truncate(50);
        }
    }
}
