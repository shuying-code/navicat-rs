//! 运维、权限、片段、历史、SQL 大纲、AI 助手与系统设置工具模块。

use crate::header; // 引入模块 crate::header
use egui::{RichText, Stroke}; // 引入模块 egui::
pub use navicat_domain::sql::analyze_sql; // 引入模块 navicat_domain::sql::analyze_sql
use navicat_domain::sql::{self, beautify_sql}; // 引入模块 navicat_domain::sql::
use navicat_domain::{ObjKind, Snippet, TabKind, UiDrawCtx}; // 引入模块 navicat_domain::
use navicat_ui_kit::{card, mini_badge, Palette}; // 引入模块 navicat_ui_kit::

// ---------------- Automation ----------------（中文说明）
pub(crate) fn automation(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 automation
    // 函数 automation
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Automation(a) => a.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2699} 自动化 / 计划任务"); // 调用 header
    let mut add = false; // 变量 add
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind { // 绑定变量 d
            TabKind::Automation(a) => a, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 d
        ui.label("计划任务（本地执行，无云端依赖）:"); // 语句
        ui.add_space(6.0); // 语句
        for t in &d.tasks { // 遍历循环
            ui.label(RichText::new(format!("\u{23F0} {}", t)).size(13.0)); // 执行语句
        } // 循环
        ui.add_space(8.0); // 语句
        if ui // 条件判断
            .button( // 调用方法 button
                RichText::new("+ 新建计划任务") // 执行语句
                    .color(pal.contrast_text(pal.accent)) // 调用方法 color
                    .background_color(pal.accent), // 调用方法 background_color
            ) // 结束代码块
            .clicked() // 调用方法 clicked
        { // 开始代码块
            add = true; // 赋值 add
        } // 条件分支
    }); // 语句
    if add { // 条件判断
        if let TabKind::Automation(a) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            a.tasks.push(format!("备份任务 {}", a.tasks.len() + 1)); // 执行语句
        } // 结束代码块
    } // 条件分支
} // 块结束


// ---------------- Users ----------------（中文说明）
pub(crate) fn users(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 users
    // 函数 users
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Users(u) => u.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F465} 用户与权限"); // 调用 header
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        ui.horizontal(|ui| { // 执行语句
            // 语句
            mini_badge(ui, "全部权限已开放", pal.success); // 调用 mini_badge
            ui.label( // 执行语句
                RichText::new("本应用不设任何用户、角色或权限限制。") // 执行语句
                    .color(pal.text_dim) // 调用方法 color
                    .size(12.0), // 调用方法 size
            ); // 语句
        }); // 语句
        ui.add_space(8.0); // 语句
        egui::Grid::new("usersgrid") // 字段/参数 egui
            .num_columns(4) // 调用方法 num_columns
            .striped(true) // 调用方法 striped
            .spacing([18.0, 5.0]) // 调用方法 spacing
            .show(ui, |ui| { // 调用方法 show
                // 调用 new
                for h in ["用户", "主机", "角色", "权限"] { // 遍历循环
                    ui.label(RichText::new(h).strong().size(12.0)); // 执行语句
                } // 循环
                ui.end_row(); // 语句
                for (u, hst, role) in [ // 遍历循环
                    ("root", "%", "DBA"), // 执行语句
                    ("app", "10.0.%", "读写"), // 执行语句
                    ("report", "%", "只读"), // 执行语句
                    ("guest", "localhost", "受限"), // 执行语句
                ] { // 执行语句
                    // 循环
                    ui.label(u); // 执行语句
                    ui.label(hst); // 执行语句
                    ui.label(role); // 执行语句
                    ui.label(RichText::new("全部").color(pal.success)); // 语句
                    ui.end_row(); // 语句
                } // 块结束
            }); // 语句
        ui.add_space(8.0); // 语句
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "提示: SQLite 无内置用户/权限系统，此处为界面展示；所有对象的增删改查均无限制。", // 执行语句
            ) // 结束代码块
            .size(11.0) // 调用方法 size
            .color(pal.text_dim), // 调用方法 color
        ); // 语句
    }); // 语句
} // 块结束


// ---------------- AI ----------------（中文说明）
pub(crate) fn ai(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 ai
    // 函数 ai
    let mut ask = false; // 变量 ask
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Ai(a) => a.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2728} AI 助手（本地离线）"); // 调用 header
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind { // 绑定变量 d
            TabKind::Ai(a) => a, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 d
        ui.horizontal(|ui| { // 执行语句
            // 语句
            if ui.button("解释 SQL").clicked() { // 条件判断
                d.prompt = format!("解释: {}", first_select(&d.prompt)); // 赋值 d.prompt
                ask = true; // 赋值 ask
            } // 条件分支
            if ui.button("生成查询").clicked() { // 条件判断
                d.prompt = "生成查询: 按国家统计客户数量".into(); // 赋值 d.prompt
                ask = true; // 赋值 ask
            } // 条件分支
            if ui.button("优化建议").clicked() { // 条件判断
                d.prompt = "优化: SELECT * FROM customers WHERE name LIKE '%a%'".into(); // 赋值 d.prompt
                ask = true; // 赋值 ask
            } // 条件分支
        }); // 语句
        ui.add_space(6.0); // 语句
        ui.add( // 执行语句
            egui::TextEdit::multiline(&mut d.prompt) // 字段/参数 egui
                .desired_rows(3) // 调用方法 desired_rows
                .desired_width(f32::INFINITY) // 调用方法 desired_width
                .hint_text("向 AI 提问，例如：生成查询，按国家统计客户数量"), // 调用方法 hint_text
        ); // 语句
        if ui // 条件判断
            .button( // 调用方法 button
                RichText::new("提问") // 执行语句
                    .color(pal.contrast_text(pal.accent)) // 调用方法 color
                    .background_color(pal.accent), // 调用方法 background_color
            ) // 结束代码块
            .clicked() // 调用方法 clicked
        { // 开始代码块
            ask = true; // 赋值 ask
        } // 条件分支
        if !d.answer.is_empty() { // 条件判断
            // 条件分支
            ui.add_space(8.0); // 语句
            egui::Frame::none() // 字段/参数 egui
                .fill(pal.bg) // 调用方法 fill
                .rounding(egui::Rounding::same(6.0)) // 调用方法 rounding
                .inner_margin(egui::Margin::same(10.0)) // 调用方法 inner_margin
                .show(ui, |ui| { // 调用方法 show
                    // 调用 none
                    ui.label(RichText::new(&d.answer).monospace().size(12.5)); // 语句
                }); // 语句
        } // 块结束
    }); // 语句
    if ask { // 条件判断
        // 条件分支
        let (prompt, schema) = match &app.state.tabs[idx].kind { // 解构绑定变量
            // 调用 let
            TabKind::Ai(a) => ( // 匹配分支处理
                a.prompt.clone(), // 执行语句
                app.engines // 执行语句
                    .get(&conn_id) // 调用方法 get
                    .map(|e| { // 映射转换值
                        // 匹配分支
                        e.objects() // 执行语句
                            .into_iter() // 调用方法 into_iter
                            .filter(|o| o.kind == ObjKind::Table) // 按条件过滤
                            .map(|o| { // 映射转换值
                                // 语句
                                format!( // 格式化字符串
                                    "{}({})", // 执行语句
                                    o.name, // 执行语句
                                    e.columns(&o.name) // 执行语句
                                        .iter() // 调用方法 iter
                                        .map(|c| c.name.clone()) // 映射转换值
                                        .collect::<Vec<_>>() // 收集为集合
                                        .join(", ") // 调用方法 join
                                ) // 语句
                            }) // 结束代码块
                            .collect::<Vec<_>>() // 收集为集合
                            .join("; ") // 语句
                    }) // 结束代码块
                    .unwrap_or_default(), // 调用方法 unwrap_or_default
            ), // 语句
            _ => (String::new(), String::new()), // 匹配分支
        }; // 块结束
        let ans = local_ai(&prompt, &schema); // 变量 ans
        if let TabKind::Ai(a) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            a.answer = ans; // 赋值 a.answer
        } // 条件分支
    } // 块结束
} // 块结束

fn first_select(s: &str) -> String { // 定义函数 first_select
    // 函数 first_select
    let idx = s // 绑定变量 idx
        .as_bytes() // 调用方法 as_bytes
        .windows(6) // 调用方法 windows
        .position(|w| w.eq_ignore_ascii_case(b"SELECT")) // 调用方法 position
        .unwrap_or(0); // 按字节查找 ASCII 关键字
    s.get(idx..).unwrap_or(s).to_string() // 保证索引落在 UTF-8 字符边界
} // 块结束

fn local_ai(prompt: &str, schema: &str) -> String { // 定义函数 local_ai
    // 函数 local_ai
    let p = prompt.to_lowercase(); // 变量 p
    let mut out = String::new(); // 变量 out
    if p.contains("生成") || p.contains("查询") && (p.contains("统计") || p.contains("count")) // 条件判断
    { // 开始代码块
        // 条件分支
        out.push_str("建议 SQL:\n"); // 语句
        if p.contains("国家") || p.contains("country") { // 条件判断
            // 条件分支
            out.push_str("SELECT country, COUNT(*) AS cnt\nFROM customers\nGROUP BY country\nORDER BY cnt DESC;\n"); // 执行语句
        // 语句
        } else if p.contains("销售") || p.contains("sales") { // 否则若满足条件
            // 条件分支
            out.push_str("SELECT strftime('%Y-%m', order_date) AS month, SUM(total) AS total\nFROM orders\nGROUP BY month\nORDER BY month;\n"); // 执行语句
        // 语句
        } else { // 否则分支
            // 语句
            out.push_str("SELECT * FROM customers LIMIT 100;\n"); // 语句
        } // 块结束
    } else if p.contains("解释") || p.contains("explain") { // 否则若满足条件
        // 条件分支
        out.push_str("该语句解析:\n• SELECT 指定要返回的列\n• FROM 指定数据来源表/视图\n• WHERE 过滤行（可在过滤列上建索引加速）\n• GROUP BY 聚合分组\n• ORDER BY 排序\n• LIMIT 限制返回行数\n"); // 执行语句
    // 语句
    } else if p.contains("优化") || p.contains("optimize") { // 否则若满足条件
        // 条件分支
        out.push_str("优化建议:\n1) 避免 SELECT *，只取需要的列\n2) 对 WHERE/ORDER BY 高频列建立索引\n3) LIKE '%x%' 无法用索引，考虑前缀匹配或全文索引\n4) 大数据量分页使用键集分页 (WHERE id > ?)\n5) 用 EXPLAIN QUERY PLAN 验证执行计划\n"); // 执行语句
    // 语句
    } else { // 否则分支
        // 语句
        out.push_str("可用能力: 解释 SQL / 生成查询 / 优化建议。\n当前库对象:\n"); // 语句
        out.push_str(if schema.is_empty() { // 执行语句
            "(未连接)" // 执行语句
        } else { // 否则分支
            schema // 执行语句
        }); // 语句
    } // 块结束
    out // 语句
} // 块结束


// ---------------- Snippet ----------------（中文说明）
pub(crate) fn snippet(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 snippet
    // 函数 snippet
    let mut save = false; // 变量 save
    let mut del: Option<usize> = None; // 变量 del
    let mut insert = false; // 变量 insert
    header(app, pal, ui, "", "\u{1F4CC} 代码片段"); // 调用 header
    ui.columns(2, |cols| { // 执行语句
        // 语句
        egui::Frame::none() // 字段/参数 egui
            .fill(pal.panel) // 调用方法 fill
            .stroke(Stroke::new(1.0_f32, pal.border)) // 调用方法 stroke
            .inner_margin(egui::Margin::same(10.0)) // 调用方法 inner_margin
            .show(&mut cols[0], |ui| { // 调用方法 show
                // 调用 none
                ui.label(RichText::new("片段列表").strong()); // 语句
                egui::ScrollArea::vertical() // 字段/参数 egui
                    .id_source("snipscroll") // 调用方法 id_source
                    .max_height(400.0) // 调用方法 max_height
                    .show(ui, |ui| { // 调用方法 show
                        // 调用 vertical
                        let snips: Vec<(String, String)> = app // 绑定变量 snips
                            .state.store // 调用方法 state
                            .snippets // 调用方法 snippets
                            .iter() // 调用方法 iter
                            .map(|s| (s.name.clone(), s.sql.clone())) // 映射转换值
                            .collect(); // 变量 snips
                        let mut pick: Option<usize> = None; // 变量 pick
                        for (i, (name, _)) in snips.iter().enumerate() { // 遍历循环
                            // 循环
                            let sel = matches!(&app.state.tabs[idx].kind, TabKind::Snippet(s) if s.selected == Some(i)); // 变量 sel
                            if ui.selectable_label(sel, name).clicked() { // 条件判断
                                pick = Some(i); // 赋值 pick
                            } // 条件分支
                        } // 块结束
                        if let Some(i) = pick { // 模式匹配条件分支
                            // 条件分支
                            if let TabKind::Snippet(s) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
                                // 条件分支
                                s.selected = Some(i); // 语句
                                s.edit_name = snips[i].0.clone(); // 语句
                                s.edit_sql = snips[i].1.clone(); // 语句
                            } // 块结束
                        } // 块结束
                    }); // 语句
            }); // 语句
        egui::Frame::none() // 字段/参数 egui
            .fill(pal.panel) // 调用方法 fill
            .stroke(Stroke::new(1.0_f32, pal.border)) // 调用方法 stroke
            .inner_margin(egui::Margin::same(10.0)) // 调用方法 inner_margin
            .show(&mut cols[1], |ui| { // 调用方法 show
                // 调用 none
                let s = match &mut app.state.tabs[idx].kind { // 绑定变量 s
                    TabKind::Snippet(s) => s, // 匹配分支处理
                    _ => return, // 匹配分支处理
                }; // 变量 s
                ui.horizontal(|ui| { // 执行语句
                    ui.label("名称:"); // 执行语句
                    ui.add(egui::TextEdit::singleline(&mut s.edit_name).desired_width(240.0)); // 执行语句
                }); // 语句
                ui.add_space(4.0); // 语句
                ui.add( // 执行语句
                    egui::TextEdit::multiline(&mut s.edit_sql) // 字段/参数 egui
                        .code_editor() // 调用方法 code_editor
                        .desired_rows(10) // 调用方法 desired_rows
                        .desired_width(f32::INFINITY), // 调用方法 desired_width
                ); // 语句
                ui.add_space(6.0); // 语句
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    if ui // 条件判断
                        .button(if s.selected.is_some() { // 调用方法 button
                            "更新" // 执行语句
                        } else { // 否则分支
                            "保存为新片段" // 执行语句
                        }) // 结束代码块
                        .clicked() // 调用方法 clicked
                    { // 开始代码块
                        save = true; // 赋值 save
                    } // 条件分支
                    if s.selected.is_some() && ui.button("删除").clicked() { // 条件判断
                        del = s.selected; // 赋值 del
                    } // 条件分支
                    if ui.button("插入到查询编辑器").clicked() { // 条件判断
                        insert = true; // 赋值 insert
                    } // 条件分支
                }); // 语句
            }); // 语句
    }); // 语句
    if save { // 条件判断
        // 条件分支
        if let TabKind::Snippet(s) = &app.state.tabs[idx].kind { // 模式匹配条件分支
            // 条件分支
            let name = s.edit_name.clone(); // 绑定变量 name
            let sql = s.edit_sql.clone(); // 绑定变量 sql
            let sel = s.selected; // 变量 name
            if let Some(i) = sel { // 模式匹配条件分支
                if i < app.state.store.snippets.len() { // 条件判断
                    app.state.store.snippets[i] = Snippet { name, sql }; // 赋值 app.state.store.snipp...
                } // 结束代码块
            } // 结束代码块
            // 条件分支
            else { // 否则分支
                app.state.store // 执行语句
                    .snippets // 调用方法 snippets
                    .push(Snippet { name, sql }); // 追加元素
            } // 否则分支
            app.save_store_ignore_error(); // 语句
            app.log("片段已保存"); // 语句
        } // 块结束
    } // 块结束
    if let Some(i) = del { // 模式匹配条件分支
        if i < app.state.store.snippets.len() { // 条件判断
            app.state.store.snippets.remove(i); // 执行语句
            app.save_store_ignore_error(); // 执行语句
        } // 结束代码块
        if let TabKind::Snippet(s) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            s.selected = None; // 赋值 s.selected
            s.edit_name.clear(); // 执行语句
            s.edit_sql.clear(); // 执行语句
        } // 结束代码块
    } // 条件分支
    if insert { // 条件判断
        // 条件分支
        let sql = match &app.state.tabs[idx].kind { // 绑定变量 sql
            TabKind::Snippet(s) => s.edit_sql.clone(), // 匹配分支处理
            _ => String::new(), // 匹配分支处理
        }; // 变量 sql
        if let Some(id) = app.state.store.connections.first().map(|c| c.id.clone()) { // 模式匹配条件分支
            // 条件分支
            app.open_connection(id.clone()); // 语句
            app.new_query(id); // 语句
            let ni = app.state.tabs.len() - 1; // 变量 ni
            if let TabKind::Query(q) = &mut app.state.tabs[ni].kind { // 模式匹配条件分支
                q.sql = sql; // 赋值 q.sql
            } // 条件分支
        } // 块结束
    } // 块结束
} // 块结束


// ---------------- Query History ----------------（中文说明：查询）
pub(crate) fn history(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 history
    // 函数 history
    let _ = idx; // 变量 _
    header(app, pal, ui, "", "\u{21BA} 查询历史"); // 调用 header
    let mut open: Option<usize> = None; // 变量 open
    let mut clear = false; // 变量 clear
    let items: Vec<String> = app.state.store.history.clone(); // 变量 items
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label( // 执行语句
                RichText::new(format!("共 {} 条（最多保留 50 条）", items.len())) // 执行语句
                    .color(pal.text_dim) // 调用方法 color
                    .size(12.0), // 调用方法 size
            ); // 语句
            if !items.is_empty() && ui.small_button("清空历史").clicked() { // 条件判断
                clear = true; // 赋值 clear
            } // 条件分支
        }); // 语句
        ui.add_space(6.0); // 语句
        if items.is_empty() { // 条件判断
            // 条件分支
            ui.label( // 执行语句
                RichText::new("暂无历史。在查询编辑器执行 SQL 后会自动记录。").color(pal.text_dim), // 执行语句
            ); // 语句
            return; // 返回
        } // 块结束
        egui::ScrollArea::vertical() // 字段/参数 egui
            .max_height(520.0) // 调用方法 max_height
            .show(ui, |ui| { // 调用方法 show
                // 调用 vertical
                for (i, sql) in items.iter().enumerate() { // 遍历循环
                    // 循环
                    let short: String = sql.lines().next().unwrap_or("").chars().take(90).collect(); // 变量 short
                    ui.horizontal(|ui| { // 执行语句
                        // 语句
                        if ui.button("\u{25B6} 打开").clicked() { // 条件判断
                            open = Some(i); // 赋值 open
                        } // 条件分支
                        ui.label(RichText::new(short).monospace().size(12.0).color(pal.text)); // 执行语句
                        // 语句
                    }); // 语句
                    ui.separator(); // 语句
                } // 块结束
            }); // 语句
    }); // 语句
    if clear { // 条件判断
        app.state.store.history.clear(); // 执行语句
        app.save_store_ignore_error(); // 执行语句
    } // 条件分支
    if let Some(i) = open { // 模式匹配条件分支
        // 条件分支
        if let Some(sql) = app.state.store.history.get(i).cloned() { // 模式匹配条件分支
            // 条件分支
            if let Some(id) = app // 模式匹配条件分支
                .state.selected_conn // 调用方法 state
                .clone() // 克隆数据
                .or_else(|| app.state.store.connections.first().map(|c| c.id.clone())) // 调用方法 or_else
            { // 开始代码块
                // 条件分支
                app.open_connection(id.clone()); // 语句
                app.new_query(id); // 语句
                let ni = app.state.tabs.len() - 1; // 变量 ni
                if let TabKind::Query(q) = &mut app.state.tabs[ni].kind { // 模式匹配条件分支
                    q.sql = sql; // 赋值 q.sql
                } // 条件分支
            } // 块结束
        } // 块结束
    } // 块结束
} // 块结束


// ---------------- SQL Outline / Refactor ----------------（中文说明）
pub(crate) fn outline(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 outline
    // 函数 outline
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Outline(o) => o.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2263} SQL 大纲 / 重构"); // 调用 header
    let mut analyze = false; // 变量 analyze
    let mut reformat = false; // 变量 reformat
                              // Auto-analyze on first show so the outline is immediately visible.（中文说明）
    let need = matches!(&app.state.tabs[idx].kind, TabKind::Outline(o) if o.message.is_empty() && !o.sql.trim().is_empty()); // 变量 need
    if need { // 条件判断
        // 条件分支
        let sql = match &app.state.tabs[idx].kind { // 绑定变量 sql
            TabKind::Outline(o) => o.sql.clone(), // 匹配分支处理
            _ => String::new(), // 匹配分支处理
        }; // 变量 sql
        let report = analyze_sql(&sql); // 变量 report
        if let TabKind::Outline(o) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            o.message = report; // 赋值 o.message
        } // 条件分支
    } // 块结束
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind { // 绑定变量 d
            TabKind::Outline(o) => o, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 d
        ui.label("SQL 文本"); // 语句
        ui.add( // 执行语句
            egui::TextEdit::multiline(&mut d.sql) // 字段/参数 egui
                .code_editor() // 调用方法 code_editor
                .desired_rows(6) // 调用方法 desired_rows
                .desired_width(f32::INFINITY), // 调用方法 desired_width
        ); // 语句
        ui.add_space(6.0); // 语句
        ui.horizontal(|ui| { // 执行语句
            // 语句
            if ui // 条件判断
                .button( // 调用方法 button
                    RichText::new("\u{1F50E} 分析大纲") // 执行语句
                        .color(pal.contrast_text(pal.accent)) // 调用方法 color
                        .background_color(pal.accent), // 调用方法 background_color
                ) // 结束代码块
                .clicked() // 调用方法 clicked
            { // 开始代码块
                analyze = true; // 赋值 analyze
            } // 条件分支
            if ui.button("\u{2728} 格式化为美化 SQL").clicked() { // 条件判断
                reformat = true; // 赋值 reformat
            } // 条件分支
        }); // 语句
        if !d.message.is_empty() { // 条件判断
            // 条件分支
            ui.add_space(6.0); // 语句
            ui.label(RichText::new("分析结果").strong()); // 语句
            egui::ScrollArea::vertical() // 字段/参数 egui
                .max_height(400.0) // 调用方法 max_height
                .show(ui, |ui| { // 调用方法 show
                    // 调用 vertical
                    ui.label(RichText::new(&d.message).monospace().size(12.0)); // 语句
                }); // 语句
        } // 块结束
    }); // 语句
    if reformat { // 条件判断
        // 条件分支
        if let TabKind::Outline(d) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            d.sql = beautify_sql(&d.sql); // 赋值 d.sql
        } // 条件分支
    } // 块结束
    if analyze { // 条件判断
        // 条件分支
        let sql = match &app.state.tabs[idx].kind { // 绑定变量 sql
            TabKind::Outline(d) => d.sql.clone(), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 sql
        let report = analyze_sql(&sql); // 变量 report
        if let TabKind::Outline(d) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            d.message = report; // 赋值 d.message
        } // 条件分支
    } // 块结束
} // 块结束

/// Produce a structural outline (statements, tables, columns, keywords) plus（中文说明：状态、表）
/// lightweight refactor suggestions for a SQL script.（中文说明）

// ---------------- Settings ----------------（中文说明）
pub(crate) fn settings(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui) { // 定义公开函数 settings
    // 函数 settings
    let mut changed = false; // 设置是否发生变化
    egui::Frame::none() // 字段/参数 egui
        .fill(pal.panel) // 调用方法 fill
        .inner_margin(egui::Margin::symmetric(8.0, 5.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            // 调用 none
            ui.label(RichText::new("\u{1F527} 设置").strong().size(14.0)); // 语句
        }); // 语句
    ui.separator(); // 语句
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label("主题:"); // 语句
            let cur = navicat_ui_kit::label_of(&app.state.theme); // 变量 cur
            egui::ComboBox::from_id_salt("theme_select") // 调用 from_id_salt
                .selected_text(cur) // 语句
                .show_ui(ui, |ui| { // 调用方法 show_ui
                    // 语句
                    for t in navicat_ui_kit::THEMES { // 遍历循环
                        // 循环
                        if ui.selectable_label(app.state.theme == t.key, t.label).clicked() { // 条件判断
                            // 条件分支
                            let key = t.key; // 变量 key
                            app.request_theme(key); // 语句
                        } // 块结束
                    } // 块结束
                }); // 语句
        }); // 语句
        ui.add_space(8.0); // 语句
        ui.label("每页行数:"); // 语句
        let mut ps = app.state.store.settings.page_size as i64; // 变量 ps
        if ui // 条件判断
            .add(egui::DragValue::new(&mut ps).range(10..=5000)) // 调用方法 add
            .changed() // 调用方法 changed
        { // 开始代码块
            app.state.store.settings.page_size = ps as usize; // 赋值 app.state.store.setti...
            changed = true; // 赋值 changed
        } // 条件分支
        ui.label("树形视图缩放:"); // 语句
        if ui // 条件判断
            .add(egui::Slider::new(&mut app.state.store.settings.tree_zoom, 0.7..=1.9).text("倍")) // 调用方法 add
            .changed() // 调用方法 changed
        { // 开始代码块
            changed = true; // 赋值 changed
        } // 条件分支
        changed |= ui // 执行语句
            .checkbox(&mut app.state.store.settings.confirm_delete, "删除前确认") // 调用方法 checkbox
            .changed(); // 语句
        changed |= ui // 执行语句
            .checkbox( // 调用方法 checkbox
                &mut app.state.store.settings.auto_commit, // 执行语句
                "自动提交（关闭后查询编辑器将整段脚本包在事务中执行）", // 执行语句
            ) // 语句
            .on_hover_text( // 调用方法 on_hover_text
                "开启：每条语句独立自动提交；关闭：一次运行的整段脚本作为单个事务原子执行", // 执行语句
            ) // 结束代码块
            .changed(); // 语句
        ui.add_space(8.0); // 语句
        ui.label(format!( // 执行语句
            "数据目录: {}", // 执行语句
            app.services.store_dir().to_string_lossy() // 执行语句
        )); // 语句
        ui.label(format!( // 执行语句
            "配置文件: {}", // 执行语句
            app.services.store_path().to_string_lossy() // 执行语句
        )); // 语句
        ui.label( // 执行语句
            RichText::new("Windows 密码由当前用户 DPAPI 加密；Unix 配置文件权限为 0600。") // 执行语句
                .size(11.0) // 调用方法 size
                .color(pal.text_dim), // 调用方法 color
        ); // 凭据保护说明
        ui.add_space(8.0); // 语句
        if ui.button("立即保存设置").clicked() { // 条件判断
            // 手动保存
            changed = false; // 已在当前帧处理
            match app.services.save_store(&app.state.store) { // 模式匹配分支
                // 实际保存并反馈结果
                Ok(_) => app.log("设置已保存"), // 成功
                Err(e) => app.log(format!("设置保存失败: {e}")), // 失败
            } // match 结束
        } // if 结束
    }); // 语句
    if changed { // 条件判断
        app.save_store_ignore_error(); // 执行语句
    } // 仅在设置变化时写盘，避免每帧 I/O
} // 块结束