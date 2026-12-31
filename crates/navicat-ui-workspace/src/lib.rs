//! 工作区核心视图层：对象树、表数据网格、SQL 查询编辑器、表设计器、ER 图与查询构建器。
//! 仅依赖 `navicat-domain` 与 `navicat-ui-kit`，与 `navicat-ui-tools` 和存储/数据库驱动完全解耦。

pub mod designer; // 声明子模块 designer
pub mod er; // 声明子模块 er
pub mod qb; // 声明子模块 qb
pub mod query; // 声明子模块 query
pub mod table; // 声明子模块 table
pub mod tree; // 声明子模块 tree

use egui::{Color32, RichText, Stroke}; // 引入模块 egui::
use navicat_domain::{DbKind, Dialog, TabKind, UiDrawCtx}; // 引入模块 navicat_domain::
use navicat_ui_kit::{card, Palette}; // 引入模块 navicat_ui_kit::

/// 主界面绘制总入口；工具页签通过 `draw_tool` 回调注入，以保持与 `navicat-ui-tools` 的并行编译解耦。
pub fn draw( // 定义公开函数 draw
    app: &mut UiDrawCtx<'_>, // 字段/参数 app
    pal: &mut Palette, // 字段/参数 pal
    ctx: &egui::Context, // 字段/参数 ctx
    draw_tool: impl FnOnce(&mut UiDrawCtx<'_>, &mut Palette, &mut egui::Ui, usize), // 字段/参数 draw_tool
) { // 执行语句
    top_menu(app, pal, ctx); // 调用 top_menu
    toolbar(app, pal, ctx); // 调用 toolbar
    status_bar(app, pal, ctx); // 调用 status_bar
    if !app.state.focus_mode { // 条件判断
        tree::draw(app, pal, ctx); // 字段/参数 tree
    } // 结束代码块

    egui::CentralPanel::default() // 字段/参数 egui
        .frame(egui::Frame::none().fill(pal.bg)) // 调用方法 frame
        .show(ctx, |ui| { // 调用方法 show
            tab_bar(app, pal, ui); // 调用 tab_bar
            ui.add_space(2.0); // 执行语句
            let idx = app.state.active; // 绑定变量 idx
            if idx < app.state.tabs.len() { // 条件判断
                content(app, pal, ui, idx, draw_tool); // 调用 content
            } else { // 否则分支
                welcome(app, pal, ui); // 调用 welcome
            } // 结束代码块
        }); // 结束代码块

    dialogs(app, pal, ctx); // 调用 dialogs

    // 若菜单或设置页请求了主题切换，集中在此应用。
    if let Some(key) = app.pending_theme.take() { // 模式匹配条件分支
        app.state.theme = key.clone(); // 赋值 app.state.theme
        app.state.dark = navicat_ui_kit::is_dark(&key); // 赋值 app.state.dark
        app.state.store.settings.theme = key.clone(); // 赋值 app.state.store.setti...
        app.state.store.dark_mode = app.state.dark; // 赋值 app.state.store.dark_...
        *pal = navicat_ui_kit::apply_theme(ctx, &key); // 赋值 *pal
        app.save_store_ignore_error(); // 执行语句
    } // 结束代码块
} // 结束代码块

fn top_menu(app: &mut UiDrawCtx<'_>, pal: &Palette, ctx: &egui::Context) { // 定义函数 top_menu
    egui::TopBottomPanel::top("menubar") // 字段/参数 egui
        .frame( // 调用方法 frame
            egui::Frame::none() // 字段/参数 egui
                .fill(pal.toolbar) // 调用方法 fill
                .inner_margin(egui::Margin::symmetric(8.0, 3.0)), // 调用方法 inner_margin
        ) // 结束代码块
        .show(ctx, |ui| { // 调用方法 show
            egui::menu::bar(ui, |ui| { // 字段/参数 egui
                let sel_conn = app // 绑定变量 sel_conn
                    .state // 调用方法 state
                    .selected_conn // 调用方法 selected_conn
                    .clone() // 克隆数据
                    .or_else(|| app.state.store.connections.first().map(|c| c.id.clone())); // 调用方法 or_else
                ui.menu_button(RichText::new("文件").color(pal.text), |ui| { // 执行语句
                    if ui.button("新建连接…").clicked() { // 条件判断
                        app.new_connection(DbKind::MySql); // 执行语句
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("新建 SQLite 本地库(示例)").clicked() { // 条件判断
                        app.new_connection(DbKind::Sqlite); // 执行语句
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    ui.separator(); // 执行语句
                    if ui.button("新建查询").clicked() { // 条件判断
                        if let Some(id) = sel_conn.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.new_query(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("退出").clicked() { // 条件判断
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
                ui.menu_button(RichText::new("编辑").color(pal.text), |ui| { // 执行语句
                    ui.label(RichText::new("（数据网格内可直接编辑单元格）").weak()); // 执行语句
                }); // 结束代码块
                ui.menu_button(RichText::new("查看").color(pal.text), |ui| { // 执行语句
                    ui.menu_button("主题", |ui| { // 执行语句
                        for t in navicat_ui_kit::THEMES { // 遍历循环
                            let selected = app.state.theme == t.key; // 绑定变量 selected
                            if ui.selectable_label(selected, t.label).clicked() { // 条件判断
                                app.request_theme(t.key); // 执行语句
                                ui.close_menu(); // 执行语句
                            } // 结束代码块
                        } // 结束代码块
                    }); // 结束代码块
                    if ui // 条件判断
                        .button(if app.state.focus_mode { // 调用方法 button
                            "退出焦点模式（显示侧栏）" // 执行语句
                        } else { // 否则分支
                            "焦点模式（隐藏侧栏）" // 执行语句
                        }) // 结束代码块
                        .clicked() // 调用方法 clicked
                    { // 开始代码块
                        app.state.focus_mode = !app.state.focus_mode; // 赋值 app.state.focus_mode
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("消息日志").clicked() { // 条件判断
                        app.state.show_log = !app.state.show_log; // 赋值 app.state.show_log
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("设置").clicked() { // 条件判断
                        app.open_settings(); // 执行语句
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
                ui.menu_button(RichText::new("工具").color(pal.text), |ui| { // 执行语句
                    let sc = sel_conn.clone(); // 绑定变量 sc
                    if ui.button("SQL 查询编辑器").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.new_query(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("查询构建器").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_query_builder(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("ER 图 / 模型").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_er(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    ui.separator(); // 执行语句
                    if ui.button("数据传输").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_transfer(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("导入向导").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_import(id, String::new()); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("导出向导").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_export(id, String::new()); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("备份 / 还原").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_backup(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    ui.separator(); // 执行语句
                    if ui.button("服务器监控").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_monitor(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("数据剖析").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_profiling(id, String::new()); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("数据生成").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_datagen(id, String::new()); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("数据脱敏").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_masking(id, String::new()); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("数据同步 / 结构同步").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_sync(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("对象管理（索引/触发器/视图）").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_objects(id, String::new()); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("数据泵（SQL 导出/执行）").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_pump(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("模式分析").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_schema(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("SQL 大纲 / 重构").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_outline(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("模型设计器").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_model(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("查找于数据库").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_find(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("图表 / 仪表盘").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_chart(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("报表").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_report(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("自动化").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_automation(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    ui.separator(); // 执行语句
                    if ui.button("AI 助手").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_ai(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("数据字典").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_dict(id, String::new()); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("用户与权限").clicked() { // 条件判断
                        if let Some(id) = sc.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_users(id); // 执行语句
                        } // 结束代码块
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("代码片段").clicked() { // 条件判断
                        app.open_snippets(); // 执行语句
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                    if ui.button("查询历史").clicked() { // 条件判断
                        app.open_history(); // 执行语句
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
                ui.menu_button(RichText::new("帮助").color(pal.text), |ui| { // 执行语句
                    if ui.button("关于 Navicat-RS").clicked() { // 条件判断
                        app.state.dialog = Some(Dialog::About); // 赋值 app.state.dialog
                        ui.close_menu(); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
} // 结束代码块

fn toolbar(app: &mut UiDrawCtx<'_>, pal: &Palette, ctx: &egui::Context) { // 定义函数 toolbar
    egui::TopBottomPanel::top("toolbar") // 字段/参数 egui
        .frame( // 调用方法 frame
            egui::Frame::none() // 字段/参数 egui
                .fill(pal.toolbar) // 调用方法 fill
                .stroke(Stroke::new(1.0_f32, pal.border)) // 调用方法 stroke
                .inner_margin(egui::Margin::symmetric(8.0, 5.0)), // 调用方法 inner_margin
        ) // 结束代码块
        .show(ctx, |ui| { // 调用方法 show
            let sel = app // 绑定变量 sel
                .state // 调用方法 state
                .selected_conn // 调用方法 selected_conn
                .clone() // 克隆数据
                .or_else(|| app.state.store.connections.first().map(|c| c.id.clone())); // 调用方法 or_else
            ui.horizontal_wrapped(|ui| { // 执行语句
                if tb(ui, pal.text, "\u{2795}", "新建连接").clicked() { // 条件判断
                    app.new_connection(DbKind::MySql); // 执行语句
                } // 结束代码块
                ui.separator(); // 执行语句
                if tb(ui, pal.text, "\u{1F4C4}", "查询").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.new_query(id); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if tb(ui, pal.text, "\u{1F5C2}", "表").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_designer(id, None); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if tb(ui, pal.text, "\u{1F527}", "设计表").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_designer(id, None); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if tb(ui, pal.text, "\u{1F5FA}", "ER 图").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_er(id); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if tb(ui, pal.text, "\u{1F9F1}", "查询构建").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_query_builder(id); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                ui.separator(); // 执行语句
                if tb(ui, pal.text, "\u{21C4}", "传输").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_transfer(id); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if tb(ui, pal.text, "\u{2B07}", "导入").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_import(id, String::new()); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if tb(ui, pal.text, "\u{2B06}", "导出").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_export(id, String::new()); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if tb(ui, pal.text, "\u{1F4BE}", "备份").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_backup(id); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                ui.separator(); // 执行语句
                if tb(ui, pal.text, "\u{1F4C8}", "监控").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_monitor(id); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if tb(ui, pal.text, "\u{1F4CA}", "图表").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_chart(id); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if tb(ui, pal.text, "\u{1F50E}", "剖析").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_profiling(id, String::new()); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if tb(ui, pal.text, "\u{25D0}", "脱敏").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_masking(id, String::new()); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if tb(ui, pal.text, "\u{21CB}", "同步").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_sync(id); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if tb(ui, pal.text, "\u{2728}", "AI").clicked() { // 条件判断
                    if let Some(id) = sel.clone() { // 模式匹配条件分支
                        app.open_connection(id.clone()); // 执行语句
                        app.open_ai(id); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
} // 结束代码块

fn tb(ui: &mut egui::Ui, color: Color32, icon: &str, label: &str) -> egui::Response { // 定义函数 tb
    let text = format!("{} {}", icon, label); // 绑定变量 text
    ui.add(egui::Button::new(RichText::new(text).size(13.0).color(color)).frame(false)) // 执行语句
        .on_hover_text(label) // 调用方法 on_hover_text
} // 结束代码块

fn status_bar(app: &mut UiDrawCtx<'_>, pal: &Palette, ctx: &egui::Context) { // 定义函数 status_bar
    egui::TopBottomPanel::bottom("statusbar") // 字段/参数 egui
        .frame( // 调用方法 frame
            egui::Frame::none() // 字段/参数 egui
                .fill(pal.toolbar) // 调用方法 fill
                .stroke(Stroke::new(1.0_f32, pal.border)) // 调用方法 stroke
                .inner_margin(egui::Margin::symmetric(10.0, 3.0)), // 调用方法 inner_margin
        ) // 结束代码块
        .show(ctx, |ui| { // 调用方法 show
            ui.horizontal(|ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new("\u{2714} 全部功能已解锁 · 免费开放 · 无任何权限限制") // 执行语句
                        .color(pal.success) // 调用方法 color
                        .size(12.0), // 调用方法 size
                ); // 执行语句
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                    ui.label(RichText::new(&app.state.status).size(12.0).color(pal.text_dim)); // 执行语句
                    let open = app.engines.len(); // 绑定变量 open
                    ui.label( // 执行语句
                        RichText::new(format!( // 执行语句
                            "连接: {} 活动 | 标签: {}", // 执行语句
                            open, // 传入或列举 open
                            app.state.tabs.len() // 执行语句
                        )) // 执行语句
                        .size(12.0) // 调用方法 size
                        .color(pal.text_dim), // 调用方法 color
                    ); // 执行语句
                }); // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
} // 结束代码块

fn tab_bar(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui) { // 定义函数 tab_bar
    let mut close_idx: Option<usize> = None; // 声明可变变量 close_idx
    egui::ScrollArea::horizontal() // 字段/参数 egui
        .id_source("tabscroll") // 调用方法 id_source
        .max_height(34.0) // 调用方法 max_height
        .show(ui, |ui| { // 调用方法 show
            ui.horizontal(|ui| { // 执行语句
                for i in 0..app.state.tabs.len() { // 遍历循环
                    let active = i == app.state.active; // 绑定变量 active
                    let title = app.state.tabs[i].title(); // 绑定变量 title
                    let icon = app.state.tabs[i].icon(); // 绑定变量 icon
                    let bg = if active { // 绑定变量 bg
                        pal.tab_active // 执行语句
                    } else { // 否则分支
                        pal.tab_inactive // 执行语句
                    }; // 结束代码块
                    let fg = if active { pal.accent } else { pal.text_dim }; // 绑定变量 fg
                    egui::Frame::none() // 字段/参数 egui
                        .fill(bg) // 调用方法 fill
                        .stroke(Stroke::new(1.0_f32, pal.border)) // 调用方法 stroke
                        .inner_margin(egui::Margin::symmetric(9.0, 5.0)) // 调用方法 inner_margin
                        .show(ui, |ui| { // 调用方法 show
                            ui.horizontal(|ui| { // 执行语句
                                let resp = ui.add( // 绑定变量 resp
                                    egui::Label::new( // 字段/参数 egui
                                        RichText::new(format!("{} {}", icon, title)) // 执行语句
                                            .size(12.5) // 调用方法 size
                                            .color(fg), // 调用方法 color
                                    ) // 结束代码块
                                    .sense(egui::Sense::click()), // 调用方法 sense
                                ); // 执行语句
                                if resp.clicked() { // 条件判断
                                    app.state.active = i; // 赋值 app.state.active
                                } // 结束代码块
                                if app.state.tabs.len() > 1 && ui.small_button("\u{00D7}").clicked() // 条件判断
                                { // 开始代码块
                                    close_idx = Some(i); // 赋值 close_idx
                                } // 结束代码块
                            }); // 结束代码块
                        }); // 结束代码块
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
    if let Some(i) = close_idx { // 模式匹配条件分支
        app.state.tabs.remove(i); // 执行语句
        if app.state.active >= app.state.tabs.len() && !app.state.tabs.is_empty() { // 条件判断
            app.state.active = app.state.tabs.len() - 1; // 赋值 app.state.active
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn content( // 定义函数 content
    app: &mut UiDrawCtx<'_>, // 字段/参数 app
    pal: &mut Palette, // 字段/参数 pal
    ui: &mut egui::Ui, // 字段/参数 ui
    idx: usize, // 字段/参数 idx
    draw_tool: impl FnOnce(&mut UiDrawCtx<'_>, &mut Palette, &mut egui::Ui, usize), // 字段/参数 draw_tool
) { // 执行语句
    let is = match &app.state.tabs[idx].kind { // 绑定变量 is
        TabKind::Welcome => 0, // 匹配分支处理
        TabKind::Table(_) => 1, // 匹配分支处理
        TabKind::Query(_) => 2, // 匹配分支处理
        TabKind::Designer(_) => 3, // 匹配分支处理
        TabKind::Er(_) => 4, // 匹配分支处理
        TabKind::QueryBuilder(_) => 5, // 匹配分支处理
        _ => 6, // 匹配分支处理
    }; // 结束代码块
    match is { // 模式匹配分支
        0 => welcome(app, pal, ui), // 匹配分支处理
        1 => table::draw(app, pal, ui, idx), // 匹配分支处理
        2 => query::draw(app, pal, ui, idx), // 匹配分支处理
        3 => designer::draw(app, pal, ui, idx), // 匹配分支处理
        4 => er::draw(app, pal, ui, idx), // 匹配分支处理
        5 => qb::draw(app, pal, ui, idx), // 匹配分支处理
        _ => draw_tool(app, pal, ui, idx), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn welcome(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui) { // 定义函数 welcome
    egui::ScrollArea::vertical().show(ui, |ui| { // 字段/参数 egui
        ui.add_space(12.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.add_space(12.0); // 执行语句
            ui.vertical(|ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new("navicat-rs") // 执行语句
                        .size(26.0) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(pal.accent), // 调用方法 color
                ); // 执行语句
                ui.label( // 执行语句
                    RichText::new( // 执行语句
                        "多引擎数据库管理 IDE · 全部付费功能免费开放 · 无登录 · 无试用 · 无权限限制", // 执行语句
                    ) // 结束代码块
                    .size(14.0) // 调用方法 size
                    .color(pal.text_dim), // 调用方法 color
                ); // 执行语句
                ui.add_space(10.0); // 执行语句
                card(pal).show(ui, |ui| { // 调用 card
                    ui.horizontal(|ui| { // 执行语句
                        ui.label( // 执行语句
                            RichText::new("\u{1F513} 已解锁") // 执行语句
                                .color(pal.success) // 调用方法 color
                                .strong(), // 调用方法 strong
                        ); // 执行语句
                        ui.label("数据剖析 · 数据生成 · 数据脱敏 · 查询构建器 · ER 模型 · 图表/仪表盘 · AI 助手 · 自动化 · 报表 · 服务器监控 · 备份/还原 · 数据传输 · 数据同步"); // 执行语句
                    }); // 结束代码块
                }); // 结束代码块
                ui.add_space(14.0); // 执行语句
                ui.label(RichText::new("快速开始").size(16.0).strong()); // 执行语句
                ui.add_space(6.0); // 执行语句
                let conn = app.state.store.connections.first().map(|c| c.id.clone()); // 绑定变量 conn
                ui.horizontal_wrapped(|ui| { // 执行语句
                    if big_btn(ui, "\u{2795}", "新建连接").clicked() { // 条件判断
                        app.new_connection(DbKind::MySql); // 执行语句
                    } // 结束代码块
                    if big_btn(ui, "\u{1F4C4}", "新建查询").clicked() { // 条件判断
                        if let Some(id) = conn.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.new_query(id); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    if big_btn(ui, "\u{1F5FA}", "ER 图").clicked() { // 条件判断
                        if let Some(id) = conn.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_er(id); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    if big_btn(ui, "\u{1F4CA}", "图表").clicked() { // 条件判断
                        if let Some(id) = conn.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_chart(id); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    if big_btn(ui, "\u{2728}", "AI 助手").clicked() { // 条件判断
                        if let Some(id) = conn.clone() { // 模式匹配条件分支
                            app.open_connection(id.clone()); // 执行语句
                            app.open_ai(id); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                }); // 结束代码块
                ui.add_space(14.0); // 执行语句
                ui.label(RichText::new("已保存的连接").size(16.0).strong()); // 执行语句
                ui.add_space(6.0); // 执行语句
                if app.state.store.connections.is_empty() { // 条件判断
                    ui.label( // 执行语句
                        RichText::new( // 执行语句
                            "暂无连接。点击“新建连接”添加，或选择 SQLite 使用内置示例库。", // 执行语句
                        ) // 结束代码块
                        .color(pal.text_dim), // 调用方法 color
                    ); // 执行语句
                } else { // 否则分支
                    let conns: Vec<(String, String, String)> = app // 绑定变量 conns
                        .state // 调用方法 state
                        .store // 调用方法 store
                        .connections // 调用方法 connections
                        .iter() // 调用方法 iter
                        .map(|c| { // 映射转换值
                            ( // 开始代码块
                                c.id.clone(), // 执行语句
                                c.name.clone(), // 执行语句
                                format!("{} · {}", c.kind.label(), c.target_desc()), // 格式化字符串
                            ) // 结束代码块
                        }) // 结束代码块
                        .collect(); // 收集为集合
                    for (id, name, desc) in conns { // 遍历循环
                        card(pal).show(ui, |ui| { // 调用 card
                            ui.horizontal(|ui| { // 执行语句
                                ui.label(RichText::new("\u{1F5C4}").size(18.0)); // 执行语句
                                ui.vertical(|ui| { // 执行语句
                                    ui.label(RichText::new(name).strong()); // 执行语句
                                    ui.label(RichText::new(desc).size(12.0).color(pal.text_dim)); // 执行语句
                                }); // 结束代码块
                                ui.with_layout( // 执行语句
                                    egui::Layout::right_to_left(egui::Align::Center), // 字段/参数 egui
                                    |ui| { // 执行语句
                                        if ui.button("打开").clicked() { // 条件判断
                                            app.open_connection(id.clone()); // 执行语句
                                        } // 结束代码块
                                        if ui.button("编辑").clicked() { // 条件判断
                                            app.edit_connection(id.clone()); // 执行语句
                                        } // 结束代码块
                                    }, // 结束代码块
                                ); // 执行语句
                            }); // 结束代码块
                        }); // 结束代码块
                        ui.add_space(6.0); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn big_btn(ui: &mut egui::Ui, icon: &str, label: &str) -> egui::Response { // 定义函数 big_btn
    ui.add_sized( // 执行语句
        [150.0, 64.0], // 执行语句
        egui::Button::new(RichText::new(format!("{}\n{}", icon, label)).size(14.0)), // 字段/参数 egui
    ) // 结束代码块
} // 结束代码块

fn dialogs(app: &mut UiDrawCtx<'_>, pal: &Palette, ctx: &egui::Context) { // 定义函数 dialogs
    let dlg = match app.state.dialog.take() { // 绑定变量 dlg
        Some(d) => d, // 构造有值选项
        None => return, // 匹配分支处理
    }; // 结束代码块
    match dlg { // 模式匹配分支
        Dialog::Conn(mut form) => { // 匹配分支处理
            let mut open = true; // 声明可变变量 open
            let mut act = FormAction::None; // 声明可变变量 act
            egui::Window::new(if form.is_new { // 字段/参数 egui
                "新建连接" // 执行语句
            } else { // 否则分支
                "编辑连接" // 执行语句
            }) // 结束代码块
            .collapsible(false) // 调用方法 collapsible
            .resizable(false) // 调用方法 resizable
            .open(&mut open) // 调用方法 open
            .show(ctx, |ui| { // 调用方法 show
                act = connection_form_ui(app, pal, &mut form, ui); // 赋值 act
            }); // 结束代码块
            match act { // 模式匹配分支
                FormAction::Save => { // 匹配分支处理
                    if form.conn.name.trim().is_empty() { // 条件判断
                        form.error = "连接名不能为空".into(); // 赋值 form.error
                        app.state.dialog = Some(Dialog::Conn(form)); // 赋值 app.state.dialog
                    } else { // 否则分支
                        app.commit_connection(form.conn, form.is_new); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                FormAction::Cancel => {} // 匹配分支处理
                FormAction::None => { // 匹配分支处理
                    if open { // 条件判断
                        app.state.dialog = Some(Dialog::Conn(form)); // 赋值 app.state.dialog
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        Dialog::Confirm(data) => { // 匹配分支处理
            let mut open = true; // 声明可变变量 open
            let mut do_it = false; // 声明可变变量 do_it
            let mut cancel = false; // 声明可变变量 cancel
            egui::Window::new(data.title.clone()) // 字段/参数 egui
                .collapsible(false) // 调用方法 collapsible
                .resizable(false) // 调用方法 resizable
                .open(&mut open) // 调用方法 open
                .show(ctx, |ui| { // 调用方法 show
                    ui.label(&data.msg); // 执行语句
                    ui.add_space(10.0); // 执行语句
                    ui.horizontal(|ui| { // 执行语句
                        if ui.button(RichText::new("确定").color(pal.danger)).clicked() { // 条件判断
                            do_it = true; // 赋值 do_it
                        } // 结束代码块
                        if ui.button("取消").clicked() { // 条件判断
                            cancel = true; // 赋值 cancel
                        } // 结束代码块
                    }); // 结束代码块
                }); // 结束代码块
            if do_it { // 条件判断
                app.process_act(data.action.clone()); // 执行语句
            } else if open && !cancel { // 否则若满足条件
                app.state.dialog = Some(Dialog::Confirm(data)); // 赋值 app.state.dialog
            } // 结束代码块
        } // 结束代码块
        Dialog::Input(mut data) => { // 匹配分支处理
            let mut open = true; // 声明可变变量 open
            let mut ok = false; // 声明可变变量 ok
            let mut cancel = false; // 声明可变变量 cancel
            egui::Window::new(data.title.clone()) // 字段/参数 egui
                .collapsible(false) // 调用方法 collapsible
                .resizable(false) // 调用方法 resizable
                .open(&mut open) // 调用方法 open
                .show(ctx, |ui| { // 调用方法 show
                    ui.label(&data.label); // 执行语句
                    ui.add(egui::TextEdit::singleline(&mut data.value).desired_width(380.0)); // 执行语句
                    ui.add_space(8.0); // 执行语句
                    ui.horizontal(|ui| { // 执行语句
                        if ui.button("确定").clicked() { // 条件判断
                            ok = true; // 赋值 ok
                        } // 结束代码块
                        if ui.button("取消").clicked() { // 条件判断
                            cancel = true; // 赋值 cancel
                        } // 结束代码块
                    }); // 结束代码块
                }); // 结束代码块
            if ok { // 条件判断
                app.process_act(data.action.clone()); // 执行语句
            } else if open && !cancel { // 否则若满足条件
                app.state.dialog = Some(Dialog::Input(data)); // 赋值 app.state.dialog
            } // 结束代码块
        } // 结束代码块
        Dialog::About => { // 匹配分支处理
            let mut open = true; // 声明可变变量 open
            egui::Window::new("关于 Navicat-RS") // 字段/参数 egui
                .collapsible(false) // 调用方法 collapsible
                .resizable(false) // 调用方法 resizable
                .open(&mut open) // 调用方法 open
                .show(ctx, |ui| { // 调用方法 show
                    ui.label( // 执行语句
                        RichText::new("navicat-rs") // 执行语句
                            .size(18.0) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(pal.accent), // 调用方法 color
                    ); // 执行语句
                    ui.label("基于 eframe/egui 与 rusqlite 构建的本地数据库管理 IDE。"); // 执行语句
                    ui.label("技术栈: Rust · eframe/egui · rusqlite · 纯 Rust PostgreSQL 驱动。"); // 执行语句
                    ui.separator(); // 执行语句
                    ui.label("所有付费/订阅功能均已免费开放，无登录、无试用期、无功能限制。"); // 执行语句
                }); // 结束代码块
            if open { // 条件判断
                app.state.dialog = Some(Dialog::About); // 赋值 app.state.dialog
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

enum FormAction { // 定义枚举 FormAction
    None, // 空选项值
    Save, // 构造或分支 Save
    Cancel, // 构造或分支 Cancel
} // 结束代码块

fn connection_form_ui( // 定义函数 connection_form_ui
    app: &mut UiDrawCtx<'_>, // 字段/参数 app
    pal: &Palette, // 字段/参数 pal
    form: &mut navicat_domain::state::ConnectionForm, // 字段/参数 form
    ui: &mut egui::Ui, // 字段/参数 ui
) -> FormAction { // 执行语句
    ui.set_min_width(430.0); // 执行语句
    egui::Grid::new("connform") // 字段/参数 egui
        .num_columns(2) // 调用方法 num_columns
        .spacing([10.0, 8.0]) // 调用方法 spacing
        .show(ui, |ui| { // 调用方法 show
            ui.label("连接名"); // 执行语句
            ui.add(egui::TextEdit::singleline(&mut form.conn.name).desired_width(300.0)); // 执行语句
            ui.end_row(); // 执行语句
            ui.label("类型"); // 执行语句
            egui::ComboBox::from_id_source("kindsel") // 字段/参数 egui
                .selected_text(form.conn.kind.label()) // 调用方法 selected_text
                .show_ui(ui, |ui| { // 调用方法 show_ui
                    let cur = form.conn.kind; // 绑定变量 cur
                    for k in DbKind::all() { // 遍历循环
                        if ui.selectable_label(cur == k, k.label()).clicked() { // 条件判断
                            let was_sqlite = form.conn.kind.is_sqlite(); // 绑定变量 was_sqlite
                            form.conn.kind = k; // 赋值 form.conn.kind
                            if k.default_port() != 0 { // 条件判断
                                form.conn.port = k.default_port(); // 赋值 form.conn.port
                            } // 结束代码块
                            if (k.is_sqlite() && form.conn.sqlite_path.is_empty()) // 条件判断
                                || (!was_sqlite && k.is_sqlite()) // 执行语句
                            { // 开始代码块
                                form.conn.sqlite_path = app // 赋值 form.conn.sqlite_path
                                    .services // 调用方法 services
                                    .default_export_dir() // 调用方法 default_export_dir
                                    .join("sampledb.sqlite") // 调用方法 join
                                    .to_string_lossy() // 调用方法 to_string_lossy
                                    .to_string(); // 类型/字符串转换
                            } // 结束代码块
                        } // 结束代码块
                    } // 结束代码块
                }); // 结束代码块
            ui.end_row(); // 执行语句
            if form.conn.kind.is_sqlite() { // 条件判断
                ui.label("数据库文件"); // 执行语句
                ui.add( // 执行语句
                    egui::TextEdit::singleline(&mut form.conn.sqlite_path) // 字段/参数 egui
                        .desired_width(300.0) // 调用方法 desired_width
                        .hint_text("留空则使用内存示例库"), // 调用方法 hint_text
                ); // 执行语句
                ui.end_row(); // 执行语句
                ui.label(""); // 执行语句
                if ui.button("使用内置示例库 (内存)").clicked() { // 条件判断
                    form.conn.sqlite_path.clear(); // 执行语句
                } // 结束代码块
                ui.end_row(); // 执行语句
            } else { // 否则分支
                ui.label("主机"); // 执行语句
                ui.add(egui::TextEdit::singleline(&mut form.conn.host).desired_width(300.0)); // 执行语句
                ui.end_row(); // 执行语句
                ui.label("端口"); // 执行语句
                let mut port = form.conn.port as i64; // 声明可变变量 port
                if ui // 条件判断
                    .add(egui::DragValue::new(&mut port).range(0..=65535)) // 调用方法 add
                    .changed() // 调用方法 changed
                { // 开始代码块
                    form.conn.port = port as u16; // 赋值 form.conn.port
                } // 结束代码块
                ui.end_row(); // 执行语句
                ui.label("用户名"); // 执行语句
                ui.add(egui::TextEdit::singleline(&mut form.conn.username).desired_width(300.0)); // 执行语句
                ui.end_row(); // 执行语句
                ui.label("密码"); // 执行语句
                ui.add( // 执行语句
                    egui::TextEdit::singleline(&mut form.conn.password) // 字段/参数 egui
                        .password(true) // 调用方法 password
                        .desired_width(300.0), // 调用方法 desired_width
                ); // 执行语句
                ui.end_row(); // 执行语句
                ui.label("数据库"); // 执行语句
                ui.add(egui::TextEdit::singleline(&mut form.conn.database).desired_width(300.0)); // 执行语句
                ui.end_row(); // 执行语句
                ui.label("选项"); // 执行语句
                ui.horizontal(|ui| { // 执行语句
                    ui.checkbox(&mut form.conn.ssl, "SSL/TLS"); // 执行语句
                    ui.checkbox(&mut form.conn.ssh_tunnel, "SSH 隧道"); // 执行语句
                    ui.checkbox( // 执行语句
                        &mut form.conn.save_password, // 执行语句
                        if cfg!(windows) { // 条件判断
                            "保存密码（DPAPI）" // 执行语句
                        } else { // 否则分支
                            "保存密码（仅本用户可读）" // 执行语句
                        }, // 结束代码块
                    ); // 执行语句
                }); // 结束代码块
                ui.end_row(); // 执行语句
                if form.conn.kind == DbKind::PostgreSql && (form.conn.ssl || form.conn.ssh_tunnel) { // 条件判断
                    ui.label(""); // 执行语句
                    ui.label( // 执行语句
                        RichText::new("当前版本尚未实现 PostgreSQL TLS/SSH 隧道；启用后连接会被明确拒绝，不会伪装成加密连接。") // 执行语句
                            .size(11.0) // 调用方法 size
                            .color(pal.danger), // 调用方法 color
                    ); // 执行语句
                    ui.end_row(); // 执行语句
                } // 结束代码块
                if form.conn.ssh_tunnel { // 条件判断
                    ui.label("SSH 主机"); // 执行语句
                    ui.horizontal(|ui| { // 执行语句
                        ui.add( // 执行语句
                            egui::TextEdit::singleline(&mut form.conn.ssh_host) // 字段/参数 egui
                                .desired_width(180.0), // 调用方法 desired_width
                        ); // 执行语句
                        ui.label("端口"); // 执行语句
                        let mut p = form.conn.ssh_port as i64; // 声明可变变量 p
                        if ui // 条件判断
                            .add(egui::DragValue::new(&mut p).range(0..=65535)) // 调用方法 add
                            .changed() // 调用方法 changed
                        { // 开始代码块
                            form.conn.ssh_port = p as u16; // 赋值 form.conn.ssh_port
                        } // 结束代码块
                    }); // 结束代码块
                    ui.end_row(); // 执行语句
                    ui.label("SSH 用户"); // 执行语句
                    ui.add( // 执行语句
                        egui::TextEdit::singleline(&mut form.conn.ssh_user).desired_width(300.0), // 字段/参数 egui
                    ); // 执行语句
                    ui.end_row(); // 执行语句
                } // 结束代码块
                ui.label(""); // 执行语句
                ui.label( // 执行语句
                    RichText::new( // 执行语句
                        "提示: 非 SQLite 引擎以离线演示库呈现（界面/工作流完整，无需真实服务器）。", // 执行语句
                    ) // 结束代码块
                    .size(11.0) // 调用方法 size
                    .color(pal.text_dim), // 调用方法 color
                ); // 执行语句
                ui.end_row(); // 执行语句
            } // 结束代码块
        }); // 结束代码块
    ui.add_space(4.0); // 执行语句
    ui.horizontal(|ui| { // 执行语句
        if ui.button("测试连接").clicked() { // 条件判断
            form.error = match form.conn.kind { // 赋值 form.error
                DbKind::PostgreSql => match app.services.pg_test(&form.conn) { // 匹配分支处理
                    Ok(v) => format!("\u{2714} 连接成功: {}", v), // 返回成功结果
                    Err(e) => format!("\u{2716} 连接失败: {}", e), // 返回错误结果
                }, // 结束代码块
                DbKind::Sqlite => "\u{2714} SQLite 为嵌入式引擎，保存后直接可用。".to_string(), // 匹配分支处理
                _ => "该引擎以离线演示库运行（界面与工作流完整）；当前已内置真实驱动的引擎为 PostgreSQL。".to_string(), // 匹配分支处理
            }; // 结束代码块
        } // 结束代码块
    }); // 结束代码块
    if !form.error.is_empty() { // 条件判断
        ui.colored_label(pal.danger, &form.error); // 执行语句
    } // 结束代码块
    ui.add_space(8.0); // 执行语句
    let mut act = FormAction::None; // 声明可变变量 act
    ui.horizontal(|ui| { // 执行语句
        if ui // 条件判断
            .button( // 调用方法 button
                RichText::new("保存并连接") // 执行语句
                    .color(pal.contrast_text(pal.accent)) // 调用方法 color
                    .background_color(pal.accent), // 调用方法 background_color
            ) // 结束代码块
            .clicked() // 调用方法 clicked
        { // 开始代码块
            act = FormAction::Save; // 赋值 act
        } // 结束代码块
        if ui.button("取消").clicked() { // 条件判断
            act = FormAction::Cancel; // 赋值 act
        } // 结束代码块
    }); // 结束代码块
    act // 执行语句
} // 结束代码块
