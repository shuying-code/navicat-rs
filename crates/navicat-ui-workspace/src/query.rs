use egui::{RichText, Stroke};
pub use navicat_domain::sql::beautify_sql;
use navicat_domain::{QueryResult, TabKind, UiDrawCtx, QUERY_PAGE_ROWS};
pub use navicat_ui_kit::{render_result, render_result_limited};
use navicat_ui_kit::{conn_badge, Palette};

pub fn draw(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    let mut run = false;
    let mut explain = false;
    let mut beautify = false;
    let mut save_snippet = false;
    let mut active_result: Option<usize> = None;
    let mut load_more = false;

    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Query(q) => q.conn_id.clone(),
        _ => return,
    };

    egui::Frame::none()
        .fill(pal.panel)
        .inner_margin(egui::Margin::symmetric(8.0, 5.0))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                conn_badge(ui, app, &conn_id);
                if ui
                    .button(
                        RichText::new("\u{25B6} 运行 (Ctrl+Enter)")
                            .color(pal.contrast_text(pal.success))
                            .background_color(pal.success),
                    )
                    .clicked()
                {
                    run = true;
                }
                if ui.button("\u{1F50E} Explain").clicked() {
                    explain = true;
                }
                if ui.button("\u{2728} 美化 SQL").clicked() {
                    beautify = true;
                }
                if ui.button("\u{1F4CC} 保存为片段").clicked() {
                    save_snippet = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let TabKind::Query(q) = &app.state.tabs[idx].kind {
                        ui.label(RichText::new(&q.message).size(12.0).color(pal.text_dim));
                    }
                });
            });
        });
    ui.separator();

    let avail_h = ui.available_height();
    let editor_h = (avail_h * 0.40).max(120.0);

    egui::Frame::none()
        .fill(pal.panel)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .show(ui, |ui| {
            if let TabKind::Query(q) = &mut app.state.tabs[idx].kind {
                let resp = ui.add_sized(
                    [ui.available_width(), editor_h - 8.0],
                    egui::TextEdit::multiline(&mut q.sql)
                        .code_editor()
                        .desired_width(f32::INFINITY)
                        .hint_text("-- 输入 SQL"),
                );
                if resp.has_focus()
                    && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter))
                {
                    run = true;
                }
            }
        });
    ui.add_space(4.0);

    let (results_len, msg) = match &app.state.tabs[idx].kind {
        TabKind::Query(q) => (q.results.len(), q.message.clone()),
        _ => (0, String::new()),
    };
    if results_len == 0 {
        ui.centered_and_justified(|ui| {
            ui.label(
                RichText::new("按 “运行” 或 Ctrl+Enter 执行 SQL，结果将显示在此处。")
                    .color(pal.text_dim),
            );
        });
    } else {
        ui.horizontal(|ui| {
            if let TabKind::Query(q) = &app.state.tabs[idx].kind {
                for (i, r) in q.results.iter().enumerate() {
                    let label = if r.error.is_some() {
                        format!("结果 {}  \u{2716} 错误", i + 1)
                    } else if r.is_select {
                        format!(
                            "结果 {}  ({} 行{})",
                            i + 1,
                            r.rows.len(),
                            if r.truncated { "，已截断" } else { "" }
                        )
                    } else {
                        format!("语句 {}  ({} 行)", i + 1, r.affected)
                    };
                    let sel = i == q.active_result;
                    if ui
                        .selectable_label(sel, RichText::new(label).size(12.0))
                        .clicked()
                    {
                        active_result = Some(i);
                    }
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(msg).size(12.0).color(pal.text_dim));
            });
        });
        ui.separator();
        egui::Frame::none().fill(pal.panel).show(ui, |ui| {
            if let TabKind::Query(q) = &app.state.tabs[idx].kind {
                let ar = q.active_result.min(q.results.len().saturating_sub(1));
                if let Some(r) = q.results.get(ar) {
                    let visible = q.visible_rows.get(ar).copied().unwrap_or(QUERY_PAGE_ROWS);
                    if render_result_limited(ui, pal, r, visible) {
                        load_more = true;
                    }
                }
            }
        });
    }

    if run {
        app.run_query_at(idx, None);
        if let TabKind::Query(q) = &app.state.tabs[idx].kind {
            let sql = q.sql.clone();
            if !sql.trim().is_empty() && !app.state.store.history.contains(&sql) {
                app.state.store.history.insert(0, sql);
                if app.state.store.history.len() > 50 {
                    app.state.store.history.truncate(50);
                }
                app.save_store_ignore_error();
            }
        }
    }
    if explain {
        if let TabKind::Query(q) = &mut app.state.tabs[idx].kind {
            let first: String = q.sql.split(';').next().unwrap_or("").to_string();
            let sql = format!("EXPLAIN QUERY PLAN {}", first);
            let res = if let Some(eng) = app.engines.get(&q.conn_id) {
                eng.query(&sql)
            } else {
                Default::default()
            };
            q.results = vec![explain_tree(&res)];
            q.visible_rows = vec![q.results[0].rows.len().min(QUERY_PAGE_ROWS)];
            q.active_result = 0;
            q.message = "执行计划（可视化）".into();
        }
    }
    if beautify {
        if let TabKind::Query(q) = &mut app.state.tabs[idx].kind {
            q.sql = beautify_sql(&q.sql);
        }
    }
    if save_snippet {
        if let TabKind::Query(q) = &app.state.tabs[idx].kind {
            let sql = q.sql.clone();
            let n = app.state.store.snippets.len() + 1;
            app.add_snippet(format!("片段 {}", n), sql);
            app.log("已保存为代码片段");
        }
    }
    if let Some(i) = active_result {
        if let TabKind::Query(q) = &mut app.state.tabs[idx].kind {
            q.active_result = i;
        }
    }
    if load_more {
        if let TabKind::Query(q) = &mut app.state.tabs[idx].kind {
            let ar = q.active_result.min(q.results.len().saturating_sub(1));
            if q.visible_rows.len() < q.results.len() {
                q.visible_rows.resize(q.results.len(), 0);
            }
            if let Some(result) = q.results.get(ar) {
                let current = q.visible_rows.get(ar).copied().unwrap_or(QUERY_PAGE_ROWS);
                if let Some(slot) = q.visible_rows.get_mut(ar) {
                    *slot = (current + QUERY_PAGE_ROWS).min(result.rows.len());
                }
            }
        }
    }
}

/// Turn `EXPLAIN QUERY PLAN` rows (id, parent, notused, detail) into an
/// indented single-column tree view.
fn explain_tree(res: &QueryResult) -> QueryResult {
    if res.error.is_some() || res.columns.is_empty() {
        return res.clone();
    }
    let find = |name: &str| {
        res.columns
            .iter()
            .position(|c| c.eq_ignore_ascii_case(name))
    };
    let (id_i, par_i, det_i) = match (find("id"), find("parent"), find("detail")) {
        (Some(a), Some(b), Some(c)) => (a, b, c),
        _ => {
            let last = res.columns.len() - 1;
            let rows: Vec<Vec<Option<String>>> = res
                .rows
                .iter()
                .map(|r| vec![r.get(last).cloned().flatten()])
                .collect();
            return QueryResult {
                columns: vec![res.columns[last].clone()],
                rows,
                is_select: true,
                ..Default::default()
            };
        }
    };
    use std::collections::HashMap;
    let mut children: HashMap<String, Vec<(String, String)>> = HashMap::new();
    let mut roots: Vec<(String, String)> = Vec::new();
    for r in &res.rows {
        let id = r.get(id_i).cloned().flatten().unwrap_or_default();
        let parent = r.get(par_i).cloned().flatten().unwrap_or_default();
        let detail = r.get(det_i).cloned().flatten().unwrap_or_default();
        if parent.is_empty() || parent == "0" {
            roots.push((id, detail));
        } else {
            children.entry(parent).or_default().push((id, detail));
        }
    }
    let mut out: Vec<Vec<Option<String>>> = Vec::new();
    fn walk(
        id: &str,
        detail: &str,
        depth: usize,
        children: &std::collections::HashMap<String, Vec<(String, String)>>,
        out: &mut Vec<Vec<Option<String>>>,
    ) {
        let prefix = if depth == 0 {
            String::new()
        } else {
            format!("{}|- ", "   ".repeat(depth - 1))
        };
        out.push(vec![Some(format!("{}{}", prefix, detail))]);
        if let Some(kids) = children.get(id) {
            for (cid, cdet) in kids {
                walk(cid, cdet, depth + 1, children, out);
            }
        }
    }
    for (id, detail) in &roots {
        walk(id, detail, 0, &children, &mut out);
    }
    if out.is_empty() {
        for r in &res.rows {
            out.push(vec![r.get(det_i).cloned().flatten()]);
        }
    }
    QueryResult {
        columns: vec!["执行计划".into()],
        rows: out,
        is_select: true,
        statement: res.statement.clone(),
        ..Default::default()
    }
}
