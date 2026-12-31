//! 23 个数据库工具页视图层（拆分为 4 个高内聚子模块）。
//! 仅依赖 `navicat-domain` 与 `navicat-ui-kit`，与 `navicat-ui-workspace` 及存储/驱动层完全解耦。

pub mod analytics;
pub mod data_flow;
pub mod governance;
pub mod ops_ai;

use navicat_domain::{ObjKind, TabKind, UiDrawCtx};
use navicat_ui_kit::{tool_header, Palette};

pub use navicat_domain::sql::{analyze_sql, find_in_db, import_json_text, mask_value};

/// 分发渲染所有工具类标签页。
pub fn draw(app: &mut UiDrawCtx<'_>, pal: &mut Palette, ui: &mut egui::Ui, idx: usize) {
    let is = match &app.state.tabs[idx].kind {
        TabKind::Transfer(_) => "transfer",
        TabKind::Export(_) => "export",
        TabKind::Import(_) => "import",
        TabKind::Backup(_) => "backup",
        TabKind::Monitor(_) => "monitor",
        TabKind::Profiling(_) => "profiling",
        TabKind::DataGen(_) => "datagen",
        TabKind::Chart(_) => "chart",
        TabKind::Dict(_) => "dict",
        TabKind::Report(_) => "report",
        TabKind::Automation(_) => "automation",
        TabKind::Users(_) => "users",
        TabKind::Ai(_) => "ai",
        TabKind::Snippet(_) => "snippet",
        TabKind::Masking(_) => "masking",
        TabKind::Sync(_) => "sync",
        TabKind::History(_) => "history",
        TabKind::Objects(_) => "objects",
        TabKind::Pump(_) => "pump",
        TabKind::Schema(_) => "schema",
        TabKind::Outline(_) => "outline",
        TabKind::Model(_) => "model",
        TabKind::Find(_) => "find",
        TabKind::Settings => "settings",
        _ => "",
    };
    match is {
        "transfer" => data_flow::transfer(app, pal, ui, idx),
        "export" => data_flow::export(app, pal, ui, idx),
        "import" => data_flow::import(app, pal, ui, idx),
        "backup" => data_flow::backup(app, pal, ui, idx),
        "sync" => data_flow::sync(app, pal, ui, idx),
        "pump" => data_flow::pump(app, pal, ui, idx),
        "monitor" => analytics::monitor(app, pal, ui, idx),
        "profiling" => analytics::profiling(app, pal, ui, idx),
        "chart" => analytics::chart(app, pal, ui, idx),
        "report" => analytics::report(app, pal, ui, idx),
        "datagen" => governance::datagen(app, pal, ui, idx),
        "dict" => governance::dict(app, pal, ui, idx),
        "masking" => governance::masking(app, pal, ui, idx),
        "objects" => governance::objects(app, pal, ui, idx),
        "schema" => governance::schema(app, pal, ui, idx),
        "model" => governance::model(app, pal, ui, idx),
        "find" => governance::find(app, pal, ui, idx),
        "automation" => ops_ai::automation(app, pal, ui, idx),
        "users" => ops_ai::users(app, pal, ui, idx),
        "ai" => ops_ai::ai(app, pal, ui, idx),
        "snippet" => ops_ai::snippet(app, pal, ui, idx),
        "history" => ops_ai::history(app, pal, ui, idx),
        "outline" => ops_ai::outline(app, pal, ui, idx),
        "settings" => ops_ai::settings(app, pal, ui),
        _ => {
            ui.label("未知页面");
        }
    }
}

pub(crate) fn header(
    app: &UiDrawCtx<'_>,
    pal: &Palette,
    ui: &mut egui::Ui,
    conn_id: &str,
    title: &str,
) {
    tool_header(ui, app, pal, conn_id, title);
}

pub(crate) fn tables_of(app: &UiDrawCtx<'_>, conn_id: &str) -> Vec<String> {
    app.engines
        .get(conn_id)
        .map(|e| {
            e.objects()
                .into_iter()
                .filter(|o| o.kind == ObjKind::Table)
                .map(|o| o.name)
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
