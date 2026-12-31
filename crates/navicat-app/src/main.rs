//! navicat-rs 桌面程序入口。
//!
//! 职责：处理 `--selftest`、组装工作区状态与宿主服务、安装中文字体与主题，并启动 egui 桌面窗口。

#![cfg_attr( // 包级条件属性设置
    all(not(debug_assertions), target_os = "windows"), // 赋值 all(not(debug_asserti...
    windows_subsystem = "windows" // 赋值 windows_subsystem
)] // 执行语句

mod services; // 声明子模块 services

use navicat_domain::{Connection, DbEngine, DbKind, TabKind, UiDrawCtx, WorkspaceState}; // 引入模块 navicat_domain::
use navicat_infra_storage::Store; // 引入模块 navicat_infra_storage::Store
use navicat_ui_kit::Palette; // 引入模块 navicat_ui_kit::Palette
use services::HostServices; // 引入模块 services::HostServices
use std::collections::HashMap; // 引入模块 std::collections::HashMap

/// 薄协调器应用壳体：组合纯状态、引擎实例表、调色板与宿主服务。
struct NavicatApp { // 定义结构体 NavicatApp
    state: WorkspaceState, // 字段/参数 state
    engines: HashMap<String, Box<dyn DbEngine>>, // 字段/参数 engines
    pal: Palette, // 字段/参数 pal
    services: HostServices, // 字段/参数 services
} // 结束代码块

impl NavicatApp { // 实现方法或特征
    fn new(cc: &eframe::CreationContext<'_>) -> Self { // 定义函数 new
        let store = Store::load(); // 绑定变量 store
        navicat_ui_kit::install_fonts(&cc.egui_ctx); // 字段/参数 navicat_ui_kit

        let theme_key = if let Ok(t) = std::env::var("NAVICAT_RS_THEME") { // 绑定变量 theme_key
            let t = t.trim().to_string(); // 绑定变量 t
            if t.is_empty() { // 条件判断
                String::new() // 执行语句
            } else { // 否则分支
                t // 执行语句
            } // 结束代码块
        } else if store.settings.theme.trim().is_empty() { // 否则若满足条件
            if store.dark_mode { // 条件判断
                "dark".to_string() // 执行语句
            } else { // 否则分支
                "light".to_string() // 执行语句
            } // 结束代码块
        } else { // 否则分支
            store.settings.theme.trim().to_string() // 执行语句
        }; // 结束代码块
        let theme_key = if theme_key.is_empty() { // 绑定变量 theme_key
            if store.dark_mode { // 条件判断
                "dark".to_string() // 执行语句
            } else { // 否则分支
                "light".to_string() // 执行语句
            } // 结束代码块
        } else { // 否则分支
            theme_key // 执行语句
        }; // 结束代码块
        let dark = navicat_ui_kit::is_dark(&theme_key); // 绑定变量 dark
        let pal = navicat_ui_kit::apply_theme(&cc.egui_ctx, &theme_key); // 绑定变量 pal

        let mut app = NavicatApp { // 声明可变变量 app
            state: WorkspaceState::new(store, theme_key, dark), // 字段/参数 state
            engines: HashMap::new(), // 字段/参数 engines
            pal, // 传入或列举 pal
            services: HostServices, // 字段/参数 services
        }; // 结束代码块
        app.state.push_tab(TabKind::Welcome); // 执行语句
        if app.state.store.connections.is_empty() { // 条件判断
            let mut c = Connection::new(DbKind::Sqlite); // 声明可变变量 c
            c.name = "示例数据库 (SQLite)".into(); // 赋值 c.name
            c.sqlite_path.clear(); // 执行语句
            app.state.store.connections.push(c); // 执行语句
            Store::save_ignore_error(&app.state.store); // 执行语句
        } // 结束代码块

        // Optional demo autoload for screenshots / acceptance (NAVICAT_RS_DEMO=1|all)（中文说明：加载、可选）
        let demo = std::env::var("NAVICAT_RS_DEMO").ok(); // 绑定变量 demo
        if let Some((id, table)) = app // 模式匹配条件分支
            .state // 调用方法 state
            .store // 调用方法 store
            .connections // 调用方法 connections
            .first() // 调用方法 first
            .map(|c| (c.id.clone(), "customers".to_string())) // 映射转换值
        { // 开始代码块
            let mut draw_ctx = UiDrawCtx::new(&mut app.state, &mut app.engines, &app.services); // 声明可变变量 draw_ctx
            match demo.as_deref() { // 模式匹配分支
                Some("1") => { // 构造有值选项
                    draw_ctx.open_connection(id.clone()); // 执行语句
                    draw_ctx.new_query(id.clone()); // 执行语句
                    draw_ctx.open_table(id, table); // 执行语句
                } // 结束代码块
                Some("all") => { // 构造有值选项
                    draw_ctx.open_connection(id.clone()); // 执行语句
                    draw_ctx.open_table(id.clone(), table.clone()); // 执行语句
                    draw_ctx.new_query(id.clone()); // 执行语句
                    draw_ctx.open_designer(id.clone(), Some(table.clone())); // 执行语句
                    draw_ctx.open_er(id.clone()); // 执行语句
                    draw_ctx.open_query_builder(id.clone()); // 执行语句
                    draw_ctx.open_transfer(id.clone()); // 执行语句
                    draw_ctx.open_export(id.clone(), table.clone()); // 执行语句
                    draw_ctx.open_import(id.clone(), table.clone()); // 执行语句
                    draw_ctx.open_backup(id.clone()); // 执行语句
                    draw_ctx.open_monitor(id.clone()); // 执行语句
                    draw_ctx.open_profiling(id.clone(), table.clone()); // 执行语句
                    draw_ctx.open_datagen(id.clone(), table.clone()); // 执行语句
                    draw_ctx.open_chart(id.clone()); // 执行语句
                    draw_ctx.open_ai(id.clone()); // 执行语句
                    draw_ctx.open_dict(id.clone(), table.clone()); // 执行语句
                    draw_ctx.open_snippets(); // 执行语句
                    draw_ctx.open_report(id.clone()); // 执行语句
                    draw_ctx.open_automation(id.clone()); // 执行语句
                    draw_ctx.open_users(id.clone()); // 执行语句
                    draw_ctx.open_masking(id.clone(), table.clone()); // 执行语句
                    draw_ctx.open_sync(id.clone()); // 执行语句
                    draw_ctx.open_history(); // 执行语句
                    draw_ctx.open_objects(id.clone(), table.clone()); // 执行语句
                    draw_ctx.open_pump(id.clone()); // 执行语句
                    draw_ctx.open_schema(id.clone()); // 执行语句
                    draw_ctx.open_outline(id.clone()); // 执行语句
                    draw_ctx.open_model(id.clone()); // 执行语句
                    draw_ctx.open_find(id); // 执行语句
                    draw_ctx.open_settings(); // 执行语句
                } // 结束代码块
                _ => {} // 匹配分支处理
            } // 结束代码块
            if let Ok(needle) = std::env::var("NAVICAT_RS_TAB") { // 模式匹配条件分支
                let n = needle.to_lowercase(); // 绑定变量 n
                if let Some(idx) = app // 模式匹配条件分支
                    .state // 调用方法 state
                    .tabs // 调用方法 tabs
                    .iter() // 调用方法 iter
                    .position(|t| t.title().to_lowercase().contains(&n)) // 调用方法 position
                { // 开始代码块
                    app.state.active = idx; // 赋值 app.state.active
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        app // 执行语句
    } // 结束代码块
} // 结束代码块

impl eframe::App for NavicatApp { // 实现方法或特征
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) { // 定义函数 update
        let mut draw_ctx = UiDrawCtx::new(&mut self.state, &mut self.engines, &self.services); // 声明可变变量 draw_ctx
        navicat_ui_workspace::draw(&mut draw_ctx, &mut self.pal, ctx, navicat_ui_tools::draw); // 字段/参数 navicat_ui_workspace
    } // 结束代码块
} // 结束代码块

fn main() -> eframe::Result<()> { // 定义函数 main
    if std::env::args().any(|a| a == "--selftest") { // 条件判断
        std::process::exit(navicat_infra_db::run_selftest()); // 字段/参数 std
    } // 结束代码块
    let options = eframe::NativeOptions { // 绑定变量 options
        viewport: egui::ViewportBuilder::default() // 字段/参数 viewport
            .with_inner_size([960.0, 540.0]) // 调用方法 with_inner_size
            .with_min_inner_size([760.0, 440.0]) // 调用方法 with_min_inner_size
            .with_title("navicat-rs"), // 调用方法 with_title
        ..Default::default() // 链式调用
    }; // 结束代码块
    eframe::run_native( // 字段/参数 eframe
        "navicat-rs", // 执行语句
        options, // 传入或列举 options
        Box::new(|cc| Ok(Box::new(NavicatApp::new(cc)))), // 执行语句
    ) // 结束代码块
} // 结束代码块
