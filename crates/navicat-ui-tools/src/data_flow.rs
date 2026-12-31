//! 数据流转工具模块：数据传输、导入导出、备份还原、数据/结构同步与数据泵。

use crate::{header, html_escape, tables_of};
use egui::RichText;
use navicat_domain::fs::same_path;
use navicat_domain::sql::{self, rename_create_table};
pub use navicat_domain::sql::import_json_text;
use navicat_domain::{Column, DbEngine, TabKind, UiDrawCtx};
use navicat_ui_kit::{card, Palette};

// ---------------- Transfer ----------------
pub(crate) fn transfer(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 transfer
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Transfer(t) => t.src_conn.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{21C4} 数据传输"); // 调用 header
    let conns: Vec<(String, String)> = app
        .state.store
        .connections
        .iter()
        .map(|c| (c.id.clone(), c.name.clone()))
        .collect(); // 变量 conns
    let tables = tables_of(app, &conn_id); // 变量 tables
                                           // reload columns when the source table changed
    let need_cols = matches!(&app.state.tabs[idx].kind, TabKind::Transfer(t) if t.cols.is_empty() && !t.table.is_empty()); // 变量 need_cols
    if need_cols {
        // 条件分支
        let tbl = match &app.state.tabs[idx].kind {
            TabKind::Transfer(t) => t.table.clone(),
            _ => String::new(),
        }; // 变量 tbl
        let cols: Vec<(String, bool)> = app
            .engines
            .get(&conn_id)
            .map(|e| {
                e.columns(&tbl)
                    .into_iter()
                    .map(|c| (c.name, true))
                    .collect()
            })
            .unwrap_or_default(); // 变量 cols
        if let TabKind::Transfer(t) = &mut app.state.tabs[idx].kind {
            t.cols = cols;
        } // 条件分支
    } // 块结束
    card(pal).show(ui, |ui| {
        // 调用 card
        let t = match &mut app.state.tabs[idx].kind {
            TabKind::Transfer(t) => t,
            _ => return,
        }; // 变量 t
        egui::Grid::new("trgrid")
            .num_columns(2)
            .spacing([10.0, 8.0])
            .show(ui, |ui| {
                // 调用 new
                ui.label("源表"); // 语句
                egui::ComboBox::from_id_source("trsrc")
                    .selected_text(if t.table.is_empty() {
                        "选择表".to_string()
                    } else {
                        t.table.clone()
                    }) // 调用 from_id_source
                    .show_ui(ui, |ui| {
                        for tb in &tables {
                            if ui.selectable_label(t.table == *tb, tb).clicked() {
                                t.table = tb.clone();
                                t.dst_table = tb.clone();
                                t.cols.clear();
                            }
                        }
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("目标连接"); // 语句
                egui::ComboBox::from_id_source("trdst")
                    .selected_text(
                        conns
                            .iter()
                            .find(|(id, _)| id == &t.dst_conn)
                            .map(|(_, n)| n.clone())
                            .unwrap_or("选择".into()),
                    ) // 调用 from_id_source
                    .show_ui(ui, |ui| {
                        for (id, name) in &conns {
                            if ui.selectable_label(&t.dst_conn == id, name).clicked() {
                                t.dst_conn = id.clone();
                            }
                        }
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("目标表名"); // 语句
                ui.add(egui::TextEdit::singleline(&mut t.dst_table).desired_width(240.0)); // 语句
                ui.end_row(); // 语句
                ui.label("过滤条件 (WHERE)"); // 语句
                ui.add(
                    egui::TextEdit::singleline(&mut t.where_clause)
                        .desired_width(300.0)
                        .hint_text("如 country = 'China'（可留空）"),
                ); // 语句
                ui.end_row(); // 语句
                ui.label("安全选项"); // 语句
                ui.checkbox(&mut t.overwrite, "允许删除并覆盖同名目标表（危险）"); // 默认拒绝覆盖
                ui.end_row(); // 语句
            }); // 语句
        ui.add_space(4.0); // 语句
        ui.label(RichText::new("字段映射（勾选要传输的列）").strong()); // 语句
        ui.horizontal_wrapped(|ui| {
            // 语句
            for (cname, sel) in t.cols.iter_mut() {
                // 循环
                ui.checkbox(sel, cname.as_str()); // 语句
            } // 块结束
        }); // 语句
        ui.add_space(8.0); // 语句
        if ui
            .button(
                RichText::new("开始传输")
                    .color(pal.contrast_text(pal.accent))
                    .background_color(pal.accent),
            )
            .clicked()
        {
            go = true;
        } // 条件分支
        if !t.status.is_empty() {
            ui.add_space(6.0);
            ui.colored_label(pal.success, &t.status);
        } // 条件分支
    }); // 语句
    if go {
        // 条件分支
        let (src, dst, table, dst_table, cols, whr, overwrite) = match &app.state.tabs[idx].kind {
            TabKind::Transfer(t) => (
                t.src_conn.clone(),
                t.dst_conn.clone(),
                t.table.clone(),
                t.dst_table.clone(),
                t.cols.clone(),
                t.where_clause.clone(),
                t.overwrite,
            ),
            _ => return,
        }; // 匹配分支
        app.ensure_engine(&dst); // 语句
        let selected: Vec<String> = cols
            .into_iter()
            .filter(|(_, s)| *s)
            .map(|(c, _)| c)
            .collect(); // 变量 selected
        let target_exists = app
            .engines
            .get(&dst)
            .map(|e| !e.columns(&dst_table).is_empty())
            .unwrap_or(false); // 目标是否已有同名表
        let res = if target_exists && !overwrite {
            // 默认阻止误删
            format!(
                "目标表 {} 已存在，已阻止覆盖；确认需要覆盖时请勾选“允许删除并覆盖同名目标表”",
                dst_table
            ) // 安全提示
        } else {
            // 明确允许覆盖
            do_transfer(
                app, &src, &dst, &table, &dst_table, &selected, &whr, overwrite,
            ) // 执行传输
        }; // if 结束
        if let TabKind::Transfer(t) = &mut app.state.tabs[idx].kind {
            t.status = res.clone();
        } // 条件分支
        app.log(res); // 语句
    } // 块结束
} // 块结束

fn do_transfer(
    app: &mut UiDrawCtx<'_>,
    src: &str,
    dst: &str,
    table: &str,
    dst_table: &str,
    selected: &[String],
    where_clause: &str,
    overwrite: bool,
) -> String {
    // 函数 do_transfer
    let dst_table = if dst_table.trim().is_empty() {
        table
    } else {
        dst_table
    }; // 变量 dst_table
    let (create_sql, columns, rows) = {
        // 调用 let
        let se = match app.engines.get(src) {
            Some(e) => e,
            None => return "源未连接".into(),
        }; // 变量 se
        let create_sql: String = se.object_sql("table", table).unwrap_or_default(); // 语句
        let all = se.columns(table); // 变量 all
        let columns: Vec<Column> = if selected.is_empty() {
            // 变量 columns
            all // 语句
        } else {
            // 语句
            all.into_iter()
                .filter(|c| selected.iter().any(|s| s == &c.name))
                .collect() // 语句
        }; // 块结束
        let whr = if where_clause.trim().is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", where_clause)
        }; // 变量 whr
        let colsel: Vec<String> = columns.iter().map(|c| sql::quote_ident(&c.name)).collect(); // 变量 colsel
        let q = se.query_all(&format!(
            "SELECT {} FROM {}{}",
            colsel.join(", "),
            sql::quote_ident(table),
            whr
        )); // 变量 q
        if let Some(err) = q.error {
            return format!("读取源表失败: {err}");
        } // 读取失败
        (create_sql, columns, q.rows) // 语句
    }; // 块结束
    let de = match app.engines.get(dst) {
        Some(e) => e,
        None => return "目标未连接".into(),
    }; // 变量 de
    if !overwrite && !de.columns(dst_table).is_empty() {
        // 防御性检查
        return "目标表已存在；未勾选覆盖选项".into(); // 阻止误删
    } // if 结束
    if let Err(e) = de.begin_immediate() {
        // 开启写事务
        return format!("无法开始事务: {e}"); // 返回错误
    } // if 结束
      // create table under the target name
    let create_sql = rename_create_table(&create_sql, dst_table); // 变量 create_sql
    let result = (|| -> anyhow::Result<usize> {
        // 事务内执行
        de.execute_ddl(&format!("DROP TABLE IF EXISTS {}", sql::quote_ident(dst_table)))?; // 删除目标
        if !create_sql.is_empty() {
            // 有源建表语句
            de.execute_ddl(&create_sql)?; // 创建目标表
        } // if 结束
        let colnames: Vec<String> = columns.iter().map(|c| c.name.clone()).collect(); // 变量 colnames
        let mut n = 0; // 变量 n
        for row in &rows {
            // 循环
            de.insert_row(dst_table, &colnames, row)?; // 失败则整体回滚
            n += 1; // 计数
        } // 块结束
        Ok(n) // 返回写入行数
    })(); // 执行
    match result {
        // 提交或回滚
        Ok(n) => {
            // 成功
            if let Err(e) = de.commit() {
                // 提交
                let _ = de.rollback(); // 尽力回滚
                return format!("提交失败，已回滚: {e}"); // 返回错误
            } // if 结束
            format!("传输完成: {} 行 · {} 列 -> {}", n, columns.len(), dst_table)
            // 成功消息
        } // 分支结束
        Err(e) => {
            // 任一步失败
            let _ = de.rollback(); // 撤销删除/建表/写入
            format!("传输失败，已回滚: {e}") // 返回错误
        } // 分支结束
    } // match 结束
} // 块结束



// ---------------- Export ----------------
pub(crate) fn export(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 export
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Export(e) => e.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2B06} 导出向导"); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    card(pal).show(ui, |ui| {
        // 调用 card
        let e = match &mut app.state.tabs[idx].kind {
            TabKind::Export(e) => e,
            _ => return,
        }; // 变量 e
        egui::Grid::new("exgrid")
            .num_columns(2)
            .spacing([10.0, 8.0])
            .show(ui, |ui| {
                // 调用 new
                ui.label("表"); // 语句
                egui::ComboBox::from_id_source("extable")
                    .selected_text(if e.table.is_empty() {
                        "选择表".to_string()
                    } else {
                        e.table.clone()
                    }) // 调用 from_id_source
                    .show_ui(ui, |ui| {
                        for t in &tables {
                            if ui.selectable_label(e.table == *t, t).clicked() {
                                e.table = t.clone();
                            }
                        }
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("格式"); // 语句
                egui::ComboBox::from_id_source("exfmt")
                    .selected_text(e.format.clone())
                    .show_ui(ui, |ui| {
                        // 调用 from_id_source
                        for f in ["CSV", "JSON", "SQL", "HTML"] {
                            if ui.selectable_label(e.format == f, f).clicked() {
                                e.format = f.to_string();
                            }
                        } // 循环
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("导出路径"); // 语句
                ui.add(egui::TextEdit::singleline(&mut e.path).desired_width(420.0)); // 语句
                ui.end_row(); // 语句
            }); // 语句
        ui.add_space(8.0); // 语句
        if ui
            .button(
                RichText::new("开始导出")
                    .color(pal.contrast_text(pal.accent))
                    .background_color(pal.accent),
            )
            .clicked()
        {
            go = true;
        } // 条件分支
        if !e.status.is_empty() {
            ui.add_space(6.0);
            ui.colored_label(pal.success, &e.status);
        } // 条件分支
    }); // 语句
    if go {
        // 条件分支
        let (table, fmt, path) = match &app.state.tabs[idx].kind {
            TabKind::Export(e) => (e.table.clone(), e.format.clone(), e.path.clone()),
            _ => return,
        }; // 匹配分支
        let status = do_export(app, &conn_id, &table, &fmt, &path); // 变量 status
        if let TabKind::Export(e) = &mut app.state.tabs[idx].kind {
            e.status = status.clone();
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
} // 块结束

fn do_export(app: &UiDrawCtx<'_>, conn_id: &str, table: &str, fmt: &str, path: &str) -> String {
    // 函数 do_export
    let e = match app.engines.get(conn_id) {
        Some(e) => e,
        None => return "未连接".into(),
    }; // 变量 e
    if table.is_empty() {
        return "请选择表".into();
    } // 条件分支
    if path.trim().is_empty() {
        return "导出路径不能为空".into();
    } // 条件分支
    if e.path() != ":memory:"
        && !e.path().is_empty()
        && same_path(
            std::path::Path::new(&e.path()),
            std::path::Path::new(path),
        )
    {
        // 防止覆盖当前数据库
        return "导出路径不能是当前数据库文件".into(); // 返回错误
    } // if 结束
    let r = e.query_all(&format!("SELECT * FROM {}", sql::quote_ident(table))); // 导出需要完整结果
    if let Some(err) = &r.error {
        return format!("读取失败: {err}");
    } // 查询失败时不覆盖输出文件
    let content = match fmt {
        // 变量 content
        "JSON" => {
            // 匹配分支
            let arr: Vec<serde_json::Value> = r
                .rows
                .iter()
                .map(|row| {
                    // 变量 arr
                    let mut o = serde_json::Map::new(); // 变量 o
                    for (i, c) in r.columns.iter().enumerate() {
                        o.insert(c.clone(), opt_json(row.get(i).cloned().flatten()));
                    } // 循环
                    serde_json::Value::Object(o) // 调用 Object
                })
                .collect(); // 语句
            serde_json::to_string_pretty(&arr).unwrap_or_default() // 调用 to_string_pretty
        } // 块结束
        "SQL" => {
            // 匹配分支
            let create: String = e.object_sql("table", table).unwrap_or_default(); // 变量 create
            let mut s = format!("{}\n\n", create); // 变量 s
            for row in &r.rows {
                // 循环
                let vals: Vec<String> = row
                    .iter()
                    .map(|v| match v {
                        Some(s) => format!("'{}'", s.replace('\'', "''")),
                        None => "NULL".into(),
                    })
                    .collect(); // 变量 vals
                s.push_str(&format!(
                    "INSERT INTO {} VALUES ({});\n",
                    sql::quote_ident(table),
                    vals.join(", ")
                )); // 语句
            } // 块结束
            s // 语句
        } // 块结束
        "HTML" => {
            // 匹配分支
            let mut s = String::new(); // 变量 s
            s.push_str("<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\"><title>"); // 语句
            s.push_str(&html_escape(table)); // 语句
            s.push_str("</title><style>body{font-family:Segoe UI,Arial,sans-serif;margin:24px;}table{border-collapse:collapse;}th,td{border:1px solid #ccc;padding:6px 10px;font-size:13px;}th{background:#2e86c1;color:#fff;}tr:nth-child(even){background:#f4f6f8;}</style></head><body>"); // 语句
            s.push_str(&format!("<h2>{}</h2>", html_escape(table))); // 语句
            s.push_str("<table><thead><tr>"); // 语句
            for c in &r.columns {
                s.push_str(&format!("<th>{}</th>", html_escape(c)));
            } // 循环
            s.push_str("</tr></thead><tbody>"); // 语句
            for row in &r.rows {
                // 循环
                s.push_str("<tr>"); // 语句
                for v in row {
                    s.push_str(&format!(
                        "<td>{}</td>",
                        html_escape(v.as_deref().unwrap_or(""))
                    ));
                } // 循环
                s.push_str("</tr>"); // 语句
            } // 块结束
            s.push_str("</tbody></table></body></html>"); // 语句
            s // 语句
        } // 块结束
        _ => {
            // 匹配分支
            let mut s = String::new(); // 变量 s
                                       // UTF-8 BOM so Excel opens Chinese text correctly
            s.push('\u{FEFF}'); // 语句
            s.push_str(
                &r.columns
                    .iter()
                    .map(|c| csv_escape(c))
                    .collect::<Vec<_>>()
                    .join(","),
            ); // 语句
            s.push('\n'); // 语句
            for row in &r.rows {
                // 循环
                let line: Vec<String> = row
                    .iter()
                    .map(|v| csv_escape(&v.clone().unwrap_or_default()))
                    .collect(); // 变量 line
                s.push_str(&line.join(",")); // 语句
                s.push('\n'); // 语句
            } // 块结束
            s // 语句
        } // 块结束
    }; // 块结束
    match std::fs::write(path, content) {
        // 分支匹配
        Ok(_) => format!("已导出 {} 行 -> {}", r.rows.len(), path), // 匹配分支
        Err(e) => format!("写入失败: {e}"),                         // 匹配分支
    } // 块结束
} // 块结束

fn csv_escape(s: &str) -> String {
    // 函数 csv_escape
    let neutralized = csv_neutralize_formula(s); // 防止 Excel/WPS 公式注入
    if neutralized.contains(',')
        || neutralized.contains('"')
        || neutralized.contains('\n')
        || neutralized.contains('\r')
    {
        // 条件分支
        format!("\"{}\"", neutralized.replace('"', "\"\"")) // 语句
    } else {
        neutralized
    } // 语句
} // 块结束
fn csv_neutralize_formula(s: &str) -> String {
    // 中和电子表格公式前缀
    let trimmed = s.trim_start_matches([' ', '\t']); // 允许前导空白后的危险字符
    let first = trimmed.chars().next(); // 首个有效字符
    let dangerous = matches!(first, Some('=' | '+' | '@' | '\t' | '\r')) // 常见公式前缀
        || (first == Some('-') && s.parse::<f64>().is_err()); // 负号不是普通数字
    if dangerous {
        // 需要按文本处理
        format!("'{s}") // 前导单引号让 Excel/WPS 按文本显示
    } else {
        // 普通值
        s.to_string() // 原样返回
    } // if 结束
} // 块结束

fn opt_json(v: Option<String>) -> serde_json::Value {
    // 函数 opt_json
    match v {
        // 分支匹配
        Some(s) => {
            // 匹配分支
            if let Ok(i) = s.parse::<i64>() {
                serde_json::Value::from(i)
            }
            // 条件分支
            else if let Ok(f) = s.parse::<f64>() {
                serde_json::Value::from(f)
            }
            // 条件分支
            else {
                serde_json::Value::from(s)
            } // 否则分支
        } // 块结束
        None => serde_json::Value::Null, // 匹配分支
    } // 块结束
} // 块结束


// ---------------- Import ----------------
pub(crate) fn import(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 import
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Import(i) => i.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2B07} 导入向导"); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    card(pal).show(ui, |ui| {
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind {
            TabKind::Import(i) => i,
            _ => return,
        }; // 变量 d
        egui::Grid::new("imgrid")
            .num_columns(2)
            .spacing([10.0, 8.0])
            .show(ui, |ui| {
                // 调用 new
                ui.label("目标表"); // 语句
                egui::ComboBox::from_id_source("imtable")
                    .selected_text(if d.table.is_empty() {
                        "选择表(需已存在)".to_string()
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
                ui.end_row(); // 语句
                ui.label("格式"); // 语句
                egui::ComboBox::from_id_source("imfmt")
                    .selected_text(d.format.clone())
                    .show_ui(ui, |ui| {
                        // 调用 from_id_source
                        for f in ["CSV", "JSON", "SQL"] {
                            if ui.selectable_label(d.format == f, f).clicked() {
                                d.format = f.to_string();
                            }
                        } // 循环
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("文件路径"); // 语句
                ui.add(
                    egui::TextEdit::singleline(&mut d.path)
                        .desired_width(420.0)
                        .hint_text("文件路径：CSV 首行为列名；JSON 为对象数组；SQL 为可执行脚本"),
                ); // 语句
                ui.end_row(); // 语句
            }); // 语句
        ui.add_space(8.0); // 语句
        if ui
            .button(
                RichText::new("开始导入")
                    .color(pal.contrast_text(pal.accent))
                    .background_color(pal.accent),
            )
            .clicked()
        {
            go = true;
        } // 条件分支
        if !d.status.is_empty() {
            ui.add_space(6.0);
            ui.colored_label(pal.success, &d.status);
        } // 条件分支
    }); // 语句
    if go {
        // 条件分支
        let (table, path, fmt) = match &app.state.tabs[idx].kind {
            TabKind::Import(i) => (i.table.clone(), i.path.clone(), i.format.clone()),
            _ => return,
        }; // 匹配分支
        let status = do_import(app, &conn_id, &table, &path, &fmt); // 变量 status
        if let TabKind::Import(i) = &mut app.state.tabs[idx].kind {
            i.status = status.clone();
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
} // 块结束

fn do_import(app: &UiDrawCtx<'_>, conn_id: &str, table: &str, path: &str, fmt: &str) -> String {
    // 函数 do_import
    const MAX_IMPORT_BYTES: u64 = 128 * 1024 * 1024; // 限制单次导入文件大小，避免老设备内存耗尽
    let e = match app.engines.get(conn_id) {
        Some(e) => e,
        None => return "未连接".into(),
    }; // 变量 e
    match std::fs::metadata(path) {
        // 读取文件元数据
        Ok(meta) if meta.len() > MAX_IMPORT_BYTES => {
            return format!(
                "文件过大（{} MiB），单次导入上限为 128 MiB",
                meta.len() / 1024 / 1024
            )
        } // 拒绝超大文件
        Err(err) => return format!("读取失败: {err}"), // 文件不可读
        _ => {}                                        // 大小合法
    } // match 结束
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(err) => return format!("读取失败: {err}"),
    }; // 变量 content
    match fmt {
        // 分支匹配
        "SQL" => {
            // 匹配分支
            let results = e.run_script_atomic(&content); // 整段脚本失败时整体回滚
            let errs = results.iter().filter(|r| r.error.is_some()).count(); // 变量 errs
            if let Some(first) = results.iter().find(|r| r.error.is_some()) {
                // 条件分支
                return format!(
                    "SQL 导入失败，已回滚：{} 条语句，{} 条出错：{}",
                    results.len(),
                    errs,
                    first.error.clone().unwrap_or_default()
                ); // 返回
            } // 块结束
            format!("SQL 导入完成: {} 条语句", results.len()) // 语句
        } // 块结束
        "JSON" => {
            // 匹配分支
            if table.is_empty() {
                return "请选择目标表".into();
            } // 条件分支
            match import_json_text(e.as_ref(), table, &content) {
                // 分支匹配
                Ok(n) => format!("JSON 导入完成: {} 行 -> {}", n, table), // 匹配分支
                Err(err) => err,                                          // 匹配分支
            } // 块结束
        } // 块结束
        _ => {
            // 匹配分支
            if table.is_empty() {
                return "请选择目标表".into();
            } // 条件分支
            let mut rdr = csv::ReaderBuilder::new()
                .has_headers(true)
                .flexible(true)
                .from_reader(content.as_bytes()); // 使用标准 CSV 解析器
            let header: Vec<String> = match rdr.headers() {
                // 读取表头
                Ok(h) => h
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        // 处理 BOM 与空白
                        let s = if i == 0 {
                            s.trim_start_matches('\u{FEFF}')
                        } else {
                            s
                        }; // 首列去 BOM
                        s.trim().to_string() // 去空白
                    })
                    .collect(), // 收集表头
                Err(err) => return format!("CSV 表头解析失败: {err}"), // 错误
            }; // match 结束
            if header.is_empty() || header.iter().all(|h| h.is_empty()) {
                return "空文件或表头为空".into();
            } // 空文件
            if let Err(err) = e.begin_immediate() {
                return format!("无法开始事务: {err}");
            } // 批量导入事务
            let mut n = 0; // 变量 n
            for (line_no, record) in rdr.records().enumerate() {
                // 逐条解析（支持引号内换行）
                let record = match record {
                    // 解析结果
                    Ok(r) => r, // 成功
                    Err(err) => {
                        // 失败
                        let _ = e.rollback(); // 回滚已导入行
                        return format!("CSV 第 {} 行解析失败: {err}", line_no + 2);
                        // 返回行号
                    } // 分支结束
                }; // match 结束
                if record.iter().all(|v| v.is_empty()) {
                    continue;
                } // 跳过空行
                let vals: Vec<Option<String>> = header
                    .iter()
                    .enumerate()
                    .map(|(i, _)| {
                        // 按表头对齐
                        record
                            .get(i)
                            .map(|v| v.to_string())
                            .filter(|v| !v.is_empty()) // 空字符串按 NULL
                    })
                    .collect(); // 收集值
                if let Err(err) = e.insert_row(table, &header, &vals) {
                    // 写入
                    let _ = e.rollback(); // 整批回滚
                    return format!("CSV 第 {} 行导入失败: {err}", line_no + 2); // 返回错误
                } // if 结束
                n += 1; // 计数
            } // 块结束
            if let Err(err) = e.commit() {
                // 提交
                let _ = e.rollback(); // 尽力回滚
                return format!("CSV 导入提交失败，已回滚: {err}"); // 返回错误
            } // if 结束
            format!("导入完成: {} 行 -> {}", n, table) // 语句
        } // 块结束
    } // 块结束
} // 块结束

// ---------------- Backup ----------------
pub(crate) fn backup(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 backup
    let mut do_backup = false; // 变量 do_backup
    let mut do_restore = false; // 变量 do_restore
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Backup(b) => b.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F4BE} 备份 / 还原"); // 调用 header
    let dbfile = app
        .conn(&conn_id)
        .map(|c| c.sqlite_path.clone())
        .unwrap_or_default(); // 变量 dbfile
    card(pal).show(ui, |ui| {
        // 调用 card
        let b = match &mut app.state.tabs[idx].kind {
            TabKind::Backup(b) => b,
            _ => return,
        }; // 变量 b
        ui.label(format!(
            "数据库文件: {}",
            if dbfile.is_empty() {
                "内存库（示例，支持 VACUUM INTO 备份）"
            } else {
                &dbfile
            }
        )); // 语句
        ui.add_space(6.0); // 语句
        ui.horizontal(|ui| {
            // 语句
            ui.label("备份/还原路径:"); // 语句
            ui.add(egui::TextEdit::singleline(&mut b.path).desired_width(420.0));
            // 语句
        }); // 语句
        ui.add_space(8.0); // 语句
        ui.horizontal(|ui| {
            // 语句
            if ui
                .button(
                    RichText::new("备份到文件")
                        .color(pal.contrast_text(pal.accent))
                        .background_color(pal.accent),
                )
                .clicked()
            {
                do_backup = true;
            } // 条件分支
            if ui.button("从文件还原").clicked() {
                do_restore = true;
            } // 条件分支
        }); // 语句
        if !b.status.is_empty() {
            ui.add_space(6.0);
            ui.colored_label(pal.success, &b.status);
        } // 条件分支
    }); // 语句
    let path = match &app.state.tabs[idx].kind {
        TabKind::Backup(b) => b.path.clone(),
        _ => return,
    }; // 变量 path
    if do_backup {
        // 条件分支
        // Works for both file and in-memory databases via VACUUM INTO (consistent snapshot).
        let status = if let Some(e) = app.engines.get(&conn_id) {
            // 变量 status
            match e.vacuum_into(&path) {
                Ok(_) => format!("已备份 -> {path}"),
                Err(err) => format!("备份失败: {err}"),
            } // 分支匹配
        } else {
            "未连接".into()
        }; // 语句
        if let TabKind::Backup(b) = &mut app.state.tabs[idx].kind {
            b.status = status.clone();
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
    if do_restore {
        // 条件分支
        let status = if dbfile.is_empty() {
            // 内存库
            restore_into_memory(app, &conn_id, &path) // 使用 SQLite 在线备份 API
        } else {
            // 文件库
            restore_file_db(app, &conn_id, &dbfile, &path) // 校验后原子替换
        }; // 块结束
        if let TabKind::Backup(b) = &mut app.state.tabs[idx].kind {
            b.status = status.clone();
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
} // 块结束

fn restore_into_memory(app: &mut UiDrawCtx<'_>, conn_id: &str, path: &str) -> String {
    if !app.engines.contains_key(conn_id) {
        return "未连接".into();
    }
    match app.services.restore_into_memory(path) {
        Ok(restored) => {
            app.engines.insert(conn_id.to_string(), restored);
            format!("已从 {} 还原（内存库，SQLite 在线备份）", path)
        }
        Err(msg) => msg,
    }
}

fn restore_file_db(app: &mut UiDrawCtx<'_>, conn_id: &str, dbfile: &str, backup_path: &str) -> String {
    // 校验并安全还原文件库
    let src = std::path::Path::new(backup_path); // 备份源
    let dst = std::path::Path::new(dbfile); // 当前数据库
    if !src.is_file() {
        return format!("备份文件不存在: {backup_path}");
    } // 检查存在
    if same_path(src, dst) {
        // 同路径会截断数据库
        return "备份路径与当前数据库是同一个文件，已拒绝还原".into(); // 阻止自覆盖
    } // if 结束
    let check = match app.services.open_read_only_engine(backup_path) {
        // 只读校验备份，不修改源文件
        Ok(c) => c,                                                          // 成功
        Err(err) => return format!("备份文件不是有效 SQLite 数据库: {err}"), // 失败
    }; // match 结束
    if !check.integrity_check().to_lowercase().contains("ok") {
        // 完整性检查
        return "备份完整性检查失败，未执行还原".into(); // 中止
    } // if 结束
    drop(check); // 关闭校验连接
    let safety = format!("{dbfile}.before-restore"); // 当前库安全快照
    if let Some(e) = app.engines.get(conn_id) {
        // 当前引擎
        e.wal_checkpoint_truncate(); // 尽力把 WAL 合并回主库
        if let Err(err) = e.vacuum_into(&safety) {
            // 先备份当前库
            return format!("还原前备份失败，已中止: {err}"); // 不冒险
        } // if 结束
    } // if 结束
    app.engines.remove(conn_id); // 关闭当前连接
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0); // 唯一后缀
    let mut sidecars = match move_database_sidecars(dst, &stamp) {
        // 移走旧 WAL/SHM/journal
        Ok(v) => v, // 成功
        Err(err) => {
            // 失败
            app.ensure_engine(conn_id); // 恢复连接
            return format!("无法隔离旧数据库日志，已中止还原: {err}"); // 返回错误
        } // 分支结束
    }; // match 结束
    let tmp = dst.with_file_name(format!(
        ".{}.restore-{stamp}",
        dst.file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("navicat-rs.sqlite")
    )); // 临时文件
    let result = (|| -> Result<(), String> {
        // 复制并原子替换
        std::fs::copy(src, &tmp).map_err(|e| e.to_string())?; // 复制到临时文件
        let f = std::fs::OpenOptions::new()
            .write(true)
            .open(&tmp)
            .map_err(|e| e.to_string())?; // 打开临时文件
        f.sync_all().map_err(|e| e.to_string())?; // 落盘
        drop(f); // 关闭
        let tmp_text = tmp.to_string_lossy().to_string(); // 临时文件路径
        let verify = app.services.open_read_only_engine(&tmp_text)
            .map_err(|e| e.to_string())?; // 只读校验临时副本
        if !verify.integrity_check().to_lowercase().contains("ok") {
            return Err("临时副本完整性检查失败".into());
        } // 校验
        drop(verify); // 关闭
        app.services.replace_file(&tmp, dst).map_err(|e| e.to_string())?; // 原子替换
        app.services.restrict_file_permissions(dst); // 数据库文件仅当前用户可读写
        Ok(()) // 成功
    })(); // 执行
    if let Err(err) = result {
        // 失败
        let _ = std::fs::remove_file(&tmp); // 清理临时文件
        restore_database_sidecars(&sidecars); // 放回旧的伴随文件
        app.ensure_engine(conn_id); // 重新打开原库
        return format!("还原失败，原数据库保持不变: {err}"); // 返回错误
    } // if 结束
    for (_, moved) in sidecars.drain(..) {
        let _ = std::fs::remove_file(moved);
    } // 新库已落地，旧伴随文件只保留安全快照中的内容
    if !app.ensure_engine(conn_id) {
        // 新库无法打开
        app.engines.remove(conn_id); // 清理
        let recover = (|| -> Result<(), String> {
            // 从安全快照恢复
            let tmp2 = dst.with_file_name(format!(
                ".{}.recover-{stamp}",
                dst.file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("navicat-rs.sqlite")
            )); // 恢复临时文件
            std::fs::copy(&safety, &tmp2).map_err(|e| e.to_string())?; // 复制安全快照
            app.services.replace_file(&tmp2, dst).map_err(|e| e.to_string())?; // 替换
            app.services.restrict_file_permissions(dst); // 收紧权限
            Ok(()) // 成功
        })(); // 执行
        let _ = app.ensure_engine(conn_id); // 再打开
        return match recover {
            // 返回恢复结果
            Ok(_) => "还原后的数据库无法打开，已自动恢复还原前快照".into(), // 恢复成功
            Err(err) => format!("还原后的数据库无法打开，自动恢复也失败: {err}；快照位于 {safety}"), // 恢复失败
        }; // match 结束
    } // if 结束
    format!("已从 {} 还原；还原前快照: {}", backup_path, safety) // 成功消息
} // 函数结束

fn move_database_sidecars(
    dst: &std::path::Path,
    stamp: &u128,
) -> Result<Vec<(std::path::PathBuf, std::path::PathBuf)>, String> {
    // 隔离 SQLite 伴随文件
    let parent = dst.parent().unwrap_or_else(|| std::path::Path::new(".")); // 目标目录
    let base = dst
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("navicat-rs.sqlite"); // 目标文件名
    let mut moved = Vec::new(); // 已移动文件
    for (index, suffix) in ["-wal", "-shm", "-journal"].iter().enumerate() {
        // SQLite 可能生成的副作用文件
        let sidecar = std::path::PathBuf::from(format!("{}{suffix}", dst.to_string_lossy())); // 原路径
        if !sidecar.is_file() {
            continue;
        } // 不存在则跳过
        let backup = parent.join(format!(".{base}.sidecar-{stamp}-{index}")); // 唯一备份路径
        if let Err(err) = std::fs::rename(&sidecar, &backup) {
            // 移走旧文件
            restore_database_sidecars(&moved); // 恢复已移动文件
            return Err(format!("{}: {err}", sidecar.display())); // 返回错误
        } // if 结束
        moved.push((sidecar, backup)); // 记录移动
    } // for 结束
    Ok(moved) // 返回移动集合
} // 函数结束

fn restore_database_sidecars(moved: &[(std::path::PathBuf, std::path::PathBuf)]) {
    // 还原伴随文件
    for (original, backup) in moved.iter().rev() {
        // 逆序恢复
        let _ = std::fs::rename(backup, original); // 尽力放回
    } // for 结束
} // 函数结束


// ---------------- Data / Structure Synchronization ----------------
pub(crate) fn sync(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 sync
    let mut analyze = false; // 变量 analyze
    let mut run = false; // 变量 run
    let src = match &app.state.tabs[idx].kind {
        TabKind::Sync(s) => s.src_conn.clone(),
        _ => return,
    }; // 变量 src
    header(app, pal, ui, &src, "\u{21CB} 同步（数据 / 结构）"); // 调用 header
    let conns: Vec<(String, String)> = app
        .state.store
        .connections
        .iter()
        .map(|c| (c.id.clone(), c.name.clone()))
        .collect(); // 变量 conns
    let tables = tables_of(app, &src); // 变量 tables
    let src_name = conns
        .iter()
        .find(|(id, _)| id == &src)
        .map(|(_, n)| n.clone())
        .unwrap_or_default(); // 变量 src_name
    card(pal).show(ui, |ui| {
        // 调用 card
        let s = match &mut app.state.tabs[idx].kind {
            TabKind::Sync(s) => s,
            _ => return,
        }; // 变量 s
        egui::Grid::new("sygrid")
            .num_columns(2)
            .spacing([10.0, 8.0])
            .show(ui, |ui| {
                // 调用 new
                ui.label("源连接"); // 语句
                ui.label(&src_name); // 语句
                ui.end_row(); // 语句
                ui.label("目标连接"); // 语句
                egui::ComboBox::from_id_source("sydst")
                    .selected_text(
                        conns
                            .iter()
                            .find(|(id, _)| id == &s.dst_conn)
                            .map(|(_, n)| n.clone())
                            .unwrap_or("选择".into()),
                    ) // 调用 from_id_source
                    .show_ui(ui, |ui| {
                        for (id, name) in &conns {
                            if ui.selectable_label(&s.dst_conn == id, name).clicked() {
                                s.dst_conn = id.clone();
                            }
                        }
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("表"); // 语句
                egui::ComboBox::from_id_source("sytable")
                    .selected_text(if s.table.is_empty() {
                        "选择表".to_string()
                    } else {
                        s.table.clone()
                    }) // 调用 from_id_source
                    .show_ui(ui, |ui| {
                        for t in &tables {
                            if ui.selectable_label(s.table == *t, t).clicked() {
                                s.table = t.clone();
                            }
                        }
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("模式"); // 语句
                egui::ComboBox::from_id_source("symode")
                    .selected_text(s.mode.clone()) // 调用 from_id_source
                    .show_ui(ui, |ui| {
                        for m in ["数据同步", "结构同步"] {
                            if ui.selectable_label(s.mode == m, m).clicked() {
                                s.mode = m.to_string();
                            }
                        }
                    }); // 语句
                ui.end_row(); // 语句
            }); // 语句
        ui.add_space(8.0); // 语句
        ui.horizontal(|ui| {
            // 语句
            if ui.button("分析差异").clicked() {
                analyze = true;
            } // 条件分支
            if ui
                .button(
                    RichText::new("执行同步")
                        .color(pal.contrast_text(pal.accent))
                        .background_color(pal.accent),
                )
                .clicked()
            {
                run = true;
            } // 条件分支
        }); // 语句
        if !s.status.is_empty() {
            ui.add_space(6.0);
            ui.colored_label(pal.success, &s.status);
        } // 条件分支
        if !s.diff.is_empty() {
            // 条件分支
            ui.add_space(8.0); // 语句
            ui.label(RichText::new("差异清单").strong()); // 语句
            egui::ScrollArea::vertical()
                .max_height(200.0)
                .show(ui, |ui| {
                    // 调用 vertical
                    for d in &s.diff {
                        ui.label(RichText::new(format!("\u{2022} {}", d)).size(12.0));
                    } // 循环
                }); // 语句
        } // 块结束
    }); // 语句
    if analyze {
        // 条件分支
        let (dst, table, mode) = match &app.state.tabs[idx].kind {
            TabKind::Sync(s) => (s.dst_conn.clone(), s.table.clone(), s.mode.clone()),
            _ => return,
        }; // 匹配分支
        let (status, diff) = analyze_sync(app, &src, &dst, &table, &mode); // 调用 let
        if let TabKind::Sync(s) = &mut app.state.tabs[idx].kind {
            s.status = status;
            s.diff = diff;
        } // 条件分支
    } // 块结束
    if run {
        // 条件分支
        let (dst, table, mode) = match &app.state.tabs[idx].kind {
            TabKind::Sync(s) => (s.dst_conn.clone(), s.table.clone(), s.mode.clone()),
            _ => return,
        }; // 匹配分支
        app.ensure_engine(&dst); // 语句
        let (status, diff) = do_sync(app, &src, &dst, &table, &mode); // 调用 let
        if let TabKind::Sync(s) = &mut app.state.tabs[idx].kind {
            s.status = status.clone();
            if !diff.is_empty() {
                s.diff = diff;
            }
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
} // 块结束

fn table_create_sql(e: &dyn DbEngine, table: &str) -> String {
    e.object_sql("table", table).unwrap_or_default()
}

fn analyze_sync(
    app: &UiDrawCtx<'_>,
    src: &str,
    dst: &str,
    table: &str,
    mode: &str,
) -> (String, Vec<String>) {
    // 函数 analyze_sync
    if table.is_empty() {
        return ("请选择表".into(), Vec::new());
    } // 条件分支
    let se = match app.engines.get(src) {
        Some(e) => e,
        None => return ("源未连接".into(), Vec::new()),
    }; // 变量 se
    let de = match app.engines.get(dst) {
        Some(e) => e,
        None => return ("目标未连接".into(), Vec::new()),
    }; // 变量 de
    let mut diff = Vec::new(); // 变量 diff
    if mode == "结构同步" {
        // 条件分支
        let sc = se.columns(table); // 变量 sc
        let dc = de.columns(table); // 变量 dc
        if dc.is_empty() {
            // 条件分支
            diff.push(format!("目标缺少表 {}，将按源结构创建", table)); // 语句
        } else {
            // 语句
            for c in &sc {
                if !dc.iter().any(|d| d.name == c.name) {
                    diff.push(format!("目标缺少列: {} {}", c.name, c.decl_type));
                }
            } // 循环
            for d in &dc {
                if !sc.iter().any(|c| c.name == d.name) {
                    diff.push(format!(
                        "目标多出列: {} {}（不会删除）",
                        d.name, d.decl_type
                    ));
                }
            } // 循环
        } // 块结束
    } else {
        // 语句
        let sn = se.count(table); // 变量 sn
        let dn = if de.columns(table).is_empty() {
            0
        } else {
            de.count(table)
        }; // 变量 dn
        diff.push(format!("源 {} 行 / 目标 {} 行", sn, dn)); // 语句
    } // 块结束
    if diff.is_empty() {
        diff.push("无差异".into());
    } // 条件分支
    (format!("分析完成：{} 项", diff.len()), diff) // 语句
} // 块结束

fn do_sync(
    app: &mut UiDrawCtx<'_>,
    src: &str,
    dst: &str,
    table: &str,
    mode: &str,
) -> (String, Vec<String>) {
    // 函数 do_sync
    if table.is_empty() {
        return ("请选择表".into(), Vec::new());
    } // 条件分支
    let (create_sql, src_cols, src_rows) = {
        // 调用 let
        let se = match app.engines.get(src) {
            Some(e) => e,
            None => return ("源未连接".into(), Vec::new()),
        }; // 变量 se
        let q = se.query_all(&format!("SELECT * FROM {}", sql::quote_ident(table))); // 同步需要完整结果
        if let Some(err) = q.error {
            return (format!("读取源表失败: {err}"), Vec::new());
        } // 读取失败
        (table_create_sql(se.as_ref(), table), se.columns(table), q.rows) // 返回源结构与数据
    }; // 块结束
    let de = match app.engines.get(dst) {
        Some(e) => e,
        None => return ("目标未连接".into(), Vec::new()),
    }; // 变量 de
    let dst_exists = !de.columns(table).is_empty(); // 变量 dst_exists
    let mut diff = Vec::new(); // 变量 diff
    if let Err(e) = de.begin_immediate() {
        return (format!("无法开始事务: {e}"), diff);
    } // 开始写入事务
    let result = (|| -> anyhow::Result<(String, Vec<String>)> {
        // 事务内完成全部结构或数据变更
        if !dst_exists {
            // 目标表不存在
            if create_sql.is_empty() {
                anyhow::bail!("无法读取源建表语句");
            } // 缺少建表语句
            de.execute_ddl(&create_sql)?; // 创建目标表
            diff.push(format!("已在目标创建表 {}", table)); // 记录
        } // if 结束
        if mode == "结构同步" {
            // 仅同步结构
            let old = de.columns(table); // 目标现有列
            let mut added = 0; // 新增列数
            for c in &src_cols {
                // 遍历源列
                if !old.iter().any(|o| o.name == c.name) {
                    // 目标缺少该列
                    let mut d = format!(
                        "ALTER TABLE {} ADD COLUMN {} {}",
                        sql::quote_ident(table),
                        sql::quote_ident(&c.name),
                        if c.decl_type.is_empty() {
                            "TEXT"
                        } else {
                            &c.decl_type
                        }
                    ); // 构造 ALTER
                    if let Some(def) = &c.default {
                        if !def.is_empty() {
                            d.push_str(&format!(" DEFAULT {}", def));
                        }
                    } // 默认值
                    de.execute_ddl(&d)?; // 失败则回滚全部结构变更
                    added += 1; // 计数
                    diff.push(format!("新增列: {} {}", c.name, c.decl_type)); // 记录
                } // if 结束
            } // for 结束
            return Ok((
                format!("结构同步完成：新增 {} 列", added),
                std::mem::take(&mut diff),
            )); // 返回结构同步结果
        } // if 结束
        let names: Vec<String> = src_cols.iter().map(|c| c.name.clone()).collect(); // 列名
        let mut n = 0; // 写入行数
        for row in &src_rows {
            // 遍历源行
            de.insert_or_replace_row(table, &names, row)?; // 失败则整体回滚
            n += 1; // 计数
        } // for 结束
        diff.push(format!("已写入 {} 行", n)); // 记录
        Ok((
            format!("数据同步完成：{} 行 -> {}", n, table),
            std::mem::take(&mut diff),
        )) // 返回数据同步结果
    })(); // 执行
    match result {
        // 提交或回滚
        Ok((message, changes)) => {
            // 成功
            if let Err(e) = de.commit() {
                // 提交
                let _ = de.rollback(); // 尽力回滚
                return (format!("数据同步提交失败，已回滚: {e}"), changes); // 返回错误
            } // if 结束
            (message, changes) // 返回结果
        } // 分支结束
        Err(e) => {
            // 失败
            let _ = de.rollback(); // 回滚所有变更
            (format!("数据同步失败，已回滚: {e}"), diff) // 返回错误
        } // 分支结束
    } // match 结束
} // 块结束


// ---------------- Data Pump (SQL dump / load) ----------------
pub(crate) fn pump(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 pump
    let mut dump = false; // 变量 dump
    let mut load = false; // 变量 load
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Pump(p) => p.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{21E3} 数据泵（SQL 导出 / 执行）"); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    card(pal).show(ui, |ui| {
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind {
            TabKind::Pump(p) => p,
            _ => return,
        }; // 变量 d
        egui::Grid::new("pumpgrid")
            .num_columns(2)
            .spacing([10.0, 8.0])
            .show(ui, |ui| {
                // 调用 new
                ui.label("范围"); // 语句
                egui::ComboBox::from_id_source("pumptable")
                    .selected_text(if d.table.is_empty() {
                        "整个数据库".to_string()
                    } else {
                        d.table.clone()
                    }) // 调用 from_id_source
                    .show_ui(ui, |ui| {
                        // 语句
                        if ui
                            .selectable_label(d.table.is_empty(), "整个数据库")
                            .clicked()
                        {
                            d.table.clear();
                        } // 条件分支
                        for t in &tables {
                            if ui.selectable_label(d.table == *t, t).clicked() {
                                d.table = t.clone();
                            }
                        } // 循环
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("SQL 文件"); // 语句
                ui.add(egui::TextEdit::singleline(&mut d.path).desired_width(420.0)); // 语句
                ui.end_row(); // 语句
            }); // 语句
        ui.add_space(8.0); // 语句
        ui.horizontal(|ui| {
            // 语句
            if ui
                .button(
                    RichText::new("导出 SQL 脚本")
                        .color(pal.contrast_text(pal.accent))
                        .background_color(pal.accent),
                )
                .clicked()
            {
                dump = true;
            } // 条件分支
            if ui.button("执行 SQL 脚本").clicked() {
                load = true;
            } // 条件分支
        }); // 语句
        if !d.status.is_empty() {
            ui.add_space(6.0);
            ui.colored_label(pal.success, &d.status);
        } // 条件分支
    }); // 语句
    if dump {
        // 条件分支
        let (table, path) = match &app.state.tabs[idx].kind {
            TabKind::Pump(p) => (p.table.clone(), p.path.clone()),
            _ => return,
        }; // 匹配分支
        let msg = if let Some(e) = app.engines.get(&conn_id) {
            // 变量 msg
            let script = e.dump_sql(if table.is_empty() {
                None
            } else {
                Some(table.as_str())
            }); // 变量 script
            match std::fs::write(&path, script) {
                Ok(_) => format!("已导出 SQL: {path}"),
                Err(err) => format!("写入失败: {err}"),
            } // 分支匹配
        } else {
            "未连接".into()
        }; // 语句
        if let TabKind::Pump(p) = &mut app.state.tabs[idx].kind {
            p.status = msg.clone();
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
    if load {
        // 条件分支
        let path = match &app.state.tabs[idx].kind {
            TabKind::Pump(p) => p.path.clone(),
            _ => return,
        }; // 变量 path
        let msg = if let Some(e) = app.engines.get(&conn_id) {
            // 变量 msg
            match std::fs::read_to_string(&path) {
                // 分支匹配
                Ok(script) => {
                    // 匹配分支
                    let results = e.run_script(&script); // 变量 results
                    let errs = results.iter().filter(|r| r.error.is_some()).count(); // 变量 errs
                    if errs == 0 {
                        format!("已执行 {} 条语句", results.len())
                    } else {
                        format!("执行完成，{} 条出错", errs)
                    } // 条件分支
                } // 块结束
                Err(err) => format!("读取失败: {err}"), // 匹配分支
            } // 块结束
        } else {
            "未连接".into()
        }; // 语句
        if let TabKind::Pump(p) = &mut app.state.tabs[idx].kind {
            p.status = msg.clone();
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
} // 块结束

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_formula_prefixes_are_neutralized() {
        assert_eq!(csv_escape("=cmd|calc"), "'=cmd|calc");
        assert_eq!(csv_escape("+SUM(A1:A2)"), "'+SUM(A1:A2)");
        assert_eq!(csv_escape("-1"), "-1");
        assert_eq!(csv_escape("-1+cmd"), "'-1+cmd");
    }

    #[test]
    fn unicode_prefix_does_not_break_create_table_rename() {
        let renamed = rename_create_table("é\nCREATE TABLE \"old\" (id INTEGER)", "new");
        assert!(renamed.contains("CREATE TABLE \"new\""));
    }
}
