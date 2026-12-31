//! 23 个数据库工具页视图层（拆分为 4 个高内聚子模块）。
//! 仅依赖 `navicat-domain` 与 `navicat-ui-kit`，与 `navicat-ui-workspace` 及存储/驱动层完全解耦。

pub mod analytics; // 声明子模块 analytics
pub mod data_flow; // 声明子模块 data_flow
pub mod governance; // 声明子模块 governance
pub mod ops_ai; // 声明子模块 ops_ai

use navicat_domain::{ObjKind, TabKind, UiDrawCtx}; // 引入模块 navicat_domain::
use navicat_ui_kit::{tool_header, Palette}; // 引入模块 navicat_ui_kit::

pub use navicat_domain::sql::{analyze_sql, find_in_db, import_json_text, mask_value}; // 引入模块 navicat_domain::sql::

/// 分发渲染所有工具类标签页。
pub fn draw(app: &mut UiDrawCtx<'_>, pal: &mut Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 draw
    let is = match &app.state.tabs[idx].kind { // 绑定变量 is
        TabKind::Transfer(_) => "transfer", // 匹配分支处理
        TabKind::Export(_) => "export", // 匹配分支处理
        TabKind::Import(_) => "import", // 匹配分支处理
        TabKind::Backup(_) => "backup", // 匹配分支处理
        TabKind::Monitor(_) => "monitor", // 匹配分支处理
        TabKind::Profiling(_) => "profiling", // 匹配分支处理
        TabKind::DataGen(_) => "datagen", // 匹配分支处理
        TabKind::Chart(_) => "chart", // 匹配分支处理
        TabKind::Dict(_) => "dict", // 匹配分支处理
        TabKind::Report(_) => "report", // 匹配分支处理
        TabKind::Automation(_) => "automation", // 匹配分支处理
        TabKind::Users(_) => "users", // 匹配分支处理
        TabKind::Ai(_) => "ai", // 匹配分支处理
        TabKind::Snippet(_) => "snippet", // 匹配分支处理
        TabKind::Masking(_) => "masking", // 匹配分支处理
        TabKind::Sync(_) => "sync", // 匹配分支处理
        TabKind::History(_) => "history", // 匹配分支处理
        TabKind::Objects(_) => "objects", // 匹配分支处理
        TabKind::Pump(_) => "pump", // 匹配分支处理
        TabKind::Schema(_) => "schema", // 匹配分支处理
        TabKind::Outline(_) => "outline", // 匹配分支处理
        TabKind::Model(_) => "model", // 匹配分支处理
        TabKind::Find(_) => "find", // 匹配分支处理
        TabKind::Settings => "settings", // 匹配分支处理
        _ => "", // 匹配分支处理
    }; // 结束代码块
    match is { // 模式匹配分支
        "transfer" => data_flow::transfer(app, pal, ui, idx), // 匹配分支处理
        "export" => data_flow::export(app, pal, ui, idx), // 匹配分支处理
        "import" => data_flow::import(app, pal, ui, idx), // 匹配分支处理
        "backup" => data_flow::backup(app, pal, ui, idx), // 匹配分支处理
        "sync" => data_flow::sync(app, pal, ui, idx), // 匹配分支处理
        "pump" => data_flow::pump(app, pal, ui, idx), // 匹配分支处理
        "monitor" => analytics::monitor(app, pal, ui, idx), // 匹配分支处理
        "profiling" => analytics::profiling(app, pal, ui, idx), // 匹配分支处理
        "chart" => analytics::chart(app, pal, ui, idx), // 匹配分支处理
        "report" => analytics::report(app, pal, ui, idx), // 匹配分支处理
        "datagen" => governance::datagen(app, pal, ui, idx), // 匹配分支处理
        "dict" => governance::dict(app, pal, ui, idx), // 匹配分支处理
        "masking" => governance::masking(app, pal, ui, idx), // 匹配分支处理
        "objects" => governance::objects(app, pal, ui, idx), // 匹配分支处理
        "schema" => governance::schema(app, pal, ui, idx), // 匹配分支处理
        "model" => governance::model(app, pal, ui, idx), // 匹配分支处理
        "find" => governance::find(app, pal, ui, idx), // 匹配分支处理
        "automation" => ops_ai::automation(app, pal, ui, idx), // 匹配分支处理
        "users" => ops_ai::users(app, pal, ui, idx), // 匹配分支处理
        "ai" => ops_ai::ai(app, pal, ui, idx), // 匹配分支处理
        "snippet" => ops_ai::snippet(app, pal, ui, idx), // 匹配分支处理
        "history" => ops_ai::history(app, pal, ui, idx), // 匹配分支处理
        "outline" => ops_ai::outline(app, pal, ui, idx), // 匹配分支处理
        "settings" => ops_ai::settings(app, pal, ui), // 匹配分支处理
        _ => { // 匹配分支处理
            ui.label("未知页面"); // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

pub(crate) fn header( // 定义公开函数 header
    app: &UiDrawCtx<'_>, // 字段/参数 app
    pal: &Palette, // 字段/参数 pal
    ui: &mut egui::Ui, // 字段/参数 ui
    conn_id: &str, // 字段/参数 conn_id
    title: &str, // 字段/参数 title
) { // 执行语句
    tool_header(ui, app, pal, conn_id, title); // 调用 tool_header
} // 结束代码块

pub(crate) fn tables_of(app: &UiDrawCtx<'_>, conn_id: &str) -> Vec<String> { // 定义公开函数 tables_of
    app.engines // 执行语句
        .get(conn_id) // 调用方法 get
        .map(|e| { // 映射转换值
            e.objects() // 执行语句
                .into_iter() // 调用方法 into_iter
                .filter(|o| o.kind == ObjKind::Table) // 按条件过滤
                .map(|o| o.name) // 映射转换值
                .collect() // 收集为集合
        }) // 结束代码块
        .unwrap_or_default() // 调用方法 unwrap_or_default
} // 结束代码块

pub(crate) fn html_escape(s: &str) -> String { // 定义公开函数 html_escape
    s.replace('&', "&amp;") // 执行语句
        .replace('<', "&lt;") // 调用方法 replace
        .replace('>', "&gt;") // 调用方法 replace
        .replace('"', "&quot;") // 调用方法 replace
        .replace('\'', "&#39;") // 调用方法 replace
} // 结束代码块
