//! 监控与 BI 分析工具模块：服务器监控、数据剖析、图表仪表盘与报表生成。

use crate::{header, html_escape, tables_of};
use egui::{Color32, Pos2, RichText, Stroke, Vec2};
use navicat_domain::sql;
use navicat_domain::{ChartKind, DbEngine, ObjKind, QueryResult, TabKind, UiDrawCtx};
use navicat_ui_kit::{card, render_result, Palette};

// ---------------- Monitor ----------------
pub(crate) fn monitor(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 monitor
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Monitor(m) => m.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F4C8} 服务器监控"); // 调用 header
    let need = matches!(&app.state.tabs[idx].kind, TabKind::Monitor(m) if m.stats.is_empty()); // 首次打开或刷新后
    if need {
        // 只在此刻执行可能很慢的 integrity_check
        let stats = app
            .engines
            .get(&conn_id)
            .map(|e| monitor_stats(e.as_ref()))
            .unwrap_or_else(|| vec![("状态".into(), "未连接".into())]); // 计算一次
        if let TabKind::Monitor(m) = &mut app.state.tabs[idx].kind {
            m.stats = stats;
        } // 缓存
    } // if 结束
    let stats = match &app.state.tabs[idx].kind {
        TabKind::Monitor(m) => m.stats.clone(),
        _ => Vec::new(),
    }; // 读取缓存
    let mut refresh = false; // 是否刷新
    card(pal).show(ui, |ui| {
        // 调用 card
        egui::Grid::new("mongrid")
            .num_columns(2)
            .striped(true)
            .spacing([16.0, 6.0])
            .show(ui, |ui| {
                // 调用 new
                for (k, v) in &stats {
                    ui.label(RichText::new(k).strong());
                    ui.label(v);
                    ui.end_row();
                } // 循环
            }); // 语句
        ui.add_space(8.0); // 语句
        if ui.button("\u{1F504} 刷新").clicked() {
            refresh = true;
        } // 手动刷新，不再每帧做完整扫描
    }); // 语句
    if refresh {
        // 清空缓存，下一帧重新计算
        if let TabKind::Monitor(m) = &mut app.state.tabs[idx].kind {
            m.stats.clear();
        } // 清空
    } // if 结束
} // 块结束

fn monitor_stats(e: &dyn DbEngine) -> Vec<(String, String)> {
    // 计算监控指标
    vec![
        // 指标列表
        ("SQLite 版本".into(), e.sqlite_version()), // 版本
        (
            "页大小".into(),
            format!("{} 字节", e.pragma_i64("page_size")),
        ), // 页大小
        ("页数量".into(), e.pragma_i64("page_count").to_string()), // 页数量
        ("空闲页".into(), e.pragma_i64("freelist_count").to_string()), // 空闲页
        (
            "数据库大小".into(),
            format!("{} KB", e.db_file_size() / 1024),
        ), // 文件大小
        ("完整性检查".into(), e.integrity_check()), // 完整性检查
        ("journal_mode".into(), e.pragma_str("journal_mode")), // 日志模式
        (
            "表数量".into(),
            e.objects()
                .iter()
                .filter(|o| o.kind == ObjKind::Table)
                .count()
                .to_string(),
        ), // 表数量
        ("连接数".into(), "1 (本进程)".into()),     // 连接数
    ] // 列表结束
} // 函数结束


// ---------------- Profiling ----------------
pub(crate) fn profiling(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 profiling
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Profiling(p) => p.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F50E} 数据剖析"); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    card(pal).show(ui, |ui| {
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind {
            TabKind::Profiling(p) => p,
            _ => return,
        }; // 变量 d
        ui.horizontal(|ui| {
            // 语句
            ui.label("表:"); // 语句
            egui::ComboBox::from_id_source("prtable")
                .selected_text(if d.table.is_empty() {
                    "选择表".to_string()
                } else {
                    d.table.clone()
                }) // 调用 from_id_source
                .show_ui(ui, |ui| {
                    for t in &tables {
                        if ui.selectable_label(d.table == *t, t).clicked() {
                            d.table = t.clone();
                        }
                    }
                }); // 语句
            if ui
                .button(
                    RichText::new("计算统计")
                        .color(pal.contrast_text(pal.accent))
                        .background_color(pal.accent),
                )
                .clicked()
            {
                go = true;
            } // 条件分支
        }); // 语句
        if !d.stats.is_empty() {
            // 条件分支
            ui.add_space(8.0); // 语句
            egui::ScrollArea::vertical()
                .max_height(400.0)
                .show(ui, |ui| {
                    // 调用 vertical
                    egui::Grid::new("prgrid")
                        .num_columns(2)
                        .striped(true)
                        .spacing([16.0, 4.0])
                        .show(ui, |ui| {
                            // 调用 new
                            for (k, v) in &d.stats {
                                ui.label(RichText::new(k).strong().size(12.0));
                                ui.label(RichText::new(v).size(12.0));
                                ui.end_row();
                            } // 循环
                        }); // 语句
                }); // 语句
        } // 块结束
    }); // 语句
    if go {
        // 条件分支
        let table = match &app.state.tabs[idx].kind {
            TabKind::Profiling(p) => p.table.clone(),
            _ => return,
        }; // 变量 table
        let mut stats = Vec::new(); // 变量 stats
        if let Some(e) = app.engines.get(&conn_id) {
            // 条件分支
            let total = e.count(&table); // 整表行数只统计一次
            for c in e.columns(&table) {
                // 循环
                let cn = sql::quote_ident(&c.name); // 变量 cn
                let nulls: i64 = e
                    .query(&format!(
                        "SELECT COUNT(*) FROM {} WHERE {} IS NULL",
                        sql::quote_ident(&table),
                        cn
                    ))
                    .rows
                    .first()
                    .and_then(|r| r.first())
                    .and_then(|v| v.as_deref())
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0); // 变量 nulls
                let distinct: i64 = e
                    .query(&format!(
                        "SELECT COUNT(DISTINCT {}) FROM {}",
                        cn,
                        sql::quote_ident(&table)
                    ))
                    .rows
                    .first()
                    .and_then(|r| r.first())
                    .and_then(|v| v.as_deref())
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0); // 变量 distinct
                stats.push((format!("{} 行数", c.name), total.to_string())); // 语句
                stats.push((
                    format!("{} 空值/唯一值", c.name),
                    format!("{} / {}", nulls, distinct),
                )); // 语句
            } // 块结束
              // sample distinct values for first text column
            let top = e.query(&format!(
                "SELECT * FROM {} LIMIT 3",
                sql::quote_ident(&table)
            )); // 变量 top
            stats.push(("样本".into(), format!("{} 行预览", top.rows.len()))); // 语句
        } // 块结束
        if let TabKind::Profiling(p) = &mut app.state.tabs[idx].kind {
            p.stats = stats;
            p.computed = true;
        } // 条件分支
        app.log("数据剖析完成"); // 语句
    } // 块结束
} // 块结束


// ---------------- Chart ----------------
pub(crate) fn chart(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 chart
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Chart(c) => c.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F4CA} 图表 / 仪表盘"); // 调用 header
    card(pal).show(ui, |ui| {
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind {
            TabKind::Chart(c) => c,
            _ => return,
        }; // 变量 d
        ui.horizontal(|ui| {
            // 语句
            egui::ComboBox::from_id_source("chartkind")
                .selected_text(match d.kind {
                    ChartKind::Bar => "柱状图",
                    ChartKind::Line => "折线图",
                    ChartKind::Pie => "饼图",
                }) // 匹配分支
                .show_ui(ui, |ui| {
                    // 语句
                    if ui
                        .selectable_label(matches!(d.kind, ChartKind::Bar), "柱状图")
                        .clicked()
                    {
                        d.kind = ChartKind::Bar;
                    } // 条件分支
                    if ui
                        .selectable_label(matches!(d.kind, ChartKind::Line), "折线图")
                        .clicked()
                    {
                        d.kind = ChartKind::Line;
                    } // 条件分支
                    if ui
                        .selectable_label(matches!(d.kind, ChartKind::Pie), "饼图")
                        .clicked()
                    {
                        d.kind = ChartKind::Pie;
                    } // 条件分支
                }); // 语句
            if ui
                .button(
                    RichText::new("\u{25B6} 生成图表")
                        .color(pal.contrast_text(pal.accent))
                        .background_color(pal.accent),
                )
                .clicked()
            {
                go = true;
            } // 条件分支
        }); // 语句
        ui.add(
            egui::TextEdit::multiline(&mut d.sql)
                .code_editor()
                .desired_rows(2)
                .desired_width(f32::INFINITY),
        ); // 语句
        if !d.status.is_empty() {
            ui.colored_label(pal.text_dim, &d.status);
        } // 条件分支
    }); // 语句
    if go {
        // 条件分支
        let sql = match &app.state.tabs[idx].kind {
            TabKind::Chart(c) => c.sql.clone(),
            _ => return,
        }; // 变量 sql
        let res = if let Some(e) = app.engines.get(&conn_id) {
            e.query(&sql)
        } else {
            Default::default()
        }; // 变量 res
        if let TabKind::Chart(c) = &mut app.state.tabs[idx].kind {
            // 条件分支
            c.status = format!("{} 行", res.rows.len()); // 语句
            c.data = res; // 语句
        } // 块结束
        app.log("图表已生成"); // 语句
    } // 块结束
      // draw chart
    let (kind, data, lc, vc) = match &app.state.tabs[idx].kind {
        TabKind::Chart(c) => (c.kind, &c.data, c.label_col, c.value_col),
        _ => return,
    }; // 借用缓存，避免每帧复制
    if data.columns.is_empty() {
        // 条件分支
        ui.centered_and_justified(|ui| {
            ui.label(RichText::new("输入聚合 SQL 并点击“生成图表”").color(pal.text_dim));
        }); // 语句
        return; // 返回
    } // 块结束
    let avail = ui.available_rect_before_wrap(); // 变量 avail
    let painter = ui.painter_at(avail); // 变量 painter
    painter.rect_filled(avail, 0.0, pal.panel); // 语句
    if data.rows.is_empty() {
        return;
    } // 条件分支
    const CHART_POINT_LIMIT: usize = 200; // 老设备上限制每帧绘制的数据点
    let vals: Vec<(String, f64)> = data
        .rows
        .iter()
        .take(CHART_POINT_LIMIT)
        .map(|r| {
            // 变量 vals
            let label = r.get(lc).cloned().flatten().unwrap_or_default(); // 变量 label
            let v = r
                .get(vc)
                .cloned()
                .flatten()
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0); // 变量 v
            (label, v) // 语句
        })
        .collect(); // 语句
    let maxv = vals.iter().map(|(_, v)| *v).fold(0.0f64, f64::max).max(1.0); // 变量 maxv
    let colors = [
        Color32::from_rgb(0x22, 0x74, 0xE8),
        Color32::from_rgb(0x1E, 0x9E, 0x5A),
        Color32::from_rgb(0xE0, 0x8A, 0x1E),
        Color32::from_rgb(0x8E, 0x44, 0xAD),
        Color32::from_rgb(0xC7, 0x46, 0x34),
        Color32::from_rgb(0x29, 0xB5, 0xE8),
    ]; // 变量 colors
    match kind {
        // 分支匹配
        ChartKind::Bar => {
            // 匹配分支
            let n = vals.len(); // 变量 n
            let bw = (avail.width() - 80.0) / n as f32 * 0.7; // 变量 bw
            let gap = (avail.width() - 80.0) / n as f32; // 变量 gap
            let base = avail.bottom() - 40.0; // 变量 base
            let hmax = avail.height() - 80.0; // 变量 hmax
            for (i, (label, v)) in vals.iter().enumerate() {
                // 循环
                let x = avail.left() + 50.0 + i as f32 * gap; // 变量 x
                let h = (v / maxv) as f32 * hmax; // 变量 h
                let rect = egui::Rect::from_min_size(Pos2::new(x, base - h), Vec2::new(bw, h)); // 变量 rect
                painter.rect_filled(rect, 3.0, colors[i % colors.len()]); // 语句
                painter.text(
                    Pos2::new(x + bw / 2.0, base + 12.0),
                    egui::Align2::CENTER_CENTER,
                    label,
                    egui::FontId::proportional(11.0),
                    pal.text_dim,
                ); // 语句
                painter.text(
                    Pos2::new(x + bw / 2.0, base - h - 10.0),
                    egui::Align2::CENTER_CENTER,
                    format!("{:.0}", v),
                    egui::FontId::proportional(10.0),
                    pal.text,
                ); // 语句
            } // 块结束
            painter.line_segment(
                [
                    Pos2::new(avail.left() + 45.0, base),
                    Pos2::new(avail.right() - 10.0, base),
                ],
                Stroke::new(1.0_f32, pal.border),
            ); // 语句
        } // 块结束
        ChartKind::Line => {
            // 匹配分支
            let n = vals.len(); // 变量 n
            let w = avail.width() - 80.0; // 变量 w
            let h = avail.height() - 80.0; // 变量 h
            let base = avail.bottom() - 40.0; // 变量 base
            let step = if n > 1 { w / (n - 1) as f32 } else { w }; // 变量 step
            let mut pts = Vec::new(); // 变量 pts
            for (i, (_, v)) in vals.iter().enumerate() {
                // 循环
                let x = avail.left() + 50.0 + i as f32 * step; // 变量 x
                let y = base - (v / maxv) as f32 * h; // 变量 y
                pts.push(Pos2::new(x, y)); // 语句
            } // 块结束
            for w2 in pts.windows(2) {
                painter.line_segment([w2[0], w2[1]], Stroke::new(2.0_f32, pal.accent));
            } // 循环
            for (i, p) in pts.iter().enumerate() {
                painter.circle_filled(*p, 3.5, colors[i % colors.len()]);
            } // 循环
        } // 块结束
        ChartKind::Pie => {
            // 匹配分支
            let total: f64 = vals.iter().map(|(_, v)| *v).sum::<f64>().max(1.0); // 变量 total
            let center = avail.center(); // 变量 center
            let radius = (avail.height().min(avail.width()) * 0.4).min(200.0); // 变量 radius
            let mut start = 0.0f64; // 变量 start
            for (i, (label, v)) in vals.iter().enumerate() {
                // 循环
                let frac = v / total; // 变量 frac
                let end = start + frac * std::f64::consts::TAU; // 变量 end
                draw_wedge(
                    &painter,
                    center,
                    radius,
                    start,
                    end,
                    colors[i % colors.len()],
                ); // 调用 draw_wedge
                let mid = (start + end) / 2.0; // 变量 mid
                let lp = center
                    + Vec2::new(
                        (radius * 0.65 * mid.cos() as f32),
                        (radius * 0.65 * mid.sin() as f32),
                    ); // 变量 lp
                painter.text(
                    lp,
                    egui::Align2::CENTER_CENTER,
                    format!("{} {:.0}%", label, frac * 100.0),
                    egui::FontId::proportional(10.0),
                    Color32::WHITE,
                ); // 语句
                start = end; // 语句
            } // 块结束
        } // 块结束
    } // 块结束
    if data.rows.len() > CHART_POINT_LIMIT {
        // 数据被限幅
        painter.text(
            avail.left_top() + Vec2::new(8.0, 8.0),
            egui::Align2::LEFT_TOP,
            format!(
                "仅显示前 {} 个数据点（共 {} 个）",
                CHART_POINT_LIMIT,
                data.rows.len()
            ),
            egui::FontId::proportional(11.0),
            pal.warn,
        ); // 提示
    } // if 结束
} // 块结束

fn draw_wedge(p: &egui::Painter, c: Pos2, r: f32, a0: f64, a1: f64, color: Color32) {
    // 函数 draw_wedge
    let steps = 24; // 变量 steps
    let mut pts = vec![c]; // 变量 pts
    for i in 0..=steps {
        // 循环
        let a = a0 + (a1 - a0) * i as f64 / steps as f64; // 变量 a
        pts.push(c + Vec2::new((r * a.cos() as f32), (r * a.sin() as f32))); // 语句
    } // 块结束
    p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE)); // 语句
} // 块结束


// ---------------- Report ----------------
pub(crate) fn report(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 report
    let mut go = false; // 变量 go
    let mut export = false; // 变量 export
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Report(r) => r.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F4CB} 报表"); // 调用 header
    card(pal).show(ui, |ui| {
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind {
            TabKind::Report(r) => r,
            _ => return,
        }; // 变量 d
        ui.horizontal(|ui| {
            // 语句
            ui.label("标题:"); // 语句
            ui.add(egui::TextEdit::singleline(&mut d.title).desired_width(300.0)); // 语句
            if ui
                .button(
                    RichText::new("生成报表")
                        .color(pal.contrast_text(pal.accent))
                        .background_color(pal.accent),
                )
                .clicked()
            {
                go = true;
            } // 条件分支
            if ui
                .add_enabled(d.computed, egui::Button::new("导出 HTML"))
                .clicked()
            {
                export = true;
            } // 仅导出已生成结果
        }); // 语句
        ui.add(
            egui::TextEdit::multiline(&mut d.sql)
                .code_editor()
                .desired_rows(2)
                .desired_width(f32::INFINITY),
        ); // 语句
        if !d.status.is_empty() {
            ui.colored_label(pal.text_dim, &d.status);
        } // 条件分支
    }); // 语句
    if go {
        // 条件分支
        let sql = match &app.state.tabs[idx].kind {
            TabKind::Report(r) => r.sql.clone(),
            _ => return,
        }; // 变量 sql
        let res = if let Some(e) = app.engines.get(&conn_id) {
            e.query(&sql)
        } else {
            Default::default()
        }; // 只在点击时查询
        let status = match &res.error {
            // 生成状态
            Some(e) => format!("查询失败: {e}"), // 失败信息
            None if res.truncated => format!(
                "{} 行（已截断，仅显示前 {} 行）",
                res.rows.len(),
                res.rows.len()
            ), // 截断提示
            None => format!("{} 行", res.rows.len()), // 正常行数
        }; // match 结束
        if let TabKind::Report(r) = &mut app.state.tabs[idx].kind {
            // 写回缓存
            r.data = res; // 保存结果
            r.computed = true; // 标记已生成
            r.status = status.clone(); // 状态
        } // if 结束
        app.log(format!("报表已生成：{status}")); // 记录日志
    } // 块结束
    let (computed, title) = match &app.state.tabs[idx].kind {
        // 读取缓存，不再每帧查询
        TabKind::Report(r) => (r.computed, r.title.clone()), // 报表字段
        _ => return,                                         // 非报表
    }; // match 结束
    if computed {
        // 已生成
        if let TabKind::Report(r) = &app.state.tabs[idx].kind {
            render_report(ui, &pal, &r.data);
        } // 借用缓存结果，避免复制大量行
    } else {
        // 未生成
        ui.centered_and_justified(|ui| {
            // 空态
            ui.label(
                RichText::new("输入 SQL 后点击“生成报表”。结果会被缓存，不会每帧重复查询。")
                    .color(pal.text_dim),
            ); // 提示
        }); // 居中结束
    } // if 结束
    if export {
        // 条件分支
        if !computed {
            return;
        } // 未生成时不导出
        let path = app.services.default_export_dir()
            .join(format!("{}.html", sanitize(&title))); // 变量 path
        let write_result = match &app.state.tabs[idx].kind {
            // 只借用缓存数据
            TabKind::Report(r) => std::fs::write(&path, report_html(&title, &r.data)), // 写入 HTML
            _ => return,                                                               // 非报表
        }; // match 结束
        match write_result {
            // 写入
            Ok(_) => app.log(format!("报表已导出: {}", path.to_string_lossy())), // 成功
            Err(e) => app.log(format!("报表导出失败: {e}")),                     // 失败不谎报成功
        } // match 结束
    } // 块结束
} // 块结束

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect()
} // 函数 sanitize

fn render_report(
    ui: &mut egui::Ui,
    pal: &Palette,
    res: &QueryResult,
) {
    // 函数 render_report
    ui.separator(); // 语句
    egui::ScrollArea::both().max_height(420.0).show(ui, |ui| {
        render_result(ui, pal, res);
    }); // 调用 both
} // 块结束

fn report_html(title: &str, res: &QueryResult) -> String {
    // 函数 report_html
    let title = html_escape(title); // 防止标题注入 HTML/脚本
    let mut h = format!("<!doctype html><meta charset='utf-8'><title>{}</title><h2>{}</h2><table border=1 cellspacing=0 cellpadding=6><tr>", title, title); // 变量 h
    for c in &res.columns {
        h.push_str(&format!("<th>{}</th>", html_escape(c)));
    } // 列名转义
    h.push_str("</tr>"); // 语句
    for row in &res.rows {
        // 循环
        h.push_str("<tr>"); // 语句
        for v in row {
            h.push_str(&format!(
                "<td>{}</td>",
                html_escape(v.as_deref().unwrap_or(""))
            ));
        } // 单元格转义，防存储型 XSS
        h.push_str("</tr>"); // 语句
    } // 块结束
    h.push_str("</table>"); // 语句
    h // 语句
} // 块结束

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_report_escapes_title_and_cells() {
        let result = QueryResult {
            columns: vec!["<script>".into()],
            rows: vec![vec![Some("<img src=x onerror=alert(1)>".into())]],
            is_select: true,
            ..Default::default()
        };
        let html = report_html("<script>alert(1)</script>", &result);
        assert!(!html.contains("<script>"));
        assert!(!html.contains("<img src=x"));
        assert!(html.contains("&lt;script&gt;"));
        assert!(html.contains("&lt;img src=x onerror=alert(1)&gt;"));
    }
}
