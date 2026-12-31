//! 领域层：数据模型、纯 SQL 辅助函数、数据库引擎契约与工作区状态。

pub mod engine;
pub mod fs;
pub mod model;
pub mod sql;
pub mod state;

pub use engine::{AppServices, DbEngine};
pub use model::{
    Column, Connection, DbKind, DbObject, ObjKind, QueryResult, Settings, Snippet, StoreData,
    UI_ROW_LIMIT,
};
pub use state::{
    short_id, summarize, Act, AiDoc, AutoDoc, BackupDoc, ChartDoc, ChartKind, ConfirmData,
    DesignerDoc, Dialog, DictDoc, ErDoc, ExportDoc, FindDoc, GenDoc, HistoryDoc, ImportDoc,
    InputData, MaskingDoc, ModelDoc, MonitorDoc, ObjectsDoc, OutlineDoc, ProfileDoc, PumpDoc,
    QbDoc, QueryDoc, ReportDoc, SchemaDoc, SnippetDoc, SyncDoc, Tab, TabKind, TableDoc,
    TransferDoc, UiDrawCtx, UsersDoc, WorkspaceState, PROJECT_NAME, QUERY_PAGE_ROWS,
};
