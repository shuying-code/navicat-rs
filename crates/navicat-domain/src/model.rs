//! 数据模型层：定义数据库引擎种类、连接配置、数据库对象、列与查询结果等核心结构体。
//! 这些类型既用于程序的运行时内存状态，也用于 JSON 持久化（通过 serde 派生）。

use egui::Color32; // 引入模块 egui::Color32
use serde::{Deserialize, Serialize}; // 引入模块 serde::

/// 交互界面单次查询最多加载的行数，避免大结果集耗尽老设备内存。
pub const UI_ROW_LIMIT: usize = 5_000; // 定义常量 UI_ROW_LIMIT

/// 支持的数据库引擎种类枚举。
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)] // 派生常用特征实现
pub enum DbKind { // 定义枚举 DbKind
    Sqlite, // 构造或分支 Sqlite
    MySql, // 构造或分支 MySql
    MariaDb, // 构造或分支 MariaDb
    PostgreSql, // 构造或分支 PostgreSql
    Oracle, // 构造或分支 Oracle
    SqlServer, // 构造或分支 SqlServer
    MongoDb, // 构造或分支 MongoDb
    Redis, // 构造或分支 Redis
    Snowflake, // 构造或分支 Snowflake
    Dameng, // 构造或分支 Dameng
    Odbc, // 构造或分支 Odbc
} // 结束代码块

impl DbKind { // 实现方法或特征
    /// 返回全部引擎种类（用于新建连接时的下拉列表）。
    pub fn all() -> Vec<DbKind> { // 定义公开函数 all
        vec![ // 执行语句
            DbKind::MySql, // 执行语句
            DbKind::MariaDb, // 执行语句
            DbKind::PostgreSql, // 执行语句
            DbKind::Oracle, // 执行语句
            DbKind::SqlServer, // 执行语句
            DbKind::Sqlite, // 执行语句
            DbKind::MongoDb, // 执行语句
            DbKind::Redis, // 执行语句
            DbKind::Snowflake, // 执行语句
            DbKind::Dameng, // 执行语句
            DbKind::Odbc, // 执行语句
        ] // 结束代码块
    } // 结束代码块
    /// 返回面向用户展示的完整名称。
    pub fn label(&self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            DbKind::Sqlite => "SQLite", // 匹配分支处理
            DbKind::MySql => "MySQL", // 匹配分支处理
            DbKind::MariaDb => "MariaDB", // 匹配分支处理
            DbKind::PostgreSql => "PostgreSQL", // 匹配分支处理
            DbKind::Oracle => "Oracle", // 匹配分支处理
            DbKind::SqlServer => "SQL Server", // 匹配分支处理
            DbKind::MongoDb => "MongoDB", // 匹配分支处理
            DbKind::Redis => "Redis", // 匹配分支处理
            DbKind::Snowflake => "Snowflake", // 匹配分支处理
            DbKind::Dameng => "达梦 Dameng", // 匹配分支处理
            DbKind::Odbc => "ODBC", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
    /// 返回用于树形控件节点的两字缩写。
    pub fn short(&self) -> &'static str { // 定义公开函数 short
        match self { // 模式匹配分支
            DbKind::Sqlite => "SQ", // 匹配分支处理
            DbKind::MySql => "MY", // 匹配分支处理
            DbKind::MariaDb => "MA", // 匹配分支处理
            DbKind::PostgreSql => "PG", // 匹配分支处理
            DbKind::Oracle => "OR", // 匹配分支处理
            DbKind::SqlServer => "MS", // 匹配分支处理
            DbKind::MongoDb => "MO", // 匹配分支处理
            DbKind::Redis => "RE", // 匹配分支处理
            DbKind::Snowflake => "SF", // 匹配分支处理
            DbKind::Dameng => "DM", // 匹配分支处理
            DbKind::Odbc => "OD", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
    /// 返回该引擎的默认端口号（0 表示不适用，如 SQLite）。
    pub fn default_port(&self) -> u16 { // 定义公开函数 default_port
        match self { // 模式匹配分支
            DbKind::MySql | DbKind::MariaDb => 3306, // 匹配分支处理
            DbKind::PostgreSql => 5432, // 匹配分支处理
            DbKind::Oracle => 1521, // 匹配分支处理
            DbKind::SqlServer => 1433, // 匹配分支处理
            DbKind::MongoDb => 27017, // 匹配分支处理
            DbKind::Redis => 6379, // 匹配分支处理
            DbKind::Snowflake => 443, // 匹配分支处理
            DbKind::Dameng => 5236, // 匹配分支处理
            DbKind::Sqlite => 0, // 匹配分支处理
            DbKind::Odbc => 0, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
    /// 返回该引擎的品牌标识色。
    pub fn color(&self) -> Color32 { // 定义公开函数 color
        match self { // 模式匹配分支
            DbKind::Sqlite => Color32::from_rgb(0x2E, 0x86, 0xC1), // 匹配分支处理
            DbKind::MySql => Color32::from_rgb(0xE0, 0x8A, 0x1E), // 匹配分支处理
            DbKind::MariaDb => Color32::from_rgb(0x8E, 0x44, 0xAD), // 匹配分支处理
            DbKind::PostgreSql => Color32::from_rgb(0x33, 0x6F, 0x9E), // 匹配分支处理
            DbKind::Oracle => Color32::from_rgb(0xC7, 0x46, 0x34), // 匹配分支处理
            DbKind::SqlServer => Color32::from_rgb(0xB7, 0x2E, 0x2E), // 匹配分支处理
            DbKind::MongoDb => Color32::from_rgb(0x4E, 0xA5, 0x38), // 匹配分支处理
            DbKind::Redis => Color32::from_rgb(0xD1, 0x3B, 0x35), // 匹配分支处理
            DbKind::Snowflake => Color32::from_rgb(0x29, 0xB5, 0xE8), // 匹配分支处理
            DbKind::Dameng => Color32::from_rgb(0x2F, 0x9E, 0x8F), // 匹配分支处理
            DbKind::Odbc => Color32::from_rgb(0x7A, 0x7F, 0x88), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
    /// 判断是否为 SQLite 引擎。
    pub fn is_sqlite(&self) -> bool { // 定义公开函数 is_sqlite
        matches!(self, DbKind::Sqlite) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 一条数据库连接的完整配置。
#[derive(Clone, Serialize, Deserialize, Debug)] // 派生常用特征实现
pub struct Connection { // 定义结构体 Connection
    pub id: String, // 字段/参数 id
    pub name: String, // 字段/参数 name
    pub kind: DbKind, // 字段/参数 kind
    pub host: String, // 字段/参数 host
    pub port: u16, // 字段/参数 port
    pub username: String, // 字段/参数 username
    pub password: String, // 字段/参数 password
    pub database: String, // 字段/参数 database
    #[serde(default)] // 序列化/反序列化属性
    pub sqlite_path: String, // 字段/参数 sqlite_path
    #[serde(default)] // 序列化/反序列化属性
    pub schema: String, // 字段/参数 schema
    #[serde(default)] // 序列化/反序列化属性
    pub ssl: bool, // 字段/参数 ssl
    #[serde(default)] // 序列化/反序列化属性
    pub ssh_tunnel: bool, // 字段/参数 ssh_tunnel
    #[serde(default)] // 序列化/反序列化属性
    pub ssh_host: String, // 字段/参数 ssh_host
    #[serde(default)] // 序列化/反序列化属性
    pub ssh_port: u16, // 字段/参数 ssh_port
    #[serde(default)] // 序列化/反序列化属性
    pub ssh_user: String, // 字段/参数 ssh_user
    #[serde(default = "default_save_password")] // 序列化/反序列化属性
    pub save_password: bool, // 字段/参数 save_password
    #[serde(default)] // 序列化/反序列化属性
    pub color: [u8; 3], // 字段/参数 color
} // 结束代码块

fn default_save_password() -> bool { // 定义函数 default_save_password
    true // 布尔常量值
} // 结束代码块

impl Connection { // 实现方法或特征
    /// 基于引擎种类创建一条带默认值的连接配置。
    pub fn new(kind: DbKind) -> Self { // 定义公开函数 new
        let mut c = Connection { // 声明可变变量 c
            id: uuid::Uuid::new_v4().to_string(), // 字段/参数 id
            name: String::new(), // 字段/参数 name
            kind, // 传入或列举 kind
            host: "localhost".into(), // 字段/参数 host
            port: kind.default_port(), // 字段/参数 port
            username: String::new(), // 字段/参数 username
            password: String::new(), // 字段/参数 password
            database: String::new(), // 字段/参数 database
            sqlite_path: String::new(), // 字段/参数 sqlite_path
            schema: String::new(), // 字段/参数 schema
            ssl: false, // 字段/参数 ssl
            ssh_tunnel: false, // 字段/参数 ssh_tunnel
            ssh_host: "localhost".into(), // 字段/参数 ssh_host
            ssh_port: 22, // 字段/参数 ssh_port
            ssh_user: String::new(), // 字段/参数 ssh_user
            save_password: true, // 字段/参数 save_password
            color: [kind.color().r(), kind.color().g(), kind.color().b()], // 字段/参数 color
        }; // 结束代码块
        c.name = match kind { // 赋值 c.name
            DbKind::Sqlite => "SQLite".into(), // 匹配分支处理
            other => format!("{} localhost", other.label()), // 匹配分支处理
        }; // 结束代码块
        c // 执行语句
    } // 结束代码块
    /// 返回当前连接的自定义标识色。
    pub fn color32(&self) -> Color32 { // 定义公开函数 color32
        Color32::from_rgb(self.color[0], self.color[1], self.color[2]) // 执行语句
    } // 结束代码块
    /// 返回连接目标的简短描述（用于标题 / 状态栏）。
    pub fn target_desc(&self) -> String { // 定义公开函数 target_desc
        if self.kind.is_sqlite() { // 条件判断
            if self.sqlite_path.is_empty() { // 条件判断
                "(memory)".into() // 执行语句
            } else { // 否则分支
                self.sqlite_path.clone() // 执行语句
            } // 结束代码块
        } else { // 否则分支
            format!("{}:{}/{}", self.host, self.port, self.database) // 格式化字符串
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 数据库对象类型（表 / 视图 / 索引 / 触发器）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)] // 派生常用特征实现
pub enum ObjKind { // 定义枚举 ObjKind
    Table, // 构造或分支 Table
    View, // 构造或分支 View
    Index, // 构造或分支 Index
    Trigger, // 构造或分支 Trigger
} // 结束代码块

impl ObjKind { // 实现方法或特征
    /// 返回对象类型的中文显示名。
    pub fn label(&self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            ObjKind::Table => "表", // 匹配分支处理
            ObjKind::View => "视图", // 匹配分支处理
            ObjKind::Index => "索引", // 匹配分支处理
            ObjKind::Trigger => "触发器", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 一个数据库对象（名称 + 类型）。
#[derive(Clone, Debug)] // 派生常用特征实现
pub struct DbObject { // 定义结构体 DbObject
    pub name: String, // 字段/参数 name
    pub kind: ObjKind, // 字段/参数 kind
} // 结束代码块

/// 一张表的一列（来自 PRAGMA table_info）。
#[derive(Clone, Debug, Default)] // 派生常用特征实现
pub struct Column { // 定义结构体 Column
    pub cid: i64, // 字段/参数 cid
    pub name: String, // 字段/参数 name
    pub decl_type: String, // 字段/参数 decl_type
    pub notnull: bool, // 字段/参数 notnull
    pub default: Option<String>, // 字段/参数 default
    pub pk: bool, // 字段/参数 pk
} // 结束代码块

/// 统一的查询结果结构体。
#[derive(Clone, Debug, Default)] // 派生常用特征实现
pub struct QueryResult { // 定义结构体 QueryResult
    pub columns: Vec<String>, // 字段/参数 columns
    pub rows: Vec<Vec<Option<String>>>, // 字段/参数 rows
    pub affected: i64, // 字段/参数 affected
    pub elapsed_ms: f64, // 字段/参数 elapsed_ms
    pub error: Option<String>, // 字段/参数 error
    pub statement: String, // 字段/参数 statement
    pub is_select: bool, // 字段/参数 is_select
    pub last_insert_rowid: i64, // 字段/参数 last_insert_rowid
    pub truncated: bool, // 字段/参数 truncated
} // 结束代码块

impl QueryResult { // 实现方法或特征
    /// 构造一个错误结果。
    pub fn err(statement: &str, e: impl std::fmt::Display) -> Self { // 定义公开函数 err
        QueryResult { // 构造或分支 QueryResult
            error: Some(e.to_string()), // 字段/参数 error
            statement: statement.to_string(), // 字段/参数 statement
            ..Default::default() // 链式调用
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 一条可复用的 SQL 代码片段。
#[derive(Clone, Serialize, Deserialize, Debug)] // 派生常用特征实现
pub struct Snippet { // 定义结构体 Snippet
    pub name: String, // 字段/参数 name
    pub sql: String, // 字段/参数 sql
} // 结束代码块

/// 应用级设置项。
#[derive(Clone, Serialize, Deserialize, Debug)] // 派生常用特征实现
pub struct Settings { // 定义结构体 Settings
    #[serde(default = "default_true")] // 序列化/反序列化属性
    pub confirm_delete: bool, // 字段/参数 confirm_delete
    #[serde(default = "default_page")] // 序列化/反序列化属性
    pub page_size: usize, // 字段/参数 page_size
    #[serde(default)] // 序列化/反序列化属性
    pub auto_commit: bool, // 字段/参数 auto_commit
    #[serde(default = "default_zoom")] // 序列化/反序列化属性
    pub tree_zoom: f32, // 字段/参数 tree_zoom
    #[serde(default)] // 序列化/反序列化属性
    pub theme: String, // 字段/参数 theme
} // 结束代码块

impl Default for Settings { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Settings { // 构造或分支 Settings
            confirm_delete: true, // 字段/参数 confirm_delete
            page_size: 200, // 字段/参数 page_size
            auto_commit: true, // 字段/参数 auto_commit
            tree_zoom: 1.0, // 字段/参数 tree_zoom
            theme: String::new(), // 字段/参数 theme
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn default_true() -> bool { // 定义函数 default_true
    true // 布尔常量值
} // 结束代码块

fn default_page() -> usize { // 定义函数 default_page
    200 // 执行语句
} // 结束代码块

fn default_zoom() -> f32 { // 定义函数 default_zoom
    1.0 // 执行语句
} // 结束代码块

/// 应用的全部可持久化状态数据（纯数据结构；磁盘读写由 `navicat-infra-storage` 承担）。
#[derive(Clone, Serialize, Deserialize, Debug, Default)] // 派生常用特征实现
pub struct StoreData { // 定义结构体 StoreData
    #[serde(default)] // 序列化/反序列化属性
    pub connections: Vec<Connection>, // 字段/参数 connections
    #[serde(default)] // 序列化/反序列化属性
    pub history: Vec<String>, // 字段/参数 history
    #[serde(default)] // 序列化/反序列化属性
    pub snippets: Vec<Snippet>, // 字段/参数 snippets
    #[serde(default)] // 序列化/反序列化属性
    pub favorites: Vec<String>, // 字段/参数 favorites
    #[serde(default)] // 序列化/反序列化属性
    pub dark_mode: bool, // 字段/参数 dark_mode
    #[serde(default)] // 序列化/反序列化属性
    pub settings: Settings, // 字段/参数 settings
} // 结束代码块

impl StoreData { // 实现方法或特征
    /// 修复损坏或被手工篡改的配置值。
    pub fn sanitize(&mut self) { // 定义公开函数 sanitize
        self.settings.page_size = self.settings.page_size.clamp(10, 5000); // 赋值 self.settings.page_size
        if !self.settings.tree_zoom.is_finite() { // 条件判断
            self.settings.tree_zoom = 1.0; // 赋值 self.settings.tree_zoom
        } // 结束代码块
        self.settings.tree_zoom = self.settings.tree_zoom.clamp(0.7, 1.9); // 赋值 self.settings.tree_zoom
        if self.history.len() > 50 { // 条件判断
            self.history.truncate(50); // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
