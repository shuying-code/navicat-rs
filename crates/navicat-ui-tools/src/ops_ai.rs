//! 运维、权限、片段、历史、SQL 大纲、AI 助手与系统设置工具模块。

use crate::header;
use egui::{RichText, Stroke};
pub use navicat_domain::sql::analyze_sql;
use navicat_domain::sql::{self, beautify_sql};
use navicat_domain::{ObjKind, Snippet, TabKind, UiDrawCtx};
use navicat_ui_kit::{card, mini_badge, Palette};

// ---------------- Automation ----------------
pub(crate) fn automation(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 automation
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Automation(a) => a.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2699} 自动化 / 计划任务"); // 调用 header
    let mut add = false; // 变量 add
    card(pal).show(ui, |ui| {
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind {
            TabKind::Automation(a) => a,
            _ => return,
        }; // 变量 d
        ui.label("计划任务（本地执行，无云端依赖）:"); // 语句
        ui.add_space(6.0); // 语句
        for t in &d.tasks {
            ui.label(RichText::new(format!("\u{23F0} {}", t)).size(13.0));
        } // 循环
        ui.add_space(8.0); // 语句
        if ui
            .button(
                RichText::new("+ 新建计划任务")
                    .color(pal.contrast_text(pal.accent))
                    .background_color(pal.accent),
            )
            .clicked()
        {
            add = true;
        } // 条件分支
    }); // 语句
    if add {
        if let TabKind::Automation(a) = &mut app.state.tabs[idx].kind {
            a.tasks.push(format!("备份任务 {}", a.tasks.len() + 1));
        }
    } // 条件分支
} // 块结束


// ---------------- Users ----------------
pub(crate) fn users(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 users
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Users(u) => u.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F465} 用户与权限"); // 调用 header
    card(pal).show(ui, |ui| {
        // 调用 card
        ui.horizontal(|ui| {
            // 语句
            mini_badge(ui, "全部权限已开放", pal.success); // 调用 mini_badge
            ui.label(
                RichText::new("本应用不设任何用户、角色或权限限制。")
                    .color(pal.text_dim)
                    .size(12.0),
            ); // 语句
        }); // 语句
        ui.add_space(8.0); // 语句
        egui::Grid::new("usersgrid")
            .num_columns(4)
            .striped(true)
            .spacing([18.0, 5.0])
            .show(ui, |ui| {
                // 调用 new
                for h in ["用户", "主机", "角色", "权限"] {
                    ui.label(RichText::new(h).strong().size(12.0));
                } // 循环
                ui.end_row(); // 语句
                for (u, hst, role) in [
                    ("root", "%", "DBA"),
                    ("app", "10.0.%", "读写"),
                    ("report", "%", "只读"),
                    ("guest", "localhost", "受限"),
                ] {
                    // 循环
                    ui.label(u);
                    ui.label(hst);
                    ui.label(role);
                    ui.label(RichText::new("全部").color(pal.success)); // 语句
                    ui.end_row(); // 语句
                } // 块结束
            }); // 语句
        ui.add_space(8.0); // 语句
        ui.label(
            RichText::new(
                "提示: SQLite 无内置用户/权限系统，此处为界面展示；所有对象的增删改查均无限制。",
            )
            .size(11.0)
            .color(pal.text_dim),
        ); // 语句
    }); // 语句
} // 块结束


// ---------------- AI ----------------
pub(crate) fn ai(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 ai
    let mut ask = false; // 变量 ask
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Ai(a) => a.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2728} AI 助手（本地离线）"); // 调用 header
    card(pal).show(ui, |ui| {
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind {
            TabKind::Ai(a) => a,
            _ => return,
        }; // 变量 d
        ui.horizontal(|ui| {
            // 语句
            if ui.button("解释 SQL").clicked() {
                d.prompt = format!("解释: {}", first_select(&d.prompt));
                ask = true;
            } // 条件分支
            if ui.button("生成查询").clicked() {
                d.prompt = "生成查询: 按国家统计客户数量".into();
                ask = true;
            } // 条件分支
            if ui.button("优化建议").clicked() {
                d.prompt = "优化: SELECT * FROM customers WHERE name LIKE '%a%'".into();
                ask = true;
            } // 条件分支
        }); // 语句
        ui.add_space(6.0); // 语句
        ui.add(
            egui::TextEdit::multiline(&mut d.prompt)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .hint_text("向 AI 提问，例如：生成查询，按国家统计客户数量"),
        ); // 语句
        if ui
            .button(
                RichText::new("提问")
                    .color(pal.contrast_text(pal.accent))
                    .background_color(pal.accent),
            )
            .clicked()
        {
            ask = true;
        } // 条件分支
        if !d.answer.is_empty() {
            // 条件分支
            ui.add_space(8.0); // 语句
            egui::Frame::none()
                .fill(pal.bg)
                .rounding(egui::Rounding::same(6.0))
                .inner_margin(egui::Margin::same(10.0))
                .show(ui, |ui| {
                    // 调用 none
                    ui.label(RichText::new(&d.answer).monospace().size(12.5)); // 语句
                }); // 语句
        } // 块结束
    }); // 语句
    if ask {
        // 条件分支
        let (prompt, schema) = match &app.state.tabs[idx].kind {
            // 调用 let
            TabKind::Ai(a) => (
                a.prompt.clone(),
                app.engines
                    .get(&conn_id)
                    .map(|e| {
                        // 匹配分支
                        e.objects()
                            .into_iter()
                            .filter(|o| o.kind == ObjKind::Table)
                            .map(|o| {
                                // 语句
                                format!(
                                    "{}({})",
                                    o.name,
                                    e.columns(&o.name)
                                        .iter()
                                        .map(|c| c.name.clone())
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                ) // 语句
                            })
                            .collect::<Vec<_>>()
                            .join("; ") // 语句
                    })
                    .unwrap_or_default(),
            ), // 语句
            _ => (String::new(), String::new()), // 匹配分支
        }; // 块结束
        let ans = local_ai(&prompt, &schema); // 变量 ans
        if let TabKind::Ai(a) = &mut app.state.tabs[idx].kind {
            a.answer = ans;
        } // 条件分支
    } // 块结束
} // 块结束

fn first_select(s: &str) -> String {
    // 函数 first_select
    let idx = s
        .as_bytes()
        .windows(6)
        .position(|w| w.eq_ignore_ascii_case(b"SELECT"))
        .unwrap_or(0); // 按字节查找 ASCII 关键字
    s.get(idx..).unwrap_or(s).to_string() // 保证索引落在 UTF-8 字符边界
} // 块结束

fn local_ai(prompt: &str, schema: &str) -> String {
    // 函数 local_ai
    let p = prompt.to_lowercase(); // 变量 p
    let mut out = String::new(); // 变量 out
    if p.contains("生成") || p.contains("查询") && (p.contains("统计") || p.contains("count"))
    {
        // 条件分支
        out.push_str("建议 SQL:\n"); // 语句
        if p.contains("国家") || p.contains("country") {
            // 条件分支
            out.push_str("SELECT country, COUNT(*) AS cnt\nFROM customers\nGROUP BY country\nORDER BY cnt DESC;\n");
        // 语句
        } else if p.contains("销售") || p.contains("sales") {
            // 条件分支
            out.push_str("SELECT strftime('%Y-%m', order_date) AS month, SUM(total) AS total\nFROM orders\nGROUP BY month\nORDER BY month;\n");
        // 语句
        } else {
            // 语句
            out.push_str("SELECT * FROM customers LIMIT 100;\n"); // 语句
        } // 块结束
    } else if p.contains("解释") || p.contains("explain") {
        // 条件分支
        out.push_str("该语句解析:\n• SELECT 指定要返回的列\n• FROM 指定数据来源表/视图\n• WHERE 过滤行（可在过滤列上建索引加速）\n• GROUP BY 聚合分组\n• ORDER BY 排序\n• LIMIT 限制返回行数\n");
    // 语句
    } else if p.contains("优化") || p.contains("optimize") {
        // 条件分支
        out.push_str("优化建议:\n1) 避免 SELECT *，只取需要的列\n2) 对 WHERE/ORDER BY 高频列建立索引\n3) LIKE '%x%' 无法用索引，考虑前缀匹配或全文索引\n4) 大数据量分页使用键集分页 (WHERE id > ?)\n5) 用 EXPLAIN QUERY PLAN 验证执行计划\n");
    // 语句
    } else {
        // 语句
        out.push_str("可用能力: 解释 SQL / 生成查询 / 优化建议。\n当前库对象:\n"); // 语句
        out.push_str(if schema.is_empty() {
            "(未连接)"
        } else {
            schema
        }); // 语句
    } // 块结束
    out // 语句
} // 块结束


// ---------------- Snippet ----------------
pub(crate) fn snippet(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 snippet
    let mut save = false; // 变量 save
    let mut del: Option<usize> = None; // 变量 del
    let mut insert = false; // 变量 insert
    header(app, pal, ui, "", "\u{1F4CC} 代码片段"); // 调用 header
    ui.columns(2, |cols| {
        // 语句
        egui::Frame::none()
            .fill(pal.panel)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .inner_margin(egui::Margin::same(10.0))
            .show(&mut cols[0], |ui| {
                // 调用 none
                ui.label(RichText::new("片段列表").strong()); // 语句
                egui::ScrollArea::vertical()
                    .id_source("snipscroll")
                    .max_height(400.0)
                    .show(ui, |ui| {
                        // 调用 vertical
                        let snips: Vec<(String, String)> = app
                            .state.store
                            .snippets
                            .iter()
                            .map(|s| (s.name.clone(), s.sql.clone()))
                            .collect(); // 变量 snips
                        let mut pick: Option<usize> = None; // 变量 pick
                        for (i, (name, _)) in snips.iter().enumerate() {
                            // 循环
                            let sel = matches!(&app.state.tabs[idx].kind, TabKind::Snippet(s) if s.selected == Some(i)); // 变量 sel
                            if ui.selectable_label(sel, name).clicked() {
                                pick = Some(i);
                            } // 条件分支
                        } // 块结束
                        if let Some(i) = pick {
                            // 条件分支
                            if let TabKind::Snippet(s) = &mut app.state.tabs[idx].kind {
                                // 条件分支
                                s.selected = Some(i); // 语句
                                s.edit_name = snips[i].0.clone(); // 语句
                                s.edit_sql = snips[i].1.clone(); // 语句
                            } // 块结束
                        } // 块结束
                    }); // 语句
            }); // 语句
        egui::Frame::none()
            .fill(pal.panel)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .inner_margin(egui::Margin::same(10.0))
            .show(&mut cols[1], |ui| {
                // 调用 none
                let s = match &mut app.state.tabs[idx].kind {
                    TabKind::Snippet(s) => s,
                    _ => return,
                }; // 变量 s
                ui.horizontal(|ui| {
                    ui.label("名称:");
                    ui.add(egui::TextEdit::singleline(&mut s.edit_name).desired_width(240.0));
                }); // 语句
                ui.add_space(4.0); // 语句
                ui.add(
                    egui::TextEdit::multiline(&mut s.edit_sql)
                        .code_editor()
                        .desired_rows(10)
                        .desired_width(f32::INFINITY),
                ); // 语句
                ui.add_space(6.0); // 语句
                ui.horizontal(|ui| {
                    // 语句
                    if ui
                        .button(if s.selected.is_some() {
                            "更新"
                        } else {
                            "保存为新片段"
                        })
                        .clicked()
                    {
                        save = true;
                    } // 条件分支
                    if s.selected.is_some() && ui.button("删除").clicked() {
                        del = s.selected;
                    } // 条件分支
                    if ui.button("插入到查询编辑器").clicked() {
                        insert = true;
                    } // 条件分支
                }); // 语句
            }); // 语句
    }); // 语句
    if save {
        // 条件分支
        if let TabKind::Snippet(s) = &app.state.tabs[idx].kind {
            // 条件分支
            let name = s.edit_name.clone();
            let sql = s.edit_sql.clone();
            let sel = s.selected; // 变量 name
            if let Some(i) = sel {
                if i < app.state.store.snippets.len() {
                    app.state.store.snippets[i] = Snippet { name, sql };
                }
            }
            // 条件分支
            else {
                app.state.store
                    .snippets
                    .push(Snippet { name, sql });
            } // 否则分支
            app.save_store_ignore_error(); // 语句
            app.log("片段已保存"); // 语句
        } // 块结束
    } // 块结束
    if let Some(i) = del {
        if i < app.state.store.snippets.len() {
            app.state.store.snippets.remove(i);
            app.save_store_ignore_error();
        }
        if let TabKind::Snippet(s) = &mut app.state.tabs[idx].kind {
            s.selected = None;
            s.edit_name.clear();
            s.edit_sql.clear();
        }
    } // 条件分支
    if insert {
        // 条件分支
        let sql = match &app.state.tabs[idx].kind {
            TabKind::Snippet(s) => s.edit_sql.clone(),
            _ => String::new(),
        }; // 变量 sql
        if let Some(id) = app.state.store.connections.first().map(|c| c.id.clone()) {
            // 条件分支
            app.open_connection(id.clone()); // 语句
            app.new_query(id); // 语句
            let ni = app.state.tabs.len() - 1; // 变量 ni
            if let TabKind::Query(q) = &mut app.state.tabs[ni].kind {
                q.sql = sql;
            } // 条件分支
        } // 块结束
    } // 块结束
} // 块结束


// ---------------- Query History ----------------
pub(crate) fn history(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 history
    let _ = idx; // 变量 _
    header(app, pal, ui, "", "\u{21BA} 查询历史"); // 调用 header
    let mut open: Option<usize> = None; // 变量 open
    let mut clear = false; // 变量 clear
    let items: Vec<String> = app.state.store.history.clone(); // 变量 items
    card(pal).show(ui, |ui| {
        // 调用 card
        ui.horizontal(|ui| {
            // 语句
            ui.label(
                RichText::new(format!("共 {} 条（最多保留 50 条）", items.len()))
                    .color(pal.text_dim)
                    .size(12.0),
            ); // 语句
            if !items.is_empty() && ui.small_button("清空历史").clicked() {
                clear = true;
            } // 条件分支
        }); // 语句
        ui.add_space(6.0); // 语句
        if items.is_empty() {
            // 条件分支
            ui.label(
                RichText::new("暂无历史。在查询编辑器执行 SQL 后会自动记录。").color(pal.text_dim),
            ); // 语句
            return; // 返回
        } // 块结束
        egui::ScrollArea::vertical()
            .max_height(520.0)
            .show(ui, |ui| {
                // 调用 vertical
                for (i, sql) in items.iter().enumerate() {
                    // 循环
                    let short: String = sql.lines().next().unwrap_or("").chars().take(90).collect(); // 变量 short
                    ui.horizontal(|ui| {
                        // 语句
                        if ui.button("\u{25B6} 打开").clicked() {
                            open = Some(i);
                        } // 条件分支
                        ui.label(RichText::new(short).monospace().size(12.0).color(pal.text));
                        // 语句
                    }); // 语句
                    ui.separator(); // 语句
                } // 块结束
            }); // 语句
    }); // 语句
    if clear {
        app.state.store.history.clear();
        app.save_store_ignore_error();
    } // 条件分支
    if let Some(i) = open {
        // 条件分支
        if let Some(sql) = app.state.store.history.get(i).cloned() {
            // 条件分支
            if let Some(id) = app
                .state.selected_conn
                .clone()
                .or_else(|| app.state.store.connections.first().map(|c| c.id.clone()))
            {
                // 条件分支
                app.open_connection(id.clone()); // 语句
                app.new_query(id); // 语句
                let ni = app.state.tabs.len() - 1; // 变量 ni
                if let TabKind::Query(q) = &mut app.state.tabs[ni].kind {
                    q.sql = sql;
                } // 条件分支
            } // 块结束
        } // 块结束
    } // 块结束
} // 块结束


// ---------------- SQL Outline / Refactor ----------------
pub(crate) fn outline(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 outline
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Outline(o) => o.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2263} SQL 大纲 / 重构"); // 调用 header
    let mut analyze = false; // 变量 analyze
    let mut reformat = false; // 变量 reformat
                              // Auto-analyze on first show so the outline is immediately visible.
    let need = matches!(&app.state.tabs[idx].kind, TabKind::Outline(o) if o.message.is_empty() && !o.sql.trim().is_empty()); // 变量 need
    if need {
        // 条件分支
        let sql = match &app.state.tabs[idx].kind {
            TabKind::Outline(o) => o.sql.clone(),
            _ => String::new(),
        }; // 变量 sql
        let report = analyze_sql(&sql); // 变量 report
        if let TabKind::Outline(o) = &mut app.state.tabs[idx].kind {
            o.message = report;
        } // 条件分支
    } // 块结束
    card(pal).show(ui, |ui| {
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind {
            TabKind::Outline(o) => o,
            _ => return,
        }; // 变量 d
        ui.label("SQL 文本"); // 语句
        ui.add(
            egui::TextEdit::multiline(&mut d.sql)
                .code_editor()
                .desired_rows(6)
                .desired_width(f32::INFINITY),
        ); // 语句
        ui.add_space(6.0); // 语句
        ui.horizontal(|ui| {
            // 语句
            if ui
                .button(
                    RichText::new("\u{1F50E} 分析大纲")
                        .color(pal.contrast_text(pal.accent))
                        .background_color(pal.accent),
                )
                .clicked()
            {
                analyze = true;
            } // 条件分支
            if ui.button("\u{2728} 格式化为美化 SQL").clicked() {
                reformat = true;
            } // 条件分支
        }); // 语句
        if !d.message.is_empty() {
            // 条件分支
            ui.add_space(6.0); // 语句
            ui.label(RichText::new("分析结果").strong()); // 语句
            egui::ScrollArea::vertical()
                .max_height(400.0)
                .show(ui, |ui| {
                    // 调用 vertical
                    ui.label(RichText::new(&d.message).monospace().size(12.0)); // 语句
                }); // 语句
        } // 块结束
    }); // 语句
    if reformat {
        // 条件分支
        if let TabKind::Outline(d) = &mut app.state.tabs[idx].kind {
            d.sql = beautify_sql(&d.sql);
        } // 条件分支
    } // 块结束
    if analyze {
        // 条件分支
        let sql = match &app.state.tabs[idx].kind {
            TabKind::Outline(d) => d.sql.clone(),
            _ => return,
        }; // 变量 sql
        let report = analyze_sql(&sql); // 变量 report
        if let TabKind::Outline(d) = &mut app.state.tabs[idx].kind {
            d.message = report;
        } // 条件分支
    } // 块结束
} // 块结束

/// Produce a structural outline (statements, tables, columns, keywords) plus
/// lightweight refactor suggestions for a SQL script.

// ---------------- Settings ----------------
pub(crate) fn settings(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui) {
    // 函数 settings
    let mut changed = false; // 设置是否发生变化
    egui::Frame::none()
        .fill(pal.panel)
        .inner_margin(egui::Margin::symmetric(8.0, 5.0))
        .show(ui, |ui| {
            // 调用 none
            ui.label(RichText::new("\u{1F527} 设置").strong().size(14.0)); // 语句
        }); // 语句
    ui.separator(); // 语句
    card(pal).show(ui, |ui| {
        // 调用 card
        ui.horizontal(|ui| {
            // 语句
            ui.label("主题:"); // 语句
            let cur = navicat_ui_kit::label_of(&app.state.theme); // 变量 cur
            egui::ComboBox::from_id_salt("theme_select") // 调用 from_id_salt
                .selected_text(cur) // 语句
                .show_ui(ui, |ui| {
                    // 语句
                    for t in navicat_ui_kit::THEMES {
                        // 循环
                        if ui.selectable_label(app.state.theme == t.key, t.label).clicked() {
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
        if ui
            .add(egui::DragValue::new(&mut ps).range(10..=5000))
            .changed()
        {
            app.state.store.settings.page_size = ps as usize;
            changed = true;
        } // 条件分支
        ui.label("树形视图缩放:"); // 语句
        if ui
            .add(egui::Slider::new(&mut app.state.store.settings.tree_zoom, 0.7..=1.9).text("倍"))
            .changed()
        {
            changed = true;
        } // 条件分支
        changed |= ui
            .checkbox(&mut app.state.store.settings.confirm_delete, "删除前确认")
            .changed(); // 语句
        changed |= ui
            .checkbox(
                &mut app.state.store.settings.auto_commit,
                "自动提交（关闭后查询编辑器将整段脚本包在事务中执行）",
            ) // 语句
            .on_hover_text(
                "开启：每条语句独立自动提交；关闭：一次运行的整段脚本作为单个事务原子执行",
            )
            .changed(); // 语句
        ui.add_space(8.0); // 语句
        ui.label(format!(
            "数据目录: {}",
            app.services.store_dir().to_string_lossy()
        )); // 语句
        ui.label(format!(
            "配置文件: {}",
            app.services.store_path().to_string_lossy()
        )); // 语句
        ui.label(
            RichText::new("Windows 密码由当前用户 DPAPI 加密；Unix 配置文件权限为 0600。")
                .size(11.0)
                .color(pal.text_dim),
        ); // 凭据保护说明
        ui.add_space(8.0); // 语句
        if ui.button("立即保存设置").clicked() {
            // 手动保存
            changed = false; // 已在当前帧处理
            match app.services.save_store(&app.state.store) {
                // 实际保存并反馈结果
                Ok(_) => app.log("设置已保存"), // 成功
                Err(e) => app.log(format!("设置保存失败: {e}")), // 失败
            } // match 结束
        } // if 结束
    }); // 语句
    if changed {
        app.save_store_ignore_error();
    } // 仅在设置变化时写盘，避免每帧 I/O
} // 块结束