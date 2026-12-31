//! navicat-rs 桌面程序入口。
//!
//! 职责：处理 `--selftest`、组装工作区状态与宿主服务、安装中文字体与主题，并启动 egui 桌面窗口。

#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod services;

use navicat_domain::{Connection, DbEngine, DbKind, TabKind, UiDrawCtx, WorkspaceState};
use navicat_infra_storage::Store;
use navicat_ui_kit::Palette;
use services::HostServices;
use std::collections::HashMap;

/// 薄协调器应用壳体：组合纯状态、引擎实例表、调色板与宿主服务。
struct NavicatApp {
    state: WorkspaceState,
    engines: HashMap<String, Box<dyn DbEngine>>,
    pal: Palette,
    services: HostServices,
}

impl NavicatApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let store = Store::load();
        navicat_ui_kit::install_fonts(&cc.egui_ctx);

        let theme_key = if let Ok(t) = std::env::var("NAVICAT_RS_THEME") {
            let t = t.trim().to_string();
            if t.is_empty() {
                String::new()
            } else {
                t
            }
        } else if store.settings.theme.trim().is_empty() {
            if store.dark_mode {
                "dark".to_string()
            } else {
                "light".to_string()
            }
        } else {
            store.settings.theme.trim().to_string()
        };
        let theme_key = if theme_key.is_empty() {
            if store.dark_mode {
                "dark".to_string()
            } else {
                "light".to_string()
            }
        } else {
            theme_key
        };
        let dark = navicat_ui_kit::is_dark(&theme_key);
        let pal = navicat_ui_kit::apply_theme(&cc.egui_ctx, &theme_key);

        let mut app = NavicatApp {
            state: WorkspaceState::new(store, theme_key, dark),
            engines: HashMap::new(),
            pal,
            services: HostServices,
        };
        app.state.push_tab(TabKind::Welcome);
        if app.state.store.connections.is_empty() {
            let mut c = Connection::new(DbKind::Sqlite);
            c.name = "示例数据库 (SQLite)".into();
            c.sqlite_path.clear();
            app.state.store.connections.push(c);
            Store::save_ignore_error(&app.state.store);
        }

        // Optional demo autoload for screenshots / acceptance (NAVICAT_RS_DEMO=1|all)
        let demo = std::env::var("NAVICAT_RS_DEMO").ok();
        if let Some((id, table)) = app
            .state
            .store
            .connections
            .first()
            .map(|c| (c.id.clone(), "customers".to_string()))
        {
            let mut draw_ctx = UiDrawCtx::new(&mut app.state, &mut app.engines, &app.services);
            match demo.as_deref() {
                Some("1") => {
                    draw_ctx.open_connection(id.clone());
                    draw_ctx.new_query(id.clone());
                    draw_ctx.open_table(id, table);
                }
                Some("all") => {
                    draw_ctx.open_connection(id.clone());
                    draw_ctx.open_table(id.clone(), table.clone());
                    draw_ctx.new_query(id.clone());
                    draw_ctx.open_designer(id.clone(), Some(table.clone()));
                    draw_ctx.open_er(id.clone());
                    draw_ctx.open_query_builder(id.clone());
                    draw_ctx.open_transfer(id.clone());
                    draw_ctx.open_export(id.clone(), table.clone());
                    draw_ctx.open_import(id.clone(), table.clone());
                    draw_ctx.open_backup(id.clone());
                    draw_ctx.open_monitor(id.clone());
                    draw_ctx.open_profiling(id.clone(), table.clone());
                    draw_ctx.open_datagen(id.clone(), table.clone());
                    draw_ctx.open_chart(id.clone());
                    draw_ctx.open_ai(id.clone());
                    draw_ctx.open_dict(id.clone(), table.clone());
                    draw_ctx.open_snippets();
                    draw_ctx.open_report(id.clone());
                    draw_ctx.open_automation(id.clone());
                    draw_ctx.open_users(id.clone());
                    draw_ctx.open_masking(id.clone(), table.clone());
                    draw_ctx.open_sync(id.clone());
                    draw_ctx.open_history();
                    draw_ctx.open_objects(id.clone(), table.clone());
                    draw_ctx.open_pump(id.clone());
                    draw_ctx.open_schema(id.clone());
                    draw_ctx.open_outline(id.clone());
                    draw_ctx.open_model(id.clone());
                    draw_ctx.open_find(id);
                    draw_ctx.open_settings();
                }
                _ => {}
            }
            if let Ok(needle) = std::env::var("NAVICAT_RS_TAB") {
                let n = needle.to_lowercase();
                if let Some(idx) = app
                    .state
                    .tabs
                    .iter()
                    .position(|t| t.title().to_lowercase().contains(&n))
                {
                    app.state.active = idx;
                }
            }
        }
        app
    }
}

impl eframe::App for NavicatApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut draw_ctx = UiDrawCtx::new(&mut self.state, &mut self.engines, &self.services);
        navicat_ui_workspace::draw(&mut draw_ctx, &mut self.pal, ctx, navicat_ui_tools::draw);
    }
}

fn main() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--selftest") {
        std::process::exit(navicat_infra_db::run_selftest());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 540.0])
            .with_min_inner_size([760.0, 440.0])
            .with_title("navicat-rs"),
        ..Default::default()
    };
    eframe::run_native(
        "navicat-rs",
        options,
        Box::new(|cc| Ok(Box::new(NavicatApp::new(cc)))),
    )
}
