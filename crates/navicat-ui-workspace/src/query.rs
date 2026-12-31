use egui::{RichText, Stroke}; // 引入模块 egui::
pub use navicat_domain::sql::beautify_sql; // 引入模块 navicat_domain::sql::beautify_sql
use navicat_domain::{QueryResult, TabKind, UiDrawCtx, QUERY_PAGE_ROWS}; // 引入模块 navicat_domain::
pub use navicat_ui_kit::{render_result, render_result_limited}; // 引入模块 navicat_ui_kit::
use navicat_ui_kit::{conn_badge, Palette}; // 引入模块 navicat_ui_kit::

pub fn draw(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 draw
    let mut run = false; // 声明可变变量 run
    let mut explain = false; // 声明可变变量 explain
    let mut beautify = false; // 声明可变变量 beautify
    let mut save_snippet = false; // 声明可变变量 save_snippet
    let mut active_result: Option<usize> = None; // 声明可变变量 active_result
    let mut load_more = false; // 声明可变变量 load_more

    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Query(q) => q.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 结束代码块

    egui::Frame::none() // 字段/参数 egui
        .fill(pal.panel) // 调用方法 fill
        .inner_margin(egui::Margin::symmetric(8.0, 5.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            ui.horizontal_wrapped(|ui| { // 执行语句
                conn_badge(ui, app, &conn_id); // 调用 conn_badge
                if ui // 条件判断
                    .button( // 调用方法 button
                        RichText::new("\u{25B6} 运行 (Ctrl+Enter)") // 执行语句
                            .color(pal.contrast_text(pal.success)) // 调用方法 color
                            .background_color(pal.success), // 调用方法 background_color
                    ) // 结束代码块
                    .clicked() // 调用方法 clicked
                { // 开始代码块
                    run = true; // 赋值 run
                } // 结束代码块
                if ui.button("\u{1F50E} Explain").clicked() { // 条件判断
                    explain = true; // 赋值 explain
                } // 结束代码块
                if ui.button("\u{2728} 美化 SQL").clicked() { // 条件判断
                    beautify = true; // 赋值 beautify
                } // 结束代码块
                if ui.button("\u{1F4CC} 保存为片段").clicked() { // 条件判断
                    save_snippet = true; // 赋值 save_snippet
                } // 结束代码块
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                    if let TabKind::Query(q) = &app.state.tabs[idx].kind { // 模式匹配条件分支
                        ui.label(RichText::new(&q.message).size(12.0).color(pal.text_dim)); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
    ui.separator(); // 执行语句

    let avail_h = ui.available_height(); // 绑定变量 avail_h
    let editor_h = (avail_h * 0.40).max(120.0); // 绑定变量 editor_h

    egui::Frame::none() // 字段/参数 egui
        .fill(pal.panel) // 调用方法 fill
        .stroke(Stroke::new(1.0_f32, pal.border)) // 调用方法 stroke
        .show(ui, |ui| { // 调用方法 show
            if let TabKind::Query(q) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
                let resp = ui.add_sized( // 绑定变量 resp
                    [ui.available_width(), editor_h - 8.0], // 执行语句
                    egui::TextEdit::multiline(&mut q.sql) // 字段/参数 egui
                        .code_editor() // 调用方法 code_editor
                        .desired_width(f32::INFINITY) // 调用方法 desired_width
                        .hint_text("-- 输入 SQL"), // 调用方法 hint_text
                ); // 执行语句
                if resp.has_focus() // 条件判断
                    && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter)) // 执行语句
                { // 开始代码块
                    run = true; // 赋值 run
                } // 结束代码块
            } // 结束代码块
        }); // 结束代码块
    ui.add_space(4.0); // 执行语句

    let (results_len, msg) = match &app.state.tabs[idx].kind { // 解构绑定变量
        TabKind::Query(q) => (q.results.len(), q.message.clone()), // 匹配分支处理
        _ => (0, String::new()), // 匹配分支处理
    }; // 结束代码块
    if results_len == 0 { // 条件判断
        ui.centered_and_justified(|ui| { // 执行语句
            ui.label( // 执行语句
                RichText::new("按 “运行” 或 Ctrl+Enter 执行 SQL，结果将显示在此处。") // 执行语句
                    .color(pal.text_dim), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
    } else { // 否则分支
        ui.horizontal(|ui| { // 执行语句
            if let TabKind::Query(q) = &app.state.tabs[idx].kind { // 模式匹配条件分支
                for (i, r) in q.results.iter().enumerate() { // 遍历循环
                    let label = if r.error.is_some() { // 绑定变量 label
                        format!("结果 {}  \u{2716} 错误", i + 1) // 格式化字符串
                    } else if r.is_select { // 否则若满足条件
                        format!( // 格式化字符串
                            "结果 {}  ({} 行{})", // 执行语句
                            i + 1, // 执行语句
                            r.rows.len(), // 执行语句
                            if r.truncated { "，已截断" } else { "" } // 条件判断
                        ) // 结束代码块
                    } else { // 否则分支
                        format!("语句 {}  ({} 行)", i + 1, r.affected) // 格式化字符串
                    }; // 结束代码块
                    let sel = i == q.active_result; // 绑定变量 sel
                    if ui // 条件判断
                        .selectable_label(sel, RichText::new(label).size(12.0)) // 调用方法 selectable_label
                        .clicked() // 调用方法 clicked
                    { // 开始代码块
                        active_result = Some(i); // 赋值 active_result
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                ui.label(RichText::new(msg).size(12.0).color(pal.text_dim)); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.separator(); // 执行语句
        egui::Frame::none().fill(pal.panel).show(ui, |ui| { // 字段/参数 egui
            if let TabKind::Query(q) = &app.state.tabs[idx].kind { // 模式匹配条件分支
                let ar = q.active_result.min(q.results.len().saturating_sub(1)); // 绑定变量 ar
                if let Some(r) = q.results.get(ar) { // 模式匹配条件分支
                    let visible = q.visible_rows.get(ar).copied().unwrap_or(QUERY_PAGE_ROWS); // 绑定变量 visible
                    if render_result_limited(ui, pal, r, visible) { // 条件判断
                        load_more = true; // 赋值 load_more
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        }); // 结束代码块
    } // 结束代码块

    if run { // 条件判断
        app.run_query_at(idx, None); // 执行语句
        if let TabKind::Query(q) = &app.state.tabs[idx].kind { // 模式匹配条件分支
            let sql = q.sql.clone(); // 绑定变量 sql
            if !sql.trim().is_empty() && !app.state.store.history.contains(&sql) { // 条件判断
                app.state.store.history.insert(0, sql); // 执行语句
                if app.state.store.history.len() > 50 { // 条件判断
                    app.state.store.history.truncate(50); // 执行语句
                } // 结束代码块
                app.save_store_ignore_error(); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    if explain { // 条件判断
        if let TabKind::Query(q) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            let first: String = q.sql.split(';').next().unwrap_or("").to_string(); // 绑定变量 first
            let sql = format!("EXPLAIN QUERY PLAN {}", first); // 绑定变量 sql
            let res = if let Some(eng) = app.engines.get(&q.conn_id) { // 绑定变量 res
                eng.query(&sql) // 执行语句
            } else { // 否则分支
                Default::default() // 执行语句
            }; // 结束代码块
            q.results = vec![explain_tree(&res)]; // 赋值 q.results
            q.visible_rows = vec![q.results[0].rows.len().min(QUERY_PAGE_ROWS)]; // 赋值 q.visible_rows
            q.active_result = 0; // 赋值 q.active_result
            q.message = "执行计划（可视化）".into(); // 赋值 q.message
        } // 结束代码块
    } // 结束代码块
    if beautify { // 条件判断
        if let TabKind::Query(q) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            q.sql = beautify_sql(&q.sql); // 赋值 q.sql
        } // 结束代码块
    } // 结束代码块
    if save_snippet { // 条件判断
        if let TabKind::Query(q) = &app.state.tabs[idx].kind { // 模式匹配条件分支
            let sql = q.sql.clone(); // 绑定变量 sql
            let n = app.state.store.snippets.len() + 1; // 绑定变量 n
            app.add_snippet(format!("片段 {}", n), sql); // 执行语句
            app.log("已保存为代码片段"); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if let Some(i) = active_result { // 模式匹配条件分支
        if let TabKind::Query(q) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            q.active_result = i; // 赋值 q.active_result
        } // 结束代码块
    } // 结束代码块
    if load_more { // 条件判断
        if let TabKind::Query(q) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            let ar = q.active_result.min(q.results.len().saturating_sub(1)); // 绑定变量 ar
            if q.visible_rows.len() < q.results.len() { // 条件判断
                q.visible_rows.resize(q.results.len(), 0); // 执行语句
            } // 结束代码块
            if let Some(result) = q.results.get(ar) { // 模式匹配条件分支
                let current = q.visible_rows.get(ar).copied().unwrap_or(QUERY_PAGE_ROWS); // 绑定变量 current
                if let Some(slot) = q.visible_rows.get_mut(ar) { // 模式匹配条件分支
                    *slot = (current + QUERY_PAGE_ROWS).min(result.rows.len()); // 赋值 *slot
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// Turn `EXPLAIN QUERY PLAN` rows (id, parent, notused, detail) into an（中文说明：查询）
/// indented single-column tree view.（中文说明：列）
fn explain_tree(res: &QueryResult) -> QueryResult { // 定义函数 explain_tree
    if res.error.is_some() || res.columns.is_empty() { // 条件判断
        return res.clone(); // 返回结果
    } // 结束代码块
    let find = |name: &str| { // 绑定变量 find
        res.columns // 执行语句
            .iter() // 调用方法 iter
            .position(|c| c.eq_ignore_ascii_case(name)) // 调用方法 position
    }; // 结束代码块
    let (id_i, par_i, det_i) = match (find("id"), find("parent"), find("detail")) { // 解构绑定变量
        (Some(a), Some(b), Some(c)) => (a, b, c), // 匹配分支处理
        _ => { // 匹配分支处理
            let last = res.columns.len() - 1; // 绑定变量 last
            let rows: Vec<Vec<Option<String>>> = res // 绑定变量 rows
                .rows // 调用方法 rows
                .iter() // 调用方法 iter
                .map(|r| vec![r.get(last).cloned().flatten()]) // 映射转换值
                .collect(); // 收集为集合
            return QueryResult { // 返回结果
                columns: vec![res.columns[last].clone()], // 字段/参数 columns
                rows, // 传入或列举 rows
                is_select: true, // 字段/参数 is_select
                ..Default::default() // 链式调用
            }; // 结束代码块
        } // 结束代码块
    }; // 结束代码块
    use std::collections::HashMap; // 引入模块 std::collections::HashMap
    let mut children: HashMap<String, Vec<(String, String)>> = HashMap::new(); // 声明可变变量 children
    let mut roots: Vec<(String, String)> = Vec::new(); // 声明可变变量 roots
    for r in &res.rows { // 遍历循环
        let id = r.get(id_i).cloned().flatten().unwrap_or_default(); // 绑定变量 id
        let parent = r.get(par_i).cloned().flatten().unwrap_or_default(); // 绑定变量 parent
        let detail = r.get(det_i).cloned().flatten().unwrap_or_default(); // 绑定变量 detail
        if parent.is_empty() || parent == "0" { // 条件判断
            roots.push((id, detail)); // 执行语句
        } else { // 否则分支
            children.entry(parent).or_default().push((id, detail)); // 执行语句
        } // 结束代码块
    } // 结束代码块
    let mut out: Vec<Vec<Option<String>>> = Vec::new(); // 声明可变变量 out
    fn walk( // 定义函数 walk
        id: &str, // 字段/参数 id
        detail: &str, // 字段/参数 detail
        depth: usize, // 字段/参数 depth
        children: &std::collections::HashMap<String, Vec<(String, String)>>, // 字段/参数 children
        out: &mut Vec<Vec<Option<String>>>, // 字段/参数 out
    ) { // 执行语句
        let prefix = if depth == 0 { // 绑定变量 prefix
            String::new() // 执行语句
        } else { // 否则分支
            format!("{}|- ", "   ".repeat(depth - 1)) // 格式化字符串
        }; // 结束代码块
        out.push(vec![Some(format!("{}{}", prefix, detail))]); // 执行语句
        if let Some(kids) = children.get(id) { // 模式匹配条件分支
            for (cid, cdet) in kids { // 遍历循环
                walk(cid, cdet, depth + 1, children, out); // 调用 walk
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    for (id, detail) in &roots { // 遍历循环
        walk(id, detail, 0, &children, &mut out); // 调用 walk
    } // 结束代码块
    if out.is_empty() { // 条件判断
        for r in &res.rows { // 遍历循环
            out.push(vec![r.get(det_i).cloned().flatten()]); // 执行语句
        } // 结束代码块
    } // 结束代码块
    QueryResult { // 构造或分支 QueryResult
        columns: vec!["执行计划".into()], // 字段/参数 columns
        rows: out, // 字段/参数 rows
        is_select: true, // 字段/参数 is_select
        statement: res.statement.clone(), // 字段/参数 statement
        ..Default::default() // 链式调用
    } // 结束代码块
} // 结束代码块
