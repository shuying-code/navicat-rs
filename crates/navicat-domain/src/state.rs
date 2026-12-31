//! 工作区纯状态结构体、标签文档定义与 UI 绘制上下文。

use crate::engine::{AppServices, DbEngine}; // 引入模块 crate::engine::
use crate::model::{Column, Connection, DbKind, DbObject, ObjKind, QueryResult, Snippet, StoreData}; // 引入模块 crate::model::
use crate::sql; // 引入模块 crate::sql
use std::collections::HashMap; // 引入模块 std::collections::HashMap

/// Project display name, shown as the tree's root connection name.（中文说明：显示器）
pub const PROJECT_NAME: &str = "navicat-rs"; // 定义常量 PROJECT_NAME
pub const QUERY_PAGE_ROWS: usize = 200; // 定义常量 QUERY_PAGE_ROWS

#[derive(Clone, Copy, PartialEq, Eq, Debug)] // 派生常用特征实现
pub enum ChartKind { // 定义枚举 ChartKind
    Bar, // 构造或分支 Bar
    Line, // 构造或分支 Line
    Pie, // 构造或分支 Pie
} // 结束代码块

pub struct TableDoc { // 定义结构体 TableDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub table: String, // 字段/参数 table
    pub columns: Vec<Column>, // 字段/参数 columns
    pub has_rowid: bool, // 字段/参数 has_rowid
    pub rows: Vec<(i64, Vec<Option<String>>)>, // 字段/参数 rows
    pub total: i64, // 字段/参数 total
    pub page: usize, // 字段/参数 page
    pub page_size: usize, // 字段/参数 page_size
    pub filter: String, // 字段/参数 filter
    pub order: Option<(String, bool)>, // 字段/参数 order
    pub editing: Option<(usize, usize)>, // 字段/参数 editing
    pub edit_buf: String, // 字段/参数 edit_buf
    pub error: String, // 字段/参数 error
    pub selected_row: Option<usize>, // 字段/参数 selected_row
} // 结束代码块

pub struct QueryDoc { // 定义结构体 QueryDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub sql: String, // 字段/参数 sql
    pub results: Vec<QueryResult>, // 字段/参数 results
    pub visible_rows: Vec<usize>, // 字段/参数 visible_rows
    pub active_result: usize, // 字段/参数 active_result
    pub message: String, // 字段/参数 message
} // 结束代码块

pub struct DesignerDoc { // 定义结构体 DesignerDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub original: Option<String>, // 字段/参数 original
    pub name: String, // 字段/参数 name
    pub columns: Vec<Column>, // 字段/参数 columns
    pub error: String, // 字段/参数 error
} // 结束代码块

pub struct ErDoc { // 定义结构体 ErDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub tables: Vec<(String, Vec<String>)>, // 字段/参数 tables
    pub fks: Vec<(String, String, String, String)>, // 字段/参数 fks
    pub pos: HashMap<String, (f32, f32)>, // 字段/参数 pos
    pub zoom: f32, // 字段/参数 zoom
} // 结束代码块

pub struct QbDoc { // 定义结构体 QbDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub table: String, // 字段/参数 table
    pub cols: Vec<(String, bool)>, // 字段/参数 cols
    pub where_col: String, // 字段/参数 where_col
    pub where_op: String, // 字段/参数 where_op
    pub where_val: String, // 字段/参数 where_val
    pub order_col: String, // 字段/参数 order_col
    pub desc: bool, // 字段/参数 desc
    pub limit: String, // 字段/参数 limit
    pub preview: QueryResult, // 字段/参数 preview
    pub status: String, // 字段/参数 status
} // 结束代码块

pub struct TransferDoc { // 定义结构体 TransferDoc
    pub src_conn: String, // 字段/参数 src_conn
    pub dst_conn: String, // 字段/参数 dst_conn
    pub table: String, // 字段/参数 table
    pub dst_table: String, // 字段/参数 dst_table
    pub cols: Vec<(String, bool)>, // 字段/参数 cols
    pub where_clause: String, // 字段/参数 where_clause
    pub overwrite: bool, // 字段/参数 overwrite
    pub status: String, // 字段/参数 status
} // 结束代码块

pub struct ExportDoc { // 定义结构体 ExportDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub table: String, // 字段/参数 table
    pub format: String, // 字段/参数 format
    pub path: String, // 字段/参数 path
    pub status: String, // 字段/参数 status
} // 结束代码块

pub struct ImportDoc { // 定义结构体 ImportDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub table: String, // 字段/参数 table
    pub format: String, // 字段/参数 format
    pub path: String, // 字段/参数 path
    pub status: String, // 字段/参数 status
} // 结束代码块

pub struct BackupDoc { // 定义结构体 BackupDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub path: String, // 字段/参数 path
    pub status: String, // 字段/参数 status
} // 结束代码块

pub struct MonitorDoc { // 定义结构体 MonitorDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub stats: Vec<(String, String)>, // 字段/参数 stats
} // 结束代码块

pub struct ProfileDoc { // 定义结构体 ProfileDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub table: String, // 字段/参数 table
    pub stats: Vec<(String, String)>, // 字段/参数 stats
    pub computed: bool, // 字段/参数 computed
} // 结束代码块

pub struct GenDoc { // 定义结构体 GenDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub table: String, // 字段/参数 table
    pub count: usize, // 字段/参数 count
    pub status: String, // 字段/参数 status
} // 结束代码块

pub struct ChartDoc { // 定义结构体 ChartDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub sql: String, // 字段/参数 sql
    pub data: QueryResult, // 字段/参数 data
    pub kind: ChartKind, // 字段/参数 kind
    pub label_col: usize, // 字段/参数 label_col
    pub value_col: usize, // 字段/参数 value_col
    pub status: String, // 字段/参数 status
} // 结束代码块

pub struct AiDoc { // 定义结构体 AiDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub prompt: String, // 字段/参数 prompt
    pub answer: String, // 字段/参数 answer
} // 结束代码块

pub struct DictDoc { // 定义结构体 DictDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub table: String, // 字段/参数 table
} // 结束代码块

pub struct SnippetDoc { // 定义结构体 SnippetDoc
    pub selected: Option<usize>, // 字段/参数 selected
    pub edit_name: String, // 字段/参数 edit_name
    pub edit_sql: String, // 字段/参数 edit_sql
} // 结束代码块

pub struct ReportDoc { // 定义结构体 ReportDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub title: String, // 字段/参数 title
    pub sql: String, // 字段/参数 sql
    pub data: QueryResult, // 字段/参数 data
    pub computed: bool, // 字段/参数 computed
    pub status: String, // 字段/参数 status
} // 结束代码块

pub struct AutoDoc { // 定义结构体 AutoDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub tasks: Vec<String>, // 字段/参数 tasks
} // 结束代码块

pub struct UsersDoc { // 定义结构体 UsersDoc
    pub conn_id: String, // 字段/参数 conn_id
} // 结束代码块

pub struct MaskingDoc { // 定义结构体 MaskingDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub table: String, // 字段/参数 table
    pub column: String, // 字段/参数 column
    pub rule: String, // 字段/参数 rule
    pub status: String, // 字段/参数 status
} // 结束代码块

pub struct SyncDoc { // 定义结构体 SyncDoc
    pub src_conn: String, // 字段/参数 src_conn
    pub dst_conn: String, // 字段/参数 dst_conn
    pub table: String, // 字段/参数 table
    pub mode: String, // 字段/参数 mode
    pub diff: Vec<String>, // 字段/参数 diff
    pub status: String, // 字段/参数 status
} // 结束代码块

pub struct HistoryDoc { // 定义结构体 HistoryDoc
    pub selected: Option<usize>, // 字段/参数 selected
} // 结束代码块

pub struct ObjectsDoc { // 定义结构体 ObjectsDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub table: String, // 字段/参数 table
    pub kind: String, // 字段/参数 kind
    pub new_name: String, // 字段/参数 new_name
    pub new_sql: String, // 字段/参数 new_sql
    pub unique: bool, // 字段/参数 unique
    pub status: String, // 字段/参数 status
} // 结束代码块

pub struct PumpDoc { // 定义结构体 PumpDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub table: String, // 字段/参数 table
    pub path: String, // 字段/参数 path
    pub status: String, // 字段/参数 status
} // 结束代码块

pub struct SchemaDoc { // 定义结构体 SchemaDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub rows: Vec<(String, String)>, // 字段/参数 rows
    pub computed: bool, // 字段/参数 computed
} // 结束代码块

pub struct OutlineDoc { // 定义结构体 OutlineDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub sql: String, // 字段/参数 sql
    pub message: String, // 字段/参数 message
} // 结束代码块

pub struct ModelDoc { // 定义结构体 ModelDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub view: String, // 字段/参数 view
    pub tables: Vec<(String, Vec<String>)>, // 字段/参数 tables
    pub fks: Vec<(String, String, String, String)>, // 字段/参数 fks
    pub cmp_conn: String, // 字段/参数 cmp_conn
    pub diff: Vec<String>, // 字段/参数 diff
    pub status: String, // 字段/参数 status
    pub sql_path: String, // 字段/参数 sql_path
} // 结束代码块

pub struct FindDoc { // 定义结构体 FindDoc
    pub conn_id: String, // 字段/参数 conn_id
    pub needle: String, // 字段/参数 needle
    pub hits: Vec<(String, String, String)>, // 字段/参数 hits
    pub status: String, // 字段/参数 status
} // 结束代码块

pub enum TabKind { // 定义枚举 TabKind
    Welcome, // 构造或分支 Welcome
    Table(TableDoc), // 调用 Table
    Query(QueryDoc), // 调用 Query
    Designer(DesignerDoc), // 调用 Designer
    Er(ErDoc), // 调用 Er
    QueryBuilder(QbDoc), // 调用 QueryBuilder
    Transfer(TransferDoc), // 调用 Transfer
    Export(ExportDoc), // 调用 Export
    Import(ImportDoc), // 调用 Import
    Backup(BackupDoc), // 调用 Backup
    Monitor(MonitorDoc), // 调用 Monitor
    Profiling(ProfileDoc), // 调用 Profiling
    DataGen(GenDoc), // 调用 DataGen
    Chart(ChartDoc), // 调用 Chart
    Ai(AiDoc), // 调用 Ai
    Dict(DictDoc), // 调用 Dict
    Snippet(SnippetDoc), // 调用 Snippet
    Report(ReportDoc), // 调用 Report
    Automation(AutoDoc), // 调用 Automation
    Users(UsersDoc), // 调用 Users
    Masking(MaskingDoc), // 调用 Masking
    Sync(SyncDoc), // 调用 Sync
    History(HistoryDoc), // 调用 History
    Objects(ObjectsDoc), // 调用 Objects
    Pump(PumpDoc), // 调用 Pump
    Schema(SchemaDoc), // 调用 Schema
    Outline(OutlineDoc), // 调用 Outline
    Model(ModelDoc), // 调用 Model
    Find(FindDoc), // 调用 Find
    Settings, // 构造或分支 Settings
    About, // 构造或分支 About
} // 结束代码块

pub struct Tab { // 定义结构体 Tab
    pub id: u64, // 字段/参数 id
    pub kind: TabKind, // 字段/参数 kind
} // 结束代码块

impl Tab { // 实现方法或特征
    pub fn title(&self) -> String { // 定义公开函数 title
        match &self.kind { // 模式匹配分支
            TabKind::Welcome => "欢迎".into(), // 匹配分支处理
            TabKind::Table(t) => format!("{} [{}]", t.table, short_id(&t.conn_id)), // 匹配分支处理
            TabKind::Query(q) => { // 匹配分支处理
                let first = q.sql.lines().next().unwrap_or("Query").trim(); // 绑定变量 first
                let s: String = first.chars().take(24).collect(); // 绑定变量 s
                if s.is_empty() { // 条件判断
                    "查询".into() // 执行语句
                } else { // 否则分支
                    s // 执行语句
                } // 结束代码块
            } // 结束代码块
            TabKind::Designer(d) => match &d.original { // 匹配分支处理
                Some(t) => format!("设计: {}", t), // 构造有值选项
                None => "新建表".into(), // 匹配分支处理
            }, // 结束代码块
            TabKind::Er(_) => "ER 图".into(), // 匹配分支处理
            TabKind::QueryBuilder(_) => "查询构建器".into(), // 匹配分支处理
            TabKind::Transfer(_) => "数据传输".into(), // 匹配分支处理
            TabKind::Export(_) => "导出向导".into(), // 匹配分支处理
            TabKind::Import(_) => "导入向导".into(), // 匹配分支处理
            TabKind::Backup(_) => "备份/还原".into(), // 匹配分支处理
            TabKind::Monitor(_) => "服务器监控".into(), // 匹配分支处理
            TabKind::Profiling(_) => "数据剖析".into(), // 匹配分支处理
            TabKind::DataGen(_) => "数据生成".into(), // 匹配分支处理
            TabKind::Chart(_) => "图表".into(), // 匹配分支处理
            TabKind::Ai(_) => "AI 助手".into(), // 匹配分支处理
            TabKind::Dict(_) => "数据字典".into(), // 匹配分支处理
            TabKind::Snippet(_) => "代码片段".into(), // 匹配分支处理
            TabKind::Report(_) => "报表".into(), // 匹配分支处理
            TabKind::Automation(_) => "自动化".into(), // 匹配分支处理
            TabKind::Users(_) => "用户与权限".into(), // 匹配分支处理
            TabKind::Masking(_) => "数据脱敏".into(), // 匹配分支处理
            TabKind::Sync(_) => "同步".into(), // 匹配分支处理
            TabKind::History(_) => "查询历史".into(), // 匹配分支处理
            TabKind::Objects(_) => "对象管理".into(), // 匹配分支处理
            TabKind::Pump(_) => "数据泵".into(), // 匹配分支处理
            TabKind::Schema(_) => "模式分析".into(), // 匹配分支处理
            TabKind::Outline(_) => "SQL 大纲/重构".into(), // 匹配分支处理
            TabKind::Model(_) => "模型".into(), // 匹配分支处理
            TabKind::Find(_) => "查找于数据库".into(), // 匹配分支处理
            TabKind::Settings => "设置".into(), // 匹配分支处理
            TabKind::About => "关于".into(), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn icon(&self) -> &'static str { // 定义公开函数 icon
        match &self.kind { // 模式匹配分支
            TabKind::Welcome => "\u{1F3E0}", // 匹配分支处理
            TabKind::Table(_) => "\u{1F5C2}", // 匹配分支处理
            TabKind::Query(_) => "\u{1F4C4}", // 匹配分支处理
            TabKind::Designer(_) => "\u{1F527}", // 匹配分支处理
            TabKind::Er(_) => "\u{1F5FA}", // 匹配分支处理
            TabKind::QueryBuilder(_) => "\u{1F9F1}", // 匹配分支处理
            TabKind::Transfer(_) => "\u{21C4}", // 匹配分支处理
            TabKind::Export(_) => "\u{2B06}", // 匹配分支处理
            TabKind::Import(_) => "\u{2B07}", // 匹配分支处理
            TabKind::Backup(_) => "\u{1F4BE}", // 匹配分支处理
            TabKind::Monitor(_) => "\u{1F4C8}", // 匹配分支处理
            TabKind::Profiling(_) => "\u{1F50E}", // 匹配分支处理
            TabKind::DataGen(_) => "\u{1F9EA}", // 匹配分支处理
            TabKind::Chart(_) => "\u{1F4CA}", // 匹配分支处理
            TabKind::Ai(_) => "\u{2728}", // 匹配分支处理
            TabKind::Dict(_) => "\u{1F4D6}", // 匹配分支处理
            TabKind::Snippet(_) => "\u{1F4CC}", // 匹配分支处理
            TabKind::Report(_) => "\u{1F4CB}", // 匹配分支处理
            TabKind::Automation(_) => "\u{2699}", // 匹配分支处理
            TabKind::Users(_) => "\u{1F465}", // 匹配分支处理
            TabKind::Masking(_) => "\u{25D0}", // 匹配分支处理
            TabKind::Sync(_) => "\u{21CB}", // 匹配分支处理
            TabKind::History(_) => "\u{21BA}", // 匹配分支处理
            TabKind::Objects(_) => "\u{25A4}", // 匹配分支处理
            TabKind::Pump(_) => "\u{21E3}", // 匹配分支处理
            TabKind::Schema(_) => "\u{2317}", // 匹配分支处理
            TabKind::Outline(_) => "\u{2263}", // 匹配分支处理
            TabKind::Model(_) => "\u{25A6}", // 匹配分支处理
            TabKind::Find(_) => "\u{2315}", // 匹配分支处理
            TabKind::Settings => "\u{1F527}", // 匹配分支处理
            TabKind::About => "\u{2139}", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

pub struct ConnectionForm { // 定义结构体 ConnectionForm
    pub conn: Connection, // 字段/参数 conn
    pub is_new: bool, // 字段/参数 is_new
    pub error: String, // 字段/参数 error
} // 结束代码块

pub struct ConfirmData { // 定义结构体 ConfirmData
    pub title: String, // 字段/参数 title
    pub msg: String, // 字段/参数 msg
    pub action: Act, // 字段/参数 action
} // 结束代码块

pub struct InputData { // 定义结构体 InputData
    pub title: String, // 字段/参数 title
    pub label: String, // 字段/参数 label
    pub value: String, // 字段/参数 value
    pub action: Act, // 字段/参数 action
} // 结束代码块

pub enum Dialog { // 定义枚举 Dialog
    Conn(ConnectionForm), // 调用 Conn
    Confirm(ConfirmData), // 调用 Confirm
    Input(InputData), // 调用 Input
    About, // 构造或分支 About
} // 结束代码块

#[derive(Clone)] // 派生常用特征实现
pub enum Act { // 定义枚举 Act
    DeleteConnection(String), // 调用 DeleteConnection
    DropTable(String, String), // 调用 DropTable
    DeleteRow(String, String, i64), // 调用 DeleteRow
    OpenSqliteFile(String), // 调用 OpenSqliteFile
    ExportPath(u64), // 调用 ExportPath
    BackupPath(String), // 调用 BackupPath
    Noop, // 构造或分支 Noop
} // 结束代码块

/// 纯工作区运行状态（不含 `eframe` 或具体数据库驱动依赖）。
pub struct WorkspaceState { // 定义结构体 WorkspaceState
    pub store: StoreData, // 字段/参数 store
    pub status: String, // 字段/参数 status
    pub tabs: Vec<Tab>, // 字段/参数 tabs
    pub active: usize, // 字段/参数 active
    pub next_tab_id: u64, // 字段/参数 next_tab_id
    pub dialog: Option<Dialog>, // 字段/参数 dialog
    pub tree_search: String, // 字段/参数 tree_search
    pub expanded: HashMap<String, bool>, // 字段/参数 expanded
    pub selected_conn: Option<String>, // 字段/参数 selected_conn
    pub left_w: f32, // 字段/参数 left_w
    pub log: Vec<String>, // 字段/参数 log
    pub show_log: bool, // 字段/参数 show_log
    pub dark: bool, // 字段/参数 dark
    pub theme: String, // 字段/参数 theme
    pub focus_mode: bool, // 字段/参数 focus_mode
} // 结束代码块

impl WorkspaceState { // 实现方法或特征
    pub fn new(store: StoreData, theme: String, dark: bool) -> Self { // 定义公开函数 new
        Self { // 构造或分支 Self
            store, // 传入或列举 store
            status: "就绪 · 全部功能已解锁（免费开放，无权限限制）".into(), // 字段/参数 status
            tabs: Vec::new(), // 字段/参数 tabs
            active: 0, // 字段/参数 active
            next_tab_id: 1, // 字段/参数 next_tab_id
            dialog: None, // 字段/参数 dialog
            tree_search: String::new(), // 字段/参数 tree_search
            expanded: HashMap::new(), // 字段/参数 expanded
            selected_conn: None, // 字段/参数 selected_conn
            left_w: 290.0, // 字段/参数 left_w
            log: Vec::new(), // 字段/参数 log
            show_log: false, // 字段/参数 show_log
            dark, // 传入或列举 dark
            theme, // 传入或列举 theme
            focus_mode: false, // 字段/参数 focus_mode
        } // 结束代码块
    } // 结束代码块

    pub fn push_tab(&mut self, kind: TabKind) { // 定义公开函数 push_tab
        let id = self.next_tab_id; // 绑定变量 id
        self.next_tab_id += 1; // 执行语句
        self.tabs.push(Tab { id, kind }); // 执行语句
        self.active = self.tabs.len() - 1; // 赋值 self.active
    } // 结束代码块

    pub fn tab_by_id(&self, id: u64) -> Option<usize> { // 定义公开函数 tab_by_id
        self.tabs.iter().position(|t| t.id == id) // 执行语句
    } // 结束代码块

    pub fn log(&mut self, msg: impl Into<String>) { // 定义公开函数 log
        let m = msg.into(); // 绑定变量 m
        self.status = m.clone(); // 赋值 self.status
        self.log.push(format!( // 执行语句
            "{}  {}", // 执行语句
            chrono::Local::now().format("%H:%M:%S"), // 字段/参数 chrono
            m // 执行语句
        )); // 执行语句
        if self.log.len() > 500 { // 条件判断
            self.log.remove(0); // 执行语句
        } // 结束代码块
    } // 结束代码块

    pub fn conn(&self, id: &str) -> Option<&Connection> { // 定义公开函数 conn
        self.store.connections.iter().find(|c| c.id == id) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 传递给各 UI crate 的借用上下文，彻底打破 `NavicatApp <-> ui` 循环引用。
pub struct UiDrawCtx<'a> { // 定义结构体 UiDrawCtx
    pub state: &'a mut WorkspaceState, // 字段/参数 state
    pub engines: &'a mut HashMap<String, Box<dyn DbEngine>>, // 字段/参数 engines
    pub services: &'a dyn AppServices, // 字段/参数 services
    pub pending_theme: Option<String>, // 字段/参数 pending_theme
} // 结束代码块

impl<'a> UiDrawCtx<'a> { // 实现方法或特征
    pub fn new( // 定义公开函数 new
        state: &'a mut WorkspaceState, // 字段/参数 state
        engines: &'a mut HashMap<String, Box<dyn DbEngine>>, // 字段/参数 engines
        services: &'a dyn AppServices, // 字段/参数 services
    ) -> Self { // 执行语句
        Self { // 构造或分支 Self
            state, // 传入或列举 state
            engines, // 传入或列举 engines
            services, // 传入或列举 services
            pending_theme: None, // 字段/参数 pending_theme
        } // 结束代码块
    } // 结束代码块

    pub fn push_tab(&mut self, kind: TabKind) { // 定义公开函数 push_tab
        self.state.push_tab(kind); // 执行语句
    } // 结束代码块

    pub fn tab_by_id(&self, id: u64) -> Option<usize> { // 定义公开函数 tab_by_id
        self.state.tab_by_id(id) // 执行语句
    } // 结束代码块

    pub fn log(&mut self, msg: impl Into<String>) { // 定义公开函数 log
        self.state.log(msg); // 执行语句
    } // 结束代码块

    pub fn conn(&self, id: &str) -> Option<&Connection> { // 定义公开函数 conn
        self.state.conn(id) // 执行语句
    } // 结束代码块

    pub fn save_store_ignore_error(&self) { // 定义公开函数 save_store_ignore_error
        self.services.save_store_ignore_error(&self.state.store); // 执行语句
    } // 结束代码块

    pub fn request_theme(&mut self, key: impl Into<String>) { // 定义公开函数 request_theme
        self.pending_theme = Some(key.into()); // 赋值 self.pending_theme
    } // 结束代码块

    pub fn request_toggle_theme(&mut self) { // 定义公开函数 request_toggle_theme
        let next = if self.state.dark { "light" } else { "dark" }; // 绑定变量 next
        self.pending_theme = Some(next.to_string()); // 赋值 self.pending_theme
    } // 结束代码块

    pub fn ensure_engine(&mut self, id: &str) -> bool { // 定义公开函数 ensure_engine
        if self.engines.contains_key(id) { // 条件判断
            return true; // 返回结果
        } // 结束代码块
        let conn = match self.state.conn(id) { // 绑定变量 conn
            Some(c) => c.clone(), // 构造有值选项
            None => return false, // 匹配分支处理
        }; // 结束代码块
        match self.services.open_engine(&conn) { // 模式匹配分支
            Ok(e) => { // 返回成功结果
                self.engines.insert(id.to_string(), e); // 执行语句
                self.state.log(format!("已连接: {}", conn.name)); // 执行语句
                true // 布尔常量值
            } // 结束代码块
            Err(e) => { // 返回错误结果
                self.state.log(format!("连接失败: {e}")); // 执行语句
                false // 布尔常量值
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    pub fn open_connection(&mut self, id: String) { // 定义公开函数 open_connection
        if self.ensure_engine(&id) { // 条件判断
            self.state.expanded.insert(id.clone(), true); // 执行语句
            self.state.selected_conn = Some(id); // 赋值 self.state.selected_conn
        } // 结束代码块
    } // 结束代码块

    pub fn objects_for(&self, id: &str) -> Vec<DbObject> { // 定义公开函数 objects_for
        self.engines // 执行语句
            .get(id) // 调用方法 get
            .map(|e| e.objects()) // 映射转换值
            .unwrap_or_default() // 调用方法 unwrap_or_default
    } // 结束代码块

    pub fn open_table(&mut self, conn_id: String, table: String) { // 定义公开函数 open_table
        if let Some(pos) = self.state.tabs.iter().position(|t| { // 模式匹配条件分支
            matches!(&t.kind, TabKind::Table(td) if td.conn_id == conn_id && td.table == table) // 执行语句
        }) { // 执行语句
            self.state.active = pos; // 赋值 self.state.active
            return; // 返回结果
        } // 结束代码块
        if !self.ensure_engine(&conn_id) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let eng = self.engines.get(&conn_id).unwrap(); // 绑定变量 eng
        let page_size = self.state.store.settings.page_size; // 绑定变量 page_size
        let (columns, has_rowid, rows, total) = eng.fetch_table(&table, 0, page_size, "", &None); // 解构绑定变量
        let doc = TableDoc { // 绑定变量 doc
            conn_id, // 传入或列举 conn_id
            table, // 传入或列举 table
            columns, // 传入或列举 columns
            has_rowid, // 传入或列举 has_rowid
            rows, // 传入或列举 rows
            total, // 传入或列举 total
            page: 0, // 字段/参数 page
            page_size, // 传入或列举 page_size
            filter: String::new(), // 字段/参数 filter
            order: None, // 字段/参数 order
            editing: None, // 字段/参数 editing
            edit_buf: String::new(), // 字段/参数 edit_buf
            error: String::new(), // 字段/参数 error
            selected_row: None, // 字段/参数 selected_row
        }; // 结束代码块
        self.state.push_tab(TabKind::Table(doc)); // 执行语句
    } // 结束代码块

    pub fn refresh_table_doc(&mut self, idx: usize) { // 定义公开函数 refresh_table_doc
        let (conn_id, table, page, page_size, filter, order) = match &self.state.tabs[idx].kind { // 解构绑定变量
            TabKind::Table(t) => ( // 匹配分支处理
                t.conn_id.clone(), // 执行语句
                t.table.clone(), // 执行语句
                t.page, // 执行语句
                t.page_size, // 执行语句
                t.filter.clone(), // 执行语句
                t.order.clone(), // 执行语句
            ), // 结束代码块
            _ => return, // 匹配分支处理
        }; // 结束代码块
        if let Some(eng) = self.engines.get(&conn_id) { // 模式匹配条件分支
            let (columns, has_rowid, rows, total) = // 解构绑定变量
                eng.fetch_table(&table, page, page_size, &filter, &order); // 执行语句
            if let TabKind::Table(t) = &mut self.state.tabs[idx].kind { // 模式匹配条件分支
                t.columns = columns; // 赋值 t.columns
                t.has_rowid = has_rowid; // 赋值 t.has_rowid
                t.rows = rows; // 赋值 t.rows
                t.total = total; // 赋值 t.total
                t.editing = None; // 赋值 t.editing
                t.selected_row = None; // 赋值 t.selected_row
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    pub fn new_query(&mut self, conn_id: String) { // 定义公开函数 new_query
        let sql = "-- 在此输入 SQL，Ctrl+Enter 执行\n".to_string(); // 绑定变量 sql
        self.state.push_tab(TabKind::Query(QueryDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            sql, // 传入或列举 sql
            results: Vec::new(), // 字段/参数 results
            visible_rows: Vec::new(), // 字段/参数 visible_rows
            active_result: 0, // 字段/参数 active_result
            message: String::new(), // 字段/参数 message
        })); // 执行语句
    } // 结束代码块

    pub fn run_query_at(&mut self, idx: usize, only_selected: Option<String>) { // 定义公开函数 run_query_at
        let (conn_id, sql_text) = match &self.state.tabs[idx].kind { // 解构绑定变量
            TabKind::Query(q) => ( // 匹配分支处理
                q.conn_id.clone(), // 执行语句
                only_selected.unwrap_or_else(|| q.sql.clone()), // 执行语句
            ), // 结束代码块
            _ => return, // 匹配分支处理
        }; // 结束代码块
        if !self.ensure_engine(&conn_id) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let kind = self.state.conn(&conn_id).map(|c| c.kind); // 绑定变量 kind
        let results = if kind == Some(DbKind::PostgreSql) { // 绑定变量 results
            let conn = self.state.conn(&conn_id).cloned().unwrap(); // 绑定变量 conn
            let script = if !self.state.store.settings.auto_commit && !sql_text.trim().is_empty() { // 绑定变量 script
                format!("BEGIN;\n{}\nCOMMIT;", sql_text) // 格式化字符串
            } else { // 否则分支
                sql_text.clone() // 执行语句
            }; // 结束代码块
            self.services.pg_run(&conn, &script) // 执行语句
        } else if !self.state.store.settings.auto_commit { // 否则若满足条件
            self.engines // 执行语句
                .get(&conn_id) // 调用方法 get
                .unwrap() // 提取结果值
                .run_script_atomic(&sql_text) // 调用方法 run_script_atomic
        } else { // 否则分支
            self.engines.get(&conn_id).unwrap().run_script(&sql_text) // 执行语句
        }; // 结束代码块
        let msg = summarize(&results); // 绑定变量 msg
        let visible_rows = results // 绑定变量 visible_rows
            .iter() // 调用方法 iter
            .map(|r| r.rows.len().min(QUERY_PAGE_ROWS)) // 映射转换值
            .collect(); // 收集为集合
        if let TabKind::Query(q) = &mut self.state.tabs[idx].kind { // 模式匹配条件分支
            q.results = results; // 赋值 q.results
            q.visible_rows = visible_rows; // 赋值 q.visible_rows
            q.active_result = 0; // 赋值 q.active_result
            q.message = msg.clone(); // 赋值 q.message
        } // 结束代码块
        self.state.log(msg); // 执行语句
    } // 结束代码块

    pub fn open_designer(&mut self, conn_id: String, table: Option<String>) { // 定义公开函数 open_designer
        if !self.ensure_engine(&conn_id) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let eng = self.engines.get(&conn_id).unwrap(); // 绑定变量 eng
        let (name, columns) = match &table { // 解构绑定变量
            Some(t) => (t.clone(), eng.columns(t)), // 构造有值选项
            None => ( // 匹配分支处理
                "new_table".to_string(), // 执行语句
                vec![ // 执行语句
                    Column { // 构造或分支 Column
                        cid: 0, // 字段/参数 cid
                        name: "id".into(), // 字段/参数 name
                        decl_type: "INTEGER".into(), // 字段/参数 decl_type
                        notnull: true, // 字段/参数 notnull
                        default: None, // 字段/参数 default
                        pk: true, // 字段/参数 pk
                    }, // 结束代码块
                    Column { // 构造或分支 Column
                        cid: 1, // 字段/参数 cid
                        name: "name".into(), // 字段/参数 name
                        decl_type: "TEXT".into(), // 字段/参数 decl_type
                        notnull: false, // 字段/参数 notnull
                        default: None, // 字段/参数 default
                        pk: false, // 字段/参数 pk
                    }, // 结束代码块
                ], // 结束代码块
            ), // 结束代码块
        }; // 结束代码块
        self.state.push_tab(TabKind::Designer(DesignerDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            original: table, // 字段/参数 original
            name, // 传入或列举 name
            columns, // 传入或列举 columns
            error: String::new(), // 字段/参数 error
        })); // 执行语句
    } // 结束代码块

    pub fn save_designer(&mut self, idx: usize) { // 定义公开函数 save_designer
        let (conn_id, original, name, columns) = match &self.state.tabs[idx].kind { // 解构绑定变量
            TabKind::Designer(d) => ( // 匹配分支处理
                d.conn_id.clone(), // 执行语句
                d.original.clone(), // 执行语句
                d.name.clone(), // 执行语句
                d.columns.clone(), // 执行语句
            ), // 结束代码块
            _ => return, // 匹配分支处理
        }; // 结束代码块
        if name.trim().is_empty() { // 条件判断
            if let TabKind::Designer(d) = &mut self.state.tabs[idx].kind { // 模式匹配条件分支
                d.error = "表名不能为空".into(); // 赋值 d.error
            } // 结束代码块
            return; // 返回结果
        } // 结束代码块
        if !self.ensure_engine(&conn_id) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let eng = self.engines.get(&conn_id).unwrap(); // 绑定变量 eng
        let res = (|| -> anyhow::Result<()> { // 绑定变量 res
            let colsdef = sql::build_create_table(&columns)?; // 绑定变量 colsdef
            if original.is_some() { // 条件判断
                let old = eng.columns(&name); // 绑定变量 old
                for c in &columns { // 遍历循环
                    if !old.iter().any(|o| o.name == c.name) { // 条件判断
                        let mut d = format!( // 声明可变变量 d
                            "ALTER TABLE {} ADD COLUMN {} {}", // 执行语句
                            sql::quote_ident(&name), // 字段/参数 sql
                            sql::quote_ident(&c.name), // 字段/参数 sql
                            if c.decl_type.is_empty() { // 条件判断
                                "TEXT" // 执行语句
                            } else { // 否则分支
                                &c.decl_type // 执行语句
                            } // 结束代码块
                        ); // 执行语句
                        if let Some(def) = &c.default { // 模式匹配条件分支
                            if !def.is_empty() { // 条件判断
                                d.push_str(&format!(" DEFAULT {}", def)); // 执行语句
                            } // 结束代码块
                        } // 结束代码块
                        eng.execute_ddl(&d)?; // 错误向上传播
                    } // 结束代码块
                } // 结束代码块
            } else { // 否则分支
                let ddl = format!("CREATE TABLE {} ({})", sql::quote_ident(&name), colsdef); // 绑定变量 ddl
                eng.execute_ddl(&ddl)?; // 错误向上传播
            } // 结束代码块
            Ok(()) // 返回成功结果
        })(); // 执行语句
        match res { // 模式匹配分支
            Ok(_) => { // 返回成功结果
                self.state.log(format!("已保存表结构: {}", name)); // 执行语句
                if let TabKind::Designer(d) = &mut self.state.tabs[idx].kind { // 模式匹配条件分支
                    d.error.clear(); // 执行语句
                    d.original = Some(name.clone()); // 赋值 d.original
                } // 结束代码块
                self.open_table(conn_id, name); // 调用 open_table
            } // 结束代码块
            Err(e) => { // 返回错误结果
                if let TabKind::Designer(d) = &mut self.state.tabs[idx].kind { // 模式匹配条件分支
                    d.error = e.to_string(); // 赋值 d.error
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    pub fn open_er(&mut self, conn_id: String) { // 定义公开函数 open_er
        if !self.ensure_engine(&conn_id) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let eng = self.engines.get(&conn_id).unwrap(); // 绑定变量 eng
        let objs = eng.objects(); // 绑定变量 objs
        let mut tables = Vec::new(); // 声明可变变量 tables
        for o in objs.iter().filter(|o| o.kind == ObjKind::Table) { // 遍历循环
            let cols = eng.columns(&o.name).into_iter().map(|c| c.name).collect(); // 绑定变量 cols
            tables.push((o.name.clone(), cols)); // 执行语句
        } // 结束代码块
        let fks = eng.foreign_keys(); // 绑定变量 fks
        let mut pos = HashMap::new(); // 声明可变变量 pos
        let mut x = 40.0; // 声明可变变量 x
        let mut y = 40.0; // 声明可变变量 y
        for (i, (name, _)) in tables.iter().enumerate() { // 遍历循环
            pos.insert(name.clone(), (x, y)); // 执行语句
            x += 260.0; // 执行语句
            if (i + 1) % 3 == 0 { // 条件判断
                x = 40.0; // 赋值 x
                y += 220.0; // 执行语句
            } // 结束代码块
        } // 结束代码块
        self.state.push_tab(TabKind::Er(ErDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            tables, // 传入或列举 tables
            fks, // 传入或列举 fks
            pos, // 传入或列举 pos
            zoom: 1.0, // 字段/参数 zoom
        })); // 执行语句
    } // 结束代码块

    pub fn open_query_builder(&mut self, conn_id: String) { // 定义公开函数 open_query_builder
        if !self.ensure_engine(&conn_id) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let eng = self.engines.get(&conn_id).unwrap(); // 绑定变量 eng
        let tables = eng.objects(); // 绑定变量 tables
        let first = tables.first().map(|t| t.name.clone()).unwrap_or_default(); // 绑定变量 first
        let cols = if first.is_empty() { // 绑定变量 cols
            Vec::new() // 执行语句
        } else { // 否则分支
            eng.columns(&first) // 执行语句
                .into_iter() // 调用方法 into_iter
                .map(|c| (c.name, true)) // 映射转换值
                .collect() // 收集为集合
        }; // 结束代码块
        self.state.push_tab(TabKind::QueryBuilder(QbDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            table: first, // 字段/参数 table
            cols, // 传入或列举 cols
            where_col: String::new(), // 泛型约束条件
            where_op: "=".into(), // 泛型约束条件
            where_val: String::new(), // 泛型约束条件
            order_col: String::new(), // 字段/参数 order_col
            desc: false, // 字段/参数 desc
            limit: "100".into(), // 字段/参数 limit
            preview: QueryResult::default(), // 字段/参数 preview
            status: String::new(), // 字段/参数 status
        })); // 执行语句
    } // 结束代码块

    pub fn open_export(&mut self, conn_id: String, table: String) { // 定义公开函数 open_export
        let path = self.services.default_export_path(); // 绑定变量 path
        self.state.push_tab(TabKind::Export(ExportDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            table, // 传入或列举 table
            format: "CSV".into(), // 字段/参数 format
            path, // 传入或列举 path
            status: String::new(), // 字段/参数 status
        })); // 执行语句
    } // 结束代码块

    pub fn open_import(&mut self, conn_id: String, table: String) { // 定义公开函数 open_import
        self.state.push_tab(TabKind::Import(ImportDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            table, // 传入或列举 table
            format: "CSV".into(), // 字段/参数 format
            path: String::new(), // 字段/参数 path
            status: String::new(), // 字段/参数 status
        })); // 执行语句
    } // 结束代码块

    pub fn open_backup(&mut self, conn_id: String) { // 定义公开函数 open_backup
        let path = self.services.default_backup_path(); // 绑定变量 path
        self.state.push_tab(TabKind::Backup(BackupDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            path, // 传入或列举 path
            status: String::new(), // 字段/参数 status
        })); // 执行语句
    } // 结束代码块

    pub fn open_monitor(&mut self, conn_id: String) { // 定义公开函数 open_monitor
        self.state.push_tab(TabKind::Monitor(MonitorDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            stats: Vec::new(), // 字段/参数 stats
        })); // 执行语句
    } // 结束代码块

    pub fn open_profiling(&mut self, conn_id: String, table: String) { // 定义公开函数 open_profiling
        self.state.push_tab(TabKind::Profiling(ProfileDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            table, // 传入或列举 table
            stats: Vec::new(), // 字段/参数 stats
            computed: false, // 字段/参数 computed
        })); // 执行语句
    } // 结束代码块

    pub fn open_datagen(&mut self, conn_id: String, table: String) { // 定义公开函数 open_datagen
        self.state.push_tab(TabKind::DataGen(GenDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            table, // 传入或列举 table
            count: 50, // 字段/参数 count
            status: String::new(), // 字段/参数 status
        })); // 执行语句
    } // 结束代码块

    pub fn open_chart(&mut self, conn_id: String) { // 定义公开函数 open_chart
        let sql_text = // 绑定变量 sql_text
            "SELECT country, COUNT(*) AS cnt FROM customers GROUP BY country ORDER BY cnt DESC" // 执行语句
                .to_string(); // 类型/字符串转换
        let data = if let Some(e) = self.engines.get(&conn_id) { // 绑定变量 data
            e.query(&sql_text) // 执行语句
        } else { // 否则分支
            QueryResult::default() // 执行语句
        }; // 结束代码块
        self.state.push_tab(TabKind::Chart(ChartDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            sql: sql_text, // 字段/参数 sql
            data, // 传入或列举 data
            kind: ChartKind::Bar, // 字段/参数 kind
            label_col: 0, // 字段/参数 label_col
            value_col: 1, // 字段/参数 value_col
            status: String::new(), // 字段/参数 status
        })); // 执行语句
    } // 结束代码块

    pub fn open_ai(&mut self, conn_id: String) { // 定义公开函数 open_ai
        self.state.push_tab(TabKind::Ai(AiDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            prompt: String::new(), // 字段/参数 prompt
            answer: String::new(), // 字段/参数 answer
        })); // 执行语句
    } // 结束代码块

    pub fn open_dict(&mut self, conn_id: String, table: String) { // 定义公开函数 open_dict
        self.state.push_tab(TabKind::Dict(DictDoc { conn_id, table })); // 执行语句
    } // 结束代码块

    pub fn open_snippets(&mut self) { // 定义公开函数 open_snippets
        self.state.push_tab(TabKind::Snippet(SnippetDoc { // 执行语句
            selected: None, // 字段/参数 selected
            edit_name: String::new(), // 字段/参数 edit_name
            edit_sql: String::new(), // 字段/参数 edit_sql
        })); // 执行语句
    } // 结束代码块

    pub fn open_report(&mut self, conn_id: String) { // 定义公开函数 open_report
        self.state.push_tab(TabKind::Report(ReportDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            title: "销售报表".into(), // 字段/参数 title
            sql: "SELECT * FROM v_order_summary".into(), // 字段/参数 sql
            data: QueryResult::default(), // 字段/参数 data
            computed: false, // 字段/参数 computed
            status: String::new(), // 字段/参数 status
        })); // 执行语句
    } // 结束代码块

    pub fn open_automation(&mut self, conn_id: String) { // 定义公开函数 open_automation
        self.state.push_tab(TabKind::Automation(AutoDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            tasks: vec![ // 字段/参数 tasks
                "每日备份 (每日 02:00)".into(), // 执行语句
                "数据同步 customers -> warehouse".into(), // 执行语句
            ], // 结束代码块
        })); // 执行语句
    } // 结束代码块

    pub fn open_users(&mut self, conn_id: String) { // 定义公开函数 open_users
        self.state.push_tab(TabKind::Users(UsersDoc { conn_id })); // 执行语句
    } // 结束代码块

    pub fn open_masking(&mut self, conn_id: String, table: String) { // 定义公开函数 open_masking
        if !self.ensure_engine(&conn_id) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let column = self // 绑定变量 column
            .engines // 调用方法 engines
            .get(&conn_id) // 调用方法 get
            .map(|e| { // 映射转换值
                e.columns(&table) // 执行语句
                    .into_iter() // 调用方法 into_iter
                    .find(|c| !c.pk) // 调用方法 find
                    .map(|c| c.name) // 映射转换值
                    .unwrap_or_default() // 调用方法 unwrap_or_default
            }) // 结束代码块
            .unwrap_or_default(); // 调用方法 unwrap_or_default
        if table.is_empty() { // 条件判断
            let t = self // 绑定变量 t
                .engines // 调用方法 engines
                .get(&conn_id) // 调用方法 get
                .and_then(|e| { // 映射转换值
                    e.objects() // 执行语句
                        .into_iter() // 调用方法 into_iter
                        .find(|o| o.kind == ObjKind::Table) // 调用方法 find
                        .map(|o| o.name) // 映射转换值
                }) // 结束代码块
                .unwrap_or_default(); // 调用方法 unwrap_or_default
            if t.is_empty() { // 条件判断
                return; // 返回结果
            } // 结束代码块
            return self.open_masking(conn_id, t); // 返回结果
        } // 结束代码块
        self.state.push_tab(TabKind::Masking(MaskingDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            table, // 传入或列举 table
            column, // 传入或列举 column
            rule: "全遮蔽 (***)".into(), // 字段/参数 rule
            status: String::new(), // 字段/参数 status
        })); // 执行语句
    } // 结束代码块

    pub fn open_sync(&mut self, conn_id: String) { // 定义公开函数 open_sync
        let dst = self // 绑定变量 dst
            .state // 调用方法 state
            .store // 调用方法 store
            .connections // 调用方法 connections
            .iter() // 调用方法 iter
            .find(|c| c.id != conn_id) // 调用方法 find
            .map(|c| c.id.clone()) // 映射转换值
            .unwrap_or_else(|| conn_id.clone()); // 调用方法 unwrap_or_else
        let table = self // 绑定变量 table
            .engines // 调用方法 engines
            .get(&conn_id) // 调用方法 get
            .and_then(|e| { // 映射转换值
                e.objects() // 执行语句
                    .into_iter() // 调用方法 into_iter
                    .find(|o| o.kind == ObjKind::Table) // 调用方法 find
                    .map(|o| o.name) // 映射转换值
            }) // 结束代码块
            .unwrap_or_default(); // 调用方法 unwrap_or_default
        self.state.push_tab(TabKind::Sync(SyncDoc { // 执行语句
            src_conn: conn_id, // 字段/参数 src_conn
            dst_conn: dst, // 字段/参数 dst_conn
            table, // 传入或列举 table
            mode: "数据同步".into(), // 字段/参数 mode
            diff: Vec::new(), // 字段/参数 diff
            status: String::new(), // 字段/参数 status
        })); // 执行语句
    } // 结束代码块

    pub fn open_history(&mut self) { // 定义公开函数 open_history
        if let Some(p) = self // 模式匹配条件分支
            .state // 调用方法 state
            .tabs // 调用方法 tabs
            .iter() // 调用方法 iter
            .position(|t| matches!(t.kind, TabKind::History(_))) // 调用方法 position
        { // 开始代码块
            self.state.active = p; // 赋值 self.state.active
        } else { // 否则分支
            self.state.push_tab(TabKind::History(HistoryDoc { selected: None })); // 执行语句
        } // 结束代码块
    } // 结束代码块

    pub fn open_objects(&mut self, conn_id: String, table: String) { // 定义公开函数 open_objects
        if !self.ensure_engine(&conn_id) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let table = if table.is_empty() { // 绑定变量 table
            self.engines // 执行语句
                .get(&conn_id) // 调用方法 get
                .and_then(|e| { // 映射转换值
                    e.objects() // 执行语句
                        .into_iter() // 调用方法 into_iter
                        .find(|o| o.kind == ObjKind::Table) // 调用方法 find
                        .map(|o| o.name) // 映射转换值
                }) // 结束代码块
                .unwrap_or_default() // 调用方法 unwrap_or_default
        } else { // 否则分支
            table // 执行语句
        }; // 结束代码块
        self.state.push_tab(TabKind::Objects(ObjectsDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            table, // 传入或列举 table
            kind: "索引".into(), // 字段/参数 kind
            new_name: String::new(), // 字段/参数 new_name
            new_sql: String::new(), // 字段/参数 new_sql
            unique: false, // 字段/参数 unique
            status: String::new(), // 字段/参数 status
        })); // 执行语句
    } // 结束代码块

    pub fn open_pump(&mut self, conn_id: String) { // 定义公开函数 open_pump
        let path = self // 绑定变量 path
            .services // 调用方法 services
            .default_export_dir() // 调用方法 default_export_dir
            .join("dump.sql") // 调用方法 join
            .to_string_lossy() // 调用方法 to_string_lossy
            .to_string(); // 类型/字符串转换
        self.state.push_tab(TabKind::Pump(PumpDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            table: String::new(), // 字段/参数 table
            path, // 传入或列举 path
            status: String::new(), // 字段/参数 status
        })); // 执行语句
    } // 结束代码块

    pub fn open_schema(&mut self, conn_id: String) { // 定义公开函数 open_schema
        self.state.push_tab(TabKind::Schema(SchemaDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            rows: Vec::new(), // 字段/参数 rows
            computed: false, // 字段/参数 computed
        })); // 执行语句
    } // 结束代码块

    pub fn open_outline(&mut self, conn_id: String) { // 定义公开函数 open_outline
        self.state.push_tab(TabKind::Outline(OutlineDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            sql: "SELECT c.name, c.country, COUNT(o.id) AS orders\nFROM customers c\nLEFT JOIN orders o ON o.customer_id = c.id\nGROUP BY c.id\nORDER BY orders DESC;".into(), // 字段/参数 sql
            message: String::new(), // 字段/参数 message
        })); // 执行语句
    } // 结束代码块

    pub fn open_model(&mut self, conn_id: String) { // 定义公开函数 open_model
        if !self.ensure_engine(&conn_id) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let (tables, fks) = self.model_tables(&conn_id); // 解构绑定变量
        let cmp = self // 绑定变量 cmp
            .state // 调用方法 state
            .store // 调用方法 store
            .connections // 调用方法 connections
            .iter() // 调用方法 iter
            .find(|c| c.id != conn_id) // 调用方法 find
            .map(|c| c.id.clone()) // 映射转换值
            .unwrap_or_else(|| conn_id.clone()); // 调用方法 unwrap_or_else
        let sql_path = self // 绑定变量 sql_path
            .services // 调用方法 services
            .default_export_dir() // 调用方法 default_export_dir
            .join("model.sql") // 调用方法 join
            .to_string_lossy() // 调用方法 to_string_lossy
            .to_string(); // 类型/字符串转换
        self.state.push_tab(TabKind::Model(ModelDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            view: "逻辑模型".into(), // 字段/参数 view
            tables, // 传入或列举 tables
            fks, // 传入或列举 fks
            cmp_conn: cmp, // 字段/参数 cmp_conn
            diff: Vec::new(), // 字段/参数 diff
            status: String::new(), // 字段/参数 status
            sql_path, // 传入或列举 sql_path
        })); // 执行语句
    } // 结束代码块

    pub fn reload_model( // 定义公开函数 reload_model
        &self, // 执行语句
        conn_id: &str, // 字段/参数 conn_id
    ) -> ( // 执行语句
        Vec<(String, Vec<String>)>, // 执行语句
        Vec<(String, String, String, String)>, // 执行语句
    ) { // 执行语句
        self.model_tables(conn_id) // 调用 model_tables
    } // 结束代码块

    fn model_tables( // 定义函数 model_tables
        &self, // 执行语句
        conn_id: &str, // 字段/参数 conn_id
    ) -> ( // 执行语句
        Vec<(String, Vec<String>)>, // 执行语句
        Vec<(String, String, String, String)>, // 执行语句
    ) { // 执行语句
        if let Some(eng) = self.engines.get(conn_id) { // 模式匹配条件分支
            let mut tables = Vec::new(); // 声明可变变量 tables
            for o in eng // 遍历循环
                .objects() // 调用方法 objects
                .into_iter() // 调用方法 into_iter
                .filter(|o| o.kind == ObjKind::Table) // 按条件过滤
            { // 开始代码块
                let cols = eng // 绑定变量 cols
                    .columns(&o.name) // 调用方法 columns
                    .into_iter() // 调用方法 into_iter
                    .map(|c| format!("{} {}", c.name, c.decl_type)) // 映射转换值
                    .collect(); // 收集为集合
                tables.push((o.name, cols)); // 执行语句
            } // 结束代码块
            (tables, eng.foreign_keys()) // 执行语句
        } else { // 否则分支
            (Vec::new(), Vec::new()) // 执行语句
        } // 结束代码块
    } // 结束代码块

    pub fn open_find(&mut self, conn_id: String) { // 定义公开函数 open_find
        self.state.push_tab(TabKind::Find(FindDoc { // 执行语句
            conn_id, // 传入或列举 conn_id
            needle: String::new(), // 字段/参数 needle
            hits: Vec::new(), // 字段/参数 hits
            status: String::new(), // 字段/参数 status
        })); // 执行语句
    } // 结束代码块

    pub fn open_transfer(&mut self, conn_id: String) { // 定义公开函数 open_transfer
        let src = conn_id; // 绑定变量 src
        let dst = self // 绑定变量 dst
            .state // 调用方法 state
            .store // 调用方法 store
            .connections // 调用方法 connections
            .first() // 调用方法 first
            .map(|c| c.id.clone()) // 映射转换值
            .unwrap_or(src.clone()); // 调用方法 unwrap_or
        let table = if let Some(eng) = self.engines.get(&src) { // 绑定变量 table
            eng.objects() // 执行语句
                .into_iter() // 调用方法 into_iter
                .find(|o| o.kind == ObjKind::Table) // 调用方法 find
                .map(|o| o.name) // 映射转换值
                .unwrap_or_default() // 调用方法 unwrap_or_default
        } else { // 否则分支
            String::new() // 执行语句
        }; // 结束代码块
        let cols = if let Some(eng) = self.engines.get(&src) { // 绑定变量 cols
            if table.is_empty() { // 条件判断
                Vec::new() // 执行语句
            } else { // 否则分支
                eng.columns(&table) // 执行语句
                    .into_iter() // 调用方法 into_iter
                    .map(|c| (c.name, true)) // 映射转换值
                    .collect() // 收集为集合
            } // 结束代码块
        } else { // 否则分支
            Vec::new() // 执行语句
        }; // 结束代码块
        let dst_table = table.clone(); // 绑定变量 dst_table
        self.state.push_tab(TabKind::Transfer(TransferDoc { // 执行语句
            src_conn: src, // 字段/参数 src_conn
            dst_conn: dst, // 字段/参数 dst_conn
            table, // 传入或列举 table
            dst_table, // 传入或列举 dst_table
            cols, // 传入或列举 cols
            where_clause: String::new(), // 泛型约束条件
            overwrite: false, // 字段/参数 overwrite
            status: String::new(), // 字段/参数 status
        })); // 执行语句
    } // 结束代码块

    pub fn open_settings(&mut self) { // 定义公开函数 open_settings
        if let Some(p) = self // 模式匹配条件分支
            .state // 调用方法 state
            .tabs // 调用方法 tabs
            .iter() // 调用方法 iter
            .position(|t| matches!(t.kind, TabKind::Settings)) // 调用方法 position
        { // 开始代码块
            self.state.active = p; // 赋值 self.state.active
        } else { // 否则分支
            self.state.push_tab(TabKind::Settings); // 执行语句
        } // 结束代码块
    } // 结束代码块

    pub fn new_connection(&mut self, kind: DbKind) { // 定义公开函数 new_connection
        self.state.dialog = Some(Dialog::Conn(ConnectionForm { // 赋值 self.state.dialog
            conn: Connection::new(kind), // 字段/参数 conn
            is_new: true, // 字段/参数 is_new
            error: String::new(), // 字段/参数 error
        })); // 执行语句
    } // 结束代码块

    pub fn edit_connection(&mut self, id: String) { // 定义公开函数 edit_connection
        if let Some(c) = self.state.conn(&id) { // 模式匹配条件分支
            self.state.dialog = Some(Dialog::Conn(ConnectionForm { // 赋值 self.state.dialog
                conn: c.clone(), // 字段/参数 conn
                is_new: false, // 字段/参数 is_new
                error: String::new(), // 字段/参数 error
            })); // 执行语句
        } // 结束代码块
    } // 结束代码块

    pub fn commit_connection(&mut self, conn: Connection, is_new: bool) { // 定义公开函数 commit_connection
        if conn.name.trim().is_empty() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        if is_new { // 条件判断
            self.state.store.connections.push(conn.clone()); // 执行语句
        } else if let Some(existing) = self // 否则若满足条件
            .state // 调用方法 state
            .store // 调用方法 store
            .connections // 调用方法 connections
            .iter_mut() // 调用方法 iter_mut
            .find(|c| c.id == conn.id) // 调用方法 find
        { // 开始代码块
            *existing = conn.clone(); // 赋值 *existing
        } // 结束代码块
        self.engines.remove(&conn.id); // 执行语句
        self.save_store_ignore_error(); // 调用 save_store_ignore_error
        self.state.log(format!("已保存连接: {}", conn.name)); // 执行语句
        self.open_connection(conn.id); // 调用 open_connection
    } // 结束代码块

    pub fn delete_connection(&mut self, id: String) { // 定义公开函数 delete_connection
        self.engines.remove(&id); // 执行语句
        self.state.store.connections.retain(|c| c.id != id); // 执行语句
        self.save_store_ignore_error(); // 调用 save_store_ignore_error
        self.state.log("已删除连接"); // 执行语句
    } // 结束代码块

    pub fn request_delete_connection(&mut self, id: String) { // 定义公开函数 request_delete_connection
        let name = self // 绑定变量 name
            .state // 调用方法 state
            .conn(&id) // 调用方法 conn
            .map(|c| c.name.clone()) // 映射转换值
            .unwrap_or_default(); // 调用方法 unwrap_or_default
        self.state.dialog = Some(Dialog::Confirm(ConfirmData { // 赋值 self.state.dialog
            title: "删除连接".into(), // 字段/参数 title
            msg: format!("确定要删除连接 “{}” 吗？此操作不可撤销。", name), // 字段/参数 msg
            action: Act::DeleteConnection(id), // 字段/参数 action
        })); // 执行语句
    } // 结束代码块

    pub fn process_act(&mut self, act: Act) { // 定义公开函数 process_act
        match act { // 模式匹配分支
            Act::DeleteConnection(id) => self.delete_connection(id), // 匹配分支处理
            Act::DropTable(conn_id, table) => { // 匹配分支处理
                if let Some(eng) = self.engines.get(&conn_id) { // 模式匹配条件分支
                    let _ = eng.execute_ddl(&format!("DROP TABLE IF EXISTS {}", sql::quote_ident(&table))); // 绑定变量 _
                } // 结束代码块
                self.state.log(format!("已删除表: {table}")); // 执行语句
                self.state.tabs.retain(|t| { // 执行语句
                    !matches!(&t.kind, TabKind::Table(td) if td.conn_id == conn_id && td.table == table) // 执行语句
                }); // 结束代码块
            } // 结束代码块
            Act::DeleteRow(conn_id, table, rowid) => { // 匹配分支处理
                if let Some(eng) = self.engines.get(&conn_id) { // 模式匹配条件分支
                    let _ = eng.delete_row(&table, rowid); // 绑定变量 _
                } // 结束代码块
                for i in 0..self.state.tabs.len() { // 遍历循环
                    if matches!(&self.state.tabs[i].kind, TabKind::Table(td) if td.conn_id == conn_id && td.table == table) // 条件判断
                    { // 开始代码块
                        self.refresh_table_doc(i); // 调用 refresh_table_doc
                    } // 结束代码块
                } // 结束代码块
                self.state.log("已删除行"); // 执行语句
            } // 结束代码块
            Act::OpenSqliteFile(conn_id) => { // 匹配分支处理
                let path = self // 绑定变量 path
                    .services // 调用方法 services
                    .default_export_dir() // 调用方法 default_export_dir
                    .join("sampledb.sqlite") // 调用方法 join
                    .to_string_lossy() // 调用方法 to_string_lossy
                    .to_string(); // 类型/字符串转换
                if !std::path::Path::new(&path).exists() { // 条件判断
                    let _ = self.services.seed_sample_file(&path); // 绑定变量 _
                } // 结束代码块
                if let Some(c) = self // 模式匹配条件分支
                    .state // 调用方法 state
                    .store // 调用方法 store
                    .connections // 调用方法 connections
                    .iter_mut() // 调用方法 iter_mut
                    .find(|c| c.id == conn_id) // 调用方法 find
                { // 开始代码块
                    c.sqlite_path = path.clone(); // 赋值 c.sqlite_path
                } // 结束代码块
                self.engines.remove(&conn_id); // 执行语句
                self.save_store_ignore_error(); // 调用 save_store_ignore_error
                self.open_connection(conn_id); // 调用 open_connection
                self.state.log(format!("SQLite 文件: {path}")); // 执行语句
            } // 结束代码块
            Act::ExportPath(_) | Act::BackupPath(_) | Act::Noop => {} // 匹配分支处理
        } // 结束代码块
        self.state.dialog = None; // 赋值 self.state.dialog
    } // 结束代码块

    pub fn save_snippets(&mut self) { // 定义公开函数 save_snippets
        self.save_store_ignore_error(); // 调用 save_store_ignore_error
    } // 结束代码块

    pub fn add_snippet(&mut self, name: String, sql_text: String) { // 定义公开函数 add_snippet
        if name.trim().is_empty() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.state // 执行语句
            .store // 调用方法 store
            .snippets // 调用方法 snippets
            .push(Snippet { name, sql: sql_text }); // 追加元素
        self.save_store_ignore_error(); // 调用 save_store_ignore_error
    } // 结束代码块
} // 结束代码块

/// 结果摘要函数。
pub fn summarize(results: &[QueryResult]) -> String { // 定义公开函数 summarize
    let mut lines = Vec::new(); // 声明可变变量 lines
    for r in results { // 遍历循环
        if let Some(e) = &r.error { // 模式匹配条件分支
            lines.push(format!("错误: {}", e)); // 执行语句
        } else if r.is_select { // 否则若满足条件
            lines.push(format!( // 执行语句
                "查询成功: {} 行 ({:.1} ms)", // 执行语句
                r.rows.len(), // 执行语句
                r.elapsed_ms // 执行语句
            )); // 执行语句
            if r.truncated { // 条件判断
                lines.push(format!( // 执行语句
                    "结果已截断，仅显示前 {} 行；请加 LIMIT 或使用导出获取完整数据", // 执行语句
                    r.rows.len() // 执行语句
                )); // 执行语句
            } // 结束代码块
        } else { // 否则分支
            lines.push(format!( // 执行语句
                "执行成功: {} 行受影响 ({:.1} ms)", // 执行语句
                r.affected, r.elapsed_ms // 执行语句
            )); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if lines.is_empty() { // 条件判断
        "无语句".into() // 执行语句
    } else { // 否则分支
        lines.join(" | ") // 执行语句
    } // 结束代码块
} // 结束代码块

/// 取连接 ID 的前 4 位短标识。
pub fn short_id(id: &str) -> String { // 定义公开函数 short_id
    id.chars().take(4).collect() // 执行语句
} // 结束代码块
