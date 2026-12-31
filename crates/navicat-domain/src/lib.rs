//! 领域层：数据模型、纯 SQL 辅助函数、数据库引擎契约与工作区状态。

pub mod engine; // 声明子模块 engine
pub mod fs; // 声明子模块 fs
pub mod model; // 声明子模块 model
pub mod sql; // 声明子模块 sql
pub mod state; // 声明子模块 state

pub use engine::{AppServices, DbEngine}; // 引入模块 engine::
pub use model::{ // 引入模块 model::
    Column, Connection, DbKind, DbObject, ObjKind, QueryResult, Settings, Snippet, StoreData, // 构造或分支 Column
    UI_ROW_LIMIT, // 构造或分支 UI_ROW_LIMIT
}; // 结束代码块
pub use state::{ // 引入模块 state::
    short_id, summarize, Act, AiDoc, AutoDoc, BackupDoc, ChartDoc, ChartKind, ConfirmData, // 执行语句
    DesignerDoc, Dialog, DictDoc, ErDoc, ExportDoc, FindDoc, GenDoc, HistoryDoc, ImportDoc, // 构造或分支 DesignerDoc
    InputData, MaskingDoc, ModelDoc, MonitorDoc, ObjectsDoc, OutlineDoc, ProfileDoc, PumpDoc, // 构造或分支 InputData
    QbDoc, QueryDoc, ReportDoc, SchemaDoc, SnippetDoc, SyncDoc, Tab, TabKind, TableDoc, // 构造或分支 QbDoc
    TransferDoc, UiDrawCtx, UsersDoc, WorkspaceState, PROJECT_NAME, QUERY_PAGE_ROWS, // 构造或分支 TransferDoc
}; // 结束代码块
