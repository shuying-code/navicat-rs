//! 数据治理与建模工具模块：数据生成、数据字典、数据脱敏、对象管理、模式分析、模型与全局查找。

use crate::{header, tables_of};
use egui::{RichText, Stroke};
use navicat_domain::sql;
pub use navicat_domain::sql::{find_in_db, mask_value};
use navicat_domain::{DbEngine, ObjKind, TabKind, UiDrawCtx};
use navicat_ui_kit::{card, Palette};

// ---------------- DataGen ----------------
pub(crate) fn datagen(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 datagen
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::DataGen(g) => g.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F9EA} 数据生成"); // 调用 header
    card(pal).show(ui, |ui| {
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind {
            TabKind::DataGen(g) => g,
            _ => return,
        }; // 变量 d
        ui.horizontal(|ui| {
            // 语句
            ui.label("目标表:"); // 语句
            ui.add(egui::TextEdit::singleline(&mut d.table).desired_width(200.0)); // 语句
            ui.label("生成行数:"); // 语句
            let mut c = d.count as i64; // 变量 c
            if ui
                .add(egui::DragValue::new(&mut c).range(1..=100000))
                .changed()
            {
                d.count = c as usize;
            } // 条件分支
            if ui
                .button(
                    RichText::new("生成数据")
                        .color(pal.contrast_text(pal.accent))
                        .background_color(pal.accent),
                )
                .clicked()
            {
                go = true;
            } // 条件分支
        }); // 语句
        ui.add_space(6.0); // 语句
        ui.label(RichText::new("根据列名智能生成: name/email/city/country/phone/date/price/age 等；其余列生成随机值。").size(11.0).color(pal.text_dim)); // 语句
        if !d.status.is_empty() {
            ui.add_space(6.0);
            ui.colored_label(pal.success, &d.status);
        } // 条件分支
    }); // 语句
    if go {
        // 条件分支
        let (table, count) = match &app.state.tabs[idx].kind {
            TabKind::DataGen(g) => (g.table.clone(), g.count),
            _ => return,
        }; // 匹配分支
        let status = do_datagen(app, &conn_id, &table, count); // 变量 status
        if let TabKind::DataGen(g) = &mut app.state.tabs[idx].kind {
            g.status = status.clone();
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
} // 块结束

fn do_datagen(app: &UiDrawCtx<'_>, conn_id: &str, table: &str, count: usize) -> String {
    // 函数 do_datagen
    let e = match app.engines.get(conn_id) {
        Some(e) => e,
        None => return "未连接".into(),
    }; // 变量 e
    let cols = e.columns(table); // 变量 cols
    if cols.is_empty() {
        return "表不存在或无列".into();
    } // 条件分支
    let first = [
        "Alice", "Bob", "Carol", "David", "Eve", "Frank", "Grace", "Henry", "Ivy", "Jack",
    ]; // 变量 first
    let last = ["Zhang", "Li", "Wang", "Chen", "Liu", "Wu", "Xu", "Sun"]; // 变量 last
    let cities = [
        "Beijing",
        "Shanghai",
        "Shenzhen",
        "Hangzhou",
        "Chengdu",
        "Guangzhou",
    ]; // 变量 cities
    if let Err(err) = e.begin_immediate() {
        return format!("无法开始事务: {err}");
    } // 批量生成放入单事务
    let mut n = 0; // 变量 n
    for i in 0..count {
        // 循环
        let mut names = Vec::new(); // 变量 names
        let mut vals = Vec::new(); // 变量 vals
        for c in &cols {
            // 循环
            let ln = c.name.to_lowercase(); // 变量 ln
            let v: Option<String> = if c.pk {
                None
            } else if ln.contains("mail") {
                Some(format!(
                    "user{}@example.com",
                    rand::random::<u32>() % 100000
                ))
            }
            // 变量 v
            else if ln.contains("name") {
                Some(format!(
                    "{} {}",
                    first[(i + 3) % first.len()],
                    last[i % last.len()]
                ))
            }
            // 条件分支
            else if ln.contains("city") {
                Some(cities[i % cities.len()].into())
            }
            // 条件分支
            else if ln.contains("country") {
                Some(cities[i % cities.len()].into())
            }
            // 条件分支
            else if ln.contains("phone") {
                Some(format!("138{:08}", rand::random::<u32>() % 100000000))
            }
            // 条件分支
            else if ln.contains("date") || ln.contains("time") {
                Some(chrono::Local::now().format("%Y-%m-%d").to_string())
            }
            // 条件分支
            else if ln.contains("price") || ln.contains("salary") || ln.contains("total") {
                Some(format!(
                    "{:.2}",
                    (rand::random::<u32>() % 9000) as f64 / 10.0
                ))
            }
            // 条件分支
            else if ln.contains("age")
                || ln.contains("qty")
                || ln.contains("quantity")
                || ln.contains("stock")
            {
                Some((18 + (i % 40)).to_string())
            }
            // 条件分支
            else {
                Some(format!("val_{}_{}", i, c.name))
            }; // 否则分支
               // skip autoincrement integer pk
            let skip = c.pk && (c.decl_type.to_uppercase().contains("INT")); // 变量 skip
            if skip {
                continue;
            } // 条件分支
            names.push(c.name.clone()); // 语句
            vals.push(v); // 语句
        } // 块结束
        if let Err(err) = e.insert_row(table, &names, &vals) {
            // 插入失败
            let _ = e.rollback(); // 撤销整批
            return format!("生成失败，已回滚: {err}"); // 返回错误
        } // if 结束
        n += 1; // 计数
    } // 块结束
    if let Err(err) = e.commit() {
        // 提交
        let _ = e.rollback(); // 尽力回滚
        return format!("生成提交失败，已回滚: {err}"); // 返回错误
    } // if 结束
    format!("已生成 {} 行 -> {}", n, table) // 语句
} // 块结束


// ---------------- Dict ----------------
pub(crate) fn dict(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 dict
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Dict(d) => d.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F4D6} 数据字典"); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    let sel = match &app.state.tabs[idx].kind {
        TabKind::Dict(d) => d.table.clone(),
        _ => String::new(),
    }; // 变量 sel
    let mut newsel: Option<String> = None; // 变量 newsel
    card(pal).show(ui, |ui| {
        // 调用 card
        ui.horizontal(|ui| {
            // 语句
            ui.label("表:"); // 语句
            egui::ComboBox::from_id_source("dicttable")
                .selected_text(if sel.is_empty() {
                    "全部".to_string()
                } else {
                    sel.clone()
                }) // 调用 from_id_source
                .show_ui(ui, |ui| {
                    // 语句
                    if ui.selectable_label(sel.is_empty(), "全部表").clicked() {
                        newsel = Some(String::new());
                    } // 条件分支
                    for t in &tables {
                        if ui.selectable_label(sel == *t, t).clicked() {
                            newsel = Some(t.clone());
                        }
                    } // 循环
                }); // 语句
        }); // 语句
        ui.add_space(6.0); // 语句
        if let Some(e) = app.engines.get(&conn_id) {
            // 条件分支
            let list: Vec<String> = if sel.is_empty() {
                tables.clone()
            } else {
                vec![sel.clone()]
            }; // 变量 list
            egui::ScrollArea::vertical()
                .max_height(520.0)
                .show(ui, |ui| {
                    // 调用 vertical
                    for t in list {
                        // 循环
                        let cols = e.columns(&t); // 元数据只读取一次，避免每帧全表 COUNT
                        ui.label(
                            RichText::new(format!("\u{1F5C2} {}  ({} 列)", t, cols.len()))
                                .strong()
                                .color(pal.accent),
                        ); // 语句
                        egui::Grid::new(format!("dg{}", t))
                            .num_columns(4)
                            .striped(true)
                            .spacing([14.0, 3.0])
                            .show(ui, |ui| {
                                // 调用 new
                                for h in ["列名", "类型", "主键", "非空"] {
                                    ui.label(RichText::new(h).size(11.0).color(pal.text_dim));
                                } // 循环
                                ui.end_row(); // 语句
                                for c in cols {
                                    // 循环
                                    ui.label(RichText::new(&c.name).size(12.0)); // 语句
                                    ui.label(RichText::new(&c.decl_type).size(12.0).monospace()); // 语句
                                    ui.label(if c.pk { "\u{2714}" } else { "" }); // 语句
                                    ui.label(if c.notnull { "\u{2714}" } else { "" }); // 语句
                                    ui.end_row(); // 语句
                                } // 块结束
                            }); // 语句
                        ui.add_space(8.0); // 语句
                    } // 块结束
                }); // 语句
        } // 块结束
    }); // 语句
    if let Some(ns) = newsel {
        // 条件分支
        if let TabKind::Dict(d) = &mut app.state.tabs[idx].kind {
            d.table = ns;
        } // 条件分支
    } // 块结束
} // 块结束


// ---------------- Data Masking ----------------
const MASK_RULES: &[&str] = &[
    "全遮蔽 (***)",
    "姓名保留首字",
    "邮箱掩码",
    "手机掩码",
    "随机数字",
]; // 常量 MASK_RULES

pub(crate) fn masking(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 masking
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Masking(m) => m.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{25D0} 数据脱敏"); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    let cur_table = match &app.state.tabs[idx].kind {
        TabKind::Masking(m) => m.table.clone(),
        _ => String::new(),
    }; // 变量 cur_table
    let cols: Vec<String> = app // 变量 cols
        .engines // 语句
        .get(&conn_id) // 语句
        .map(|e| {
            e.columns(&cur_table)
                .into_iter()
                .filter(|c| !c.pk)
                .map(|c| c.name)
                .collect()
        }) // 语句
        .unwrap_or_default(); // 语句
    card(pal).show(ui, |ui| {
        // 调用 card
        let m = match &mut app.state.tabs[idx].kind {
            TabKind::Masking(m) => m,
            _ => return,
        }; // 变量 m
        egui::Grid::new("mkgrid")
            .num_columns(2)
            .spacing([10.0, 8.0])
            .show(ui, |ui| {
                // 调用 new
                ui.label("表"); // 语句
                egui::ComboBox::from_id_source("mktable")
                    .selected_text(if m.table.is_empty() {
                        "选择表".to_string()
                    } else {
                        m.table.clone()
                    }) // 调用 from_id_source
                    .show_ui(ui, |ui| {
                        for t in &tables {
                            if ui.selectable_label(m.table == *t, t).clicked() {
                                m.table = t.clone();
                                m.column.clear();
                            }
                        }
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("列"); // 语句
                egui::ComboBox::from_id_source("mkcol")
                    .selected_text(if m.column.is_empty() {
                        "选择列".to_string()
                    } else {
                        m.column.clone()
                    }) // 调用 from_id_source
                    .show_ui(ui, |ui| {
                        for c in &cols {
                            if ui.selectable_label(m.column == *c, c).clicked() {
                                m.column = c.clone();
                            }
                        }
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("脱敏规则"); // 语句
                egui::ComboBox::from_id_source("mkrule")
                    .selected_text(m.rule.clone()) // 调用 from_id_source
                    .show_ui(ui, |ui| {
                        for r in MASK_RULES {
                            if ui.selectable_label(m.rule == *r, *r).clicked() {
                                m.rule = r.to_string();
                            }
                        }
                    }); // 语句
                ui.end_row(); // 语句
            }); // 语句
        ui.add_space(8.0); // 语句
        ui.label(
            RichText::new("对所选列就地脱敏（直接更新数据，无法撤销，请先备份）。")
                .size(11.0)
                .color(pal.text_dim),
        ); // 语句
        if ui
            .button(
                RichText::new("执行脱敏")
                    .color(pal.contrast_text(pal.accent))
                    .background_color(pal.accent),
            )
            .clicked()
        {
            go = true;
        } // 条件分支
        if !m.status.is_empty() {
            ui.add_space(6.0);
            ui.colored_label(pal.success, &m.status);
        } // 条件分支
    }); // 语句
    if go {
        // 条件分支
        let (table, column, rule) = match &app.state.tabs[idx].kind {
            TabKind::Masking(m) => (m.table.clone(), m.column.clone(), m.rule.clone()),
            _ => return,
        }; // 匹配分支
        let status = do_masking(app, &conn_id, &table, &column, &rule); // 变量 status
        if let TabKind::Masking(m) = &mut app.state.tabs[idx].kind {
            m.status = status.clone();
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
} // 块结束


fn do_masking(app: &UiDrawCtx<'_>, conn_id: &str, table: &str, column: &str, rule: &str) -> String {
    // 函数 do_masking
    let e = match app.engines.get(conn_id) {
        Some(e) => e,
        None => return "未连接".into(),
    }; // 变量 e
    if table.is_empty() || column.is_empty() {
        return "请选择表与列".into();
    } // 条件分支
    let q = e.query_all(&format!(
        "SELECT rowid, {} FROM {}",
        sql::quote_ident(column),
        sql::quote_ident(table)
    )); // 脱敏必须覆盖全部行
    if let Some(err) = q.error.clone() {
        return format!("读取失败: {err}");
    } // 条件分支
    if let Err(err) = e.begin_immediate() {
        return format!("无法开始事务: {err}");
    } // 开启事务
    let mut n = 0; // 变量 n
    let mut failure = None; // 首个失败原因
    for row in &q.rows {
        // 循环
        let rowid = row
            .get(0)
            .cloned()
            .flatten()
            .and_then(|s| s.parse::<i64>().ok()); // 变量 rowid
        let val = row.get(1).cloned().flatten().unwrap_or_default(); // 变量 val
        if let Some(rid) = rowid {
            // 条件分支
            let masked = mask_value(&val, rule); // 变量 masked
            match e.update_cell(table, rid, column, Some(&masked)) {
                // 更新
                Ok(_) => n += 1, // 成功计数
                Err(err) => {
                    failure = Some(err.to_string());
                    break;
                } // 记录并停止
            } // match 结束
        } // 块结束
    } // 块结束
    if let Some(err) = failure {
        // 有失败
        let _ = e.rollback(); // 回滚全部脱敏
        return format!("脱敏失败，已回滚: {err}"); // 返回错误
    } // if 结束
    if let Err(err) = e.commit() {
        // 提交
        let _ = e.rollback(); // 尽力回滚
        return format!("脱敏提交失败，已回滚: {err}"); // 返回错误
    } // if 结束
    format!("已脱敏 {} 行 ({} . {}) 规则={}", n, table, column, rule) // 语句
} // 块结束


// ---------------- Structure Objects (index / trigger / view) ----------------
pub(crate) fn objects(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 objects
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Objects(o) => o.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(
        app,
        pal,
        ui,
        &conn_id,
        "\u{25A4} 对象管理（索引 / 触发器 / 视图）",
    ); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    let (cur_kind, cur_table) = match &app.state.tabs[idx].kind {
        TabKind::Objects(o) => (o.kind.clone(), o.table.clone()),
        _ => (String::new(), String::new()),
    }; // 匹配分支
    let list: Vec<(String, String)> = if let Some(e) = app.engines.get(&conn_id) {
        // 变量 list
        match cur_kind.as_str() {
            // 分支匹配
            "索引" => e.indexes(&cur_table),       // 匹配分支
            "触发器" => e.triggers_of(&cur_table), // 匹配分支
            _ => e.views_list(),                   // 匹配分支
        } // 块结束
    } else {
        Vec::new()
    }; // 语句

    let mut create = false; // 变量 create
    let mut drop_obj: Option<(String, String)> = None; // (kind_cn, name)
    card(pal).show(ui, |ui| {
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind {
            TabKind::Objects(o) => o,
            _ => return,
        }; // 变量 d
        ui.horizontal(|ui| {
            // 语句
            ui.label("类型:"); // 语句
            egui::ComboBox::from_id_source("objkind")
                .selected_text(d.kind.clone()) // 调用 from_id_source
                .show_ui(ui, |ui| {
                    for k in ["索引", "触发器", "视图"] {
                        if ui.selectable_label(d.kind == k, k).clicked() {
                            d.kind = k.to_string();
                        }
                    }
                }); // 语句
            if d.kind == "索引" || d.kind == "触发器" {
                // 条件分支
                ui.label("表:"); // 语句
                egui::ComboBox::from_id_source("objtable")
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
            } // 块结束
        }); // 语句
        ui.add_space(6.0); // 语句
        ui.label(RichText::new("现有对象").strong()); // 语句
        egui::ScrollArea::vertical()
            .max_height(220.0)
            .show(ui, |ui| {
                // 调用 vertical
                if list.is_empty() {
                    ui.label(RichText::new("（无）").color(pal.text_dim));
                } // 条件分支
                for (name, sql) in &list {
                    // 循环
                    ui.horizontal(|ui| {
                        // 语句
                        ui.label(RichText::new(name).strong().size(12.5)); // 语句
                        if ui.small_button("删除").clicked() {
                            drop_obj = Some((d.kind.clone(), name.clone()));
                        } // 条件分支
                    }); // 语句
                    ui.label(
                        RichText::new(sql)
                            .monospace()
                            .size(11.0)
                            .color(pal.text_dim),
                    ); // 语句
                    ui.separator(); // 语句
                } // 块结束
            }); // 语句
        ui.add_space(6.0); // 语句
        ui.label(RichText::new("新建").strong()); // 语句
        egui::Grid::new("objgrid")
            .num_columns(2)
            .spacing([10.0, 6.0])
            .show(ui, |ui| {
                // 调用 new
                ui.label("名称"); // 语句
                ui.add(egui::TextEdit::singleline(&mut d.new_name).desired_width(240.0)); // 语句
                ui.end_row(); // 语句
                match d.kind.as_str() {
                    // 分支匹配
                    "索引" => {
                        // 匹配分支
                        ui.label("列（逗号分隔）"); // 语句
                        ui.add(
                            egui::TextEdit::singleline(&mut d.new_sql)
                                .desired_width(400.0)
                                .hint_text("如 name, country"),
                        ); // 语句
                        ui.end_row(); // 语句
                        ui.label(""); // 语句
                        ui.checkbox(&mut d.unique, "UNIQUE 唯一索引"); // 语句
                        ui.end_row(); // 语句
                    } // 块结束
                    "触发器" => {
                        // 匹配分支
                        ui.label("定义 SQL"); // 语句
                        ui.add(
                            egui::TextEdit::multiline(&mut d.new_sql)
                                .code_editor()
                                .desired_rows(4)
                                .desired_width(460.0) // 语句
                                .hint_text(
                                    "CREATE TRIGGER trg AFTER INSERT ON customers BEGIN ... END;",
                                ),
                        ); // 语句
                        ui.end_row(); // 语句
                    } // 块结束
                    _ => {
                        // 匹配分支
                        ui.label("视图定义 SQL"); // 语句
                        ui.add(
                            egui::TextEdit::multiline(&mut d.new_sql)
                                .code_editor()
                                .desired_rows(3)
                                .desired_width(460.0) // 语句
                                .hint_text("SELECT ... FROM ..."),
                        ); // 语句
                        ui.end_row(); // 语句
                    } // 块结束
                } // 块结束
            }); // 语句
        ui.add_space(8.0); // 语句
        if ui
            .button(
                RichText::new("创建")
                    .color(pal.contrast_text(pal.accent))
                    .background_color(pal.accent),
            )
            .clicked()
        {
            create = true;
        } // 条件分支
        if !d.status.is_empty() {
            ui.add_space(6.0);
            ui.colored_label(pal.success, &d.status);
        } // 条件分支
    }); // 语句

    if let Some((k, name)) = drop_obj {
        // 条件分支
        let sqlkind = match k.as_str() {
            "索引" => "INDEX",
            "触发器" => "TRIGGER",
            _ => "VIEW",
        }; // 变量 sqlkind
        let msg = if let Some(e) = app.engines.get(&conn_id) {
            // 变量 msg
            match e.drop_object(sqlkind, &name) {
                Ok(_) => format!("已删除 {}: {}", k, name),
                Err(err) => format!("删除失败: {err}"),
            } // 分支匹配
        } else {
            "未连接".into()
        }; // 语句
        if let TabKind::Objects(o) = &mut app.state.tabs[idx].kind {
            o.status = msg.clone();
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
    if create {
        // 条件分支
        let (kind, table, name, sql, uniq) = match &app.state.tabs[idx].kind {
            TabKind::Objects(o) => (
                o.kind.clone(),
                o.table.clone(),
                o.new_name.clone(),
                o.new_sql.clone(),
                o.unique,
            ),
            _ => return,
        }; // 匹配分支
        let msg = if let Some(e) = app.engines.get(&conn_id) {
            // 变量 msg
            if name.trim().is_empty() {
                "请填写名称".to_string()
            }
            // 条件分支
            else {
                // 否则分支
                match kind.as_str() {
                    // 分支匹配
                    "索引" => {
                        // 匹配分支
                        let cols: Vec<String> = sql
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect(); // 变量 cols
                        match e.create_index(&name, &table, &cols, uniq) {
                            Ok(_) => format!("已创建索引 {}", name),
                            Err(err) => format!("创建失败: {err}"),
                        } // 分支匹配
                    } // 块结束
                    "触发器" => match e.execute_ddl(&sql) {
                        Ok(_) => format!("已创建触发器 {}", name),
                        Err(err) => format!("创建失败: {err}"),
                    }, // 匹配分支
                    _ => match e.create_view(&name, &sql) {
                        Ok(_) => format!("已创建视图 {}", name),
                        Err(err) => format!("创建失败: {err}"),
                    }, // 匹配分支
                } // 块结束
            } // 块结束
        } else {
            "未连接".into()
        }; // 语句
        if let TabKind::Objects(o) = &mut app.state.tabs[idx].kind {
            o.status = msg.clone();
            o.new_name.clear();
            o.new_sql.clear();
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
} // 块结束


// ---------------- Schema Analysis ----------------
fn compute_schema(e: &dyn DbEngine) -> Vec<(String, String)> {
    // 函数 compute_schema
    let mut rows = Vec::new(); // 变量 rows
    let tables: Vec<String> = e
        .objects()
        .into_iter()
        .filter(|o| o.kind == ObjKind::Table)
        .map(|o| o.name)
        .collect(); // 变量 tables
    rows.push(("数据库".into(), format!("{} 张表", tables.len()))); // 语句
    for t in &tables {
        // 循环
        let cols = e.columns(t); // 变量 cols
        let idx = e.indexes(t).len(); // 变量 idx
        let pk: Vec<String> = cols
            .iter()
            .filter(|c| c.pk)
            .map(|c| c.name.clone())
            .collect(); // 变量 pk
        let cnt = e.count(t); // 变量 cnt
        rows.push((
            format!("表 {}", t),
            format!(
                "{} 行 · {} 列 · {} 索引 · 主键: {}",
                cnt,
                cols.len(),
                idx,
                if pk.is_empty() {
                    "无".to_string()
                } else {
                    pk.join(",")
                }
            ),
        )); // 语句
        if pk.is_empty() {
            rows.push((
                "⚠ 警告".into(),
                format!("表 {} 没有主键（不利于更新/复制定位）", t),
            ));
        } // 条件分支
        if cnt == 0 {
            rows.push(("提示".into(), format!("表 {} 为空", t)));
        } // 条件分支
    } // 块结束
    for (child, _cc, parent, pc) in e.foreign_keys() {
        // 循环
        let has_idx = e
            .indexes(&child)
            .iter()
            .any(|(_, sql)| sql.to_lowercase().contains(&pc.to_lowercase())); // 变量 has_idx
        if !has_idx {
            rows.push((
                "⚠ 提示".into(),
                format!("外键 {}.{} -> {} 可能缺少索引", child, pc, parent),
            ));
        } // 条件分支
    } // 块结束
    rows // 语句
} // 块结束

pub(crate) fn schema(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 schema
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Schema(s) => s.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2317} 模式分析（Schema Analysis）"); // 调用 header
                                                                       // auto-compute on first show
    let need = matches!(&app.state.tabs[idx].kind, TabKind::Schema(s) if !s.computed); // 变量 need
    if need {
        // 条件分支
        let rows = if let Some(e) = app.engines.get(&conn_id) {
            compute_schema(e.as_ref())
        } else {
            Vec::new()
        }; // 变量 rows
        if let TabKind::Schema(s) = &mut app.state.tabs[idx].kind {
            s.rows = rows;
            s.computed = true;
        } // 条件分支
    } // 块结束
    let mut re = false; // 变量 re
    card(pal).show(ui, |ui| {
        // 调用 card
        let s = match &mut app.state.tabs[idx].kind {
            TabKind::Schema(s) => s,
            _ => return,
        }; // 变量 s
        if ui.button("\u{1F504} 重新分析").clicked() {
            re = true;
        } // 条件分支
        ui.add_space(6.0); // 语句
        egui::ScrollArea::vertical()
            .max_height(560.0)
            .show(ui, |ui| {
                // 调用 vertical
                egui::Grid::new("schemagrid")
                    .num_columns(2)
                    .striped(true)
                    .spacing([16.0, 5.0])
                    .show(ui, |ui| {
                        // 调用 new
                        for (k, v) in &s.rows {
                            // 循环
                            let color = if k.starts_with('⚠') {
                                pal.danger
                            } else if k == "提示" {
                                pal.text_dim
                            } else {
                                pal.text
                            }; // 变量 color
                            ui.label(RichText::new(k).strong().size(12.0).color(
                                if k.starts_with('⚠') {
                                    pal.danger
                                } else {
                                    pal.text
                                },
                            )); // 语句
                            ui.label(RichText::new(v).size(12.0).color(color)); // 语句
                            ui.end_row(); // 语句
                        } // 块结束
                    }); // 语句
            }); // 语句
    }); // 语句
    if re {
        // 条件分支
        let rows = if let Some(e) = app.engines.get(&conn_id) {
            compute_schema(e.as_ref())
        } else {
            Vec::new()
        }; // 变量 rows
        if let TabKind::Schema(s) = &mut app.state.tabs[idx].kind {
            s.rows = rows;
        } // 条件分支
    } // 块结束
} // 块结束


// ---------------- Model (conceptual / logical / physical) ----------------
pub(crate) fn model(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 model
    let mut reload = false; // 变量 reload
    let mut export_sql = false; // 变量 export_sql
    let mut compare = false; // 变量 compare
    let mut sync_db = false; // 变量 sync_db
    let mut import_sql = false; // 变量 import_sql
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Model(m) => m.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{25A6} 模型设计器"); // 调用 header
    let conns: Vec<(String, String)> = app
        .state.store
        .connections
        .iter()
        .map(|c| (c.id.clone(), c.name.clone()))
        .collect(); // 变量 conns
    card(pal).show(ui, |ui| {
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind {
            TabKind::Model(m) => m,
            _ => return,
        }; // 变量 d
        ui.horizontal(|ui| {
            // 语句
            ui.label("视图:"); // 语句
            for v in ["概念模型", "逻辑模型", "物理模型"] {
                // 循环
                if ui.selectable_label(d.view == v, v).clicked() {
                    d.view = v.to_string();
                } // 条件分支
            } // 块结束
        }); // 语句
        ui.add_space(4.0); // 语句
        ui.horizontal_wrapped(|ui| {
            // 语句
            if ui.button("\u{1F504} 反向工程（从数据库）").clicked() {
                reload = true;
            } // 条件分支
            if ui.button("\u{2B06} 导出模型为 SQL").clicked() {
                export_sql = true;
            } // 条件分支
            if ui.button("\u{1F504} 从模型同步到数据库").clicked() {
                sync_db = true;
            } // 条件分支
            if ui.button("\u{21C4} 模型对比").clicked() {
                compare = true;
            } // 条件分支
        }); // 语句
        ui.horizontal(|ui| {
            // 语句
            ui.label("对比目标连接:"); // 语句
            egui::ComboBox::from_id_source("cmpsel")
                .selected_text(
                    conns
                        .iter()
                        .find(|(id, _)| id == &d.cmp_conn)
                        .map(|(_, n)| n.clone())
                        .unwrap_or("选择".into()),
                ) // 调用 from_id_source
                .show_ui(ui, |ui| {
                    for (id, name) in &conns {
                        if ui.selectable_label(&d.cmp_conn == id, name).clicked() {
                            d.cmp_conn = id.clone();
                        }
                    }
                }); // 语句
        }); // 语句
        ui.horizontal(|ui| {
            // 语句
            ui.label("SQL 文件:"); // 语句
            ui.add(egui::TextEdit::singleline(&mut d.sql_path).desired_width(360.0)); // 语句
            if ui.button("导入 SQL 到模型").clicked() {
                import_sql = true;
            } // 条件分支
        }); // 语句
        if !d.status.is_empty() {
            ui.add_space(4.0);
            ui.colored_label(pal.success, &d.status);
        } // 条件分支
    }); // 语句
    ui.add_space(6.0); // 语句
    let (view, tables, fks, diff) = match &app.state.tabs[idx].kind {
        TabKind::Model(m) => (
            m.view.clone(),
            m.tables.clone(),
            m.fks.clone(),
            m.diff.clone(),
        ),
        _ => return,
    }; // 匹配分支
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // 调用 vertical
            for (tname, cols) in &tables {
                // 循环
                egui::Frame::none()
                    .fill(pal.panel)
                    .stroke(Stroke::new(1.0_f32, pal.accent))
                    .rounding(egui::Rounding::same(8.0))
                    .inner_margin(egui::Margin::same(10.0))
                    .show(ui, |ui| {
                        // 调用 none
                        ui.set_width(ui.available_width().min(620.0)); // 语句
                        ui.horizontal(|ui| {
                            // 语句
                            ui.label(RichText::new(tname).strong().size(13.5).color(pal.accent)); // 语句
                            ui.label(
                                RichText::new(format!("· {} 字段", cols.len()))
                                    .size(11.0)
                                    .color(pal.text_dim),
                            ); // 语句
                        }); // 语句
                        ui.separator(); // 语句
                        let body = match view.as_str() {
                            // 变量 body
                            "概念模型" => format!("实体（{} 个字段）", cols.len()), // 匹配分支
                            "物理模型" => cols.join("   \u{00B7}   "),              // 匹配分支
                            _ => cols
                                .iter()
                                .map(|c| {
                                    c.split_whitespace()
                                        .next()
                                        .unwrap_or(c.as_str())
                                        .to_string()
                                })
                                .collect::<Vec<_>>()
                                .join("   \u{00B7}   "), // 匹配分支
                        }; // 块结束
                        ui.add(egui::Label::new(
                            RichText::new(body).size(11.0).color(pal.text),
                        )); // 语句
                    }); // 语句
                ui.add_space(6.0); // 语句
            } // 块结束
            ui.add_space(8.0); // 语句
            if !fks.is_empty() {
                // 条件分支
                ui.label(RichText::new("关系 (外键)").strong()); // 语句
                for (child, cc, parent, pc) in &fks {
                    // 循环
                    ui.label(
                        RichText::new(format!("\u{2192} {}.{}  =  {}.{}", child, cc, parent, pc))
                            .size(11.5)
                            .color(pal.text_dim),
                    ); // 语句
                } // 块结束
            } // 块结束
            if !diff.is_empty() {
                // 条件分支
                ui.add_space(8.0); // 语句
                ui.label(RichText::new("模型对比结果").strong()); // 语句
                for line in &diff {
                    ui.label(RichText::new(line).size(11.5));
                } // 循环
            } // 块结束
        }); // 语句

    if reload {
        // 条件分支
        let (tables, fks) = app.reload_model(&conn_id); // 调用 let
        let msg = format!("已反向工程: {} 张表", tables.len()); // 变量 msg
        if let TabKind::Model(m) = &mut app.state.tabs[idx].kind {
            m.tables = tables;
            m.fks = fks;
            m.status = msg.clone();
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
    if export_sql {
        // 条件分支
        let (path, tables) = match &app.state.tabs[idx].kind {
            TabKind::Model(m) => (m.sql_path.clone(), m.tables.clone()),
            _ => return,
        }; // 匹配分支
        let mut sql = String::from("-- 由 Navicat-RS 模型导出\n"); // 变量 sql
        for (t, cols) in &tables {
            // 循环
            let defs: Vec<String> = cols
                .iter()
                .map(|c| {
                    // 变量 defs
                    let mut parts = c.splitn(2, ' '); // 变量 parts
                    let name = parts.next().unwrap_or("c"); // 变量 name
                    let ty = parts.next().unwrap_or("TEXT"); // 变量 ty
                    format!("  {} {}", sql::quote_ident(name), ty) // 语句
                })
                .collect(); // 语句
            sql.push_str(&format!(
                "CREATE TABLE {} (\n{}\n);\n",
                sql::quote_ident(t),
                defs.join(",\n")
            )); // 语句
        } // 块结束
        let msg = match std::fs::write(&path, &sql) {
            Ok(_) => format!("已导出模型 SQL -> {path}"),
            Err(e) => format!("写入失败: {e}"),
        }; // 变量 msg
        if let TabKind::Model(m) = &mut app.state.tabs[idx].kind {
            m.status = msg.clone();
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
    if compare {
        // 条件分支
        let (cmp, tables) = match &app.state.tabs[idx].kind {
            TabKind::Model(m) => (m.cmp_conn.clone(), m.tables.clone()),
            _ => return,
        }; // 匹配分支
        let other = app.reload_model(&cmp).0; // 变量 other
        let mut diff: Vec<String> = Vec::new(); // 变量 diff
        let names_a: Vec<&String> = tables.iter().map(|(t, _)| t).collect(); // 变量 names_a
        let names_b: Vec<&String> = other.iter().map(|(t, _)| t).collect(); // 变量 names_b
        for t in &names_a {
            if !names_b.contains(t) {
                diff.push(format!("仅在源存在: 表 {}", t));
            }
        } // 循环
        for t in &names_b {
            if !names_a.contains(t) {
                diff.push(format!("仅在目标存在: 表 {}", t));
            }
        } // 循环
        for (t, cols) in &tables {
            // 循环
            if let Some((_, ocols)) = other.iter().find(|(ot, _)| ot == t) {
                // 条件分支
                for c in cols {
                    if !ocols.contains(c) {
                        diff.push(format!("表 {} 列差异(源): {}", t, c));
                    }
                } // 循环
                for c in ocols {
                    if !cols.contains(c) {
                        diff.push(format!("表 {} 列差异(目标): {}", t, c));
                    }
                } // 循环
            } // 块结束
        } // 块结束
        if diff.is_empty() {
            diff.push("两个模型结构一致（表与列相同）。".into());
        } // 条件分支
        if let TabKind::Model(m) = &mut app.state.tabs[idx].kind {
            m.diff = diff.clone();
            m.status = "模型对比完成".into();
        } // 条件分支
    } // 块结束
    if sync_db {
        // 条件分支
        app.open_sync(conn_id.clone()); // 语句
    } // 块结束
    if import_sql {
        // 条件分支
        let path = match &app.state.tabs[idx].kind {
            TabKind::Model(m) => m.sql_path.clone(),
            _ => return,
        }; // 变量 path
        let script = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                if let TabKind::Model(m) = &mut app.state.tabs[idx].kind {
                    m.status = format!("读取失败: {e}");
                }
                return;
            }
        }; // 变量 script
        if let Some(e) = app.engines.get(&conn_id) {
            let _ = e.run_script(&script);
        } // 条件分支
        let (tables, fks) = app.reload_model(&conn_id); // 调用 let
        let msg = format!("已导入 SQL 到模型: 现有 {} 张表", tables.len()); // 变量 msg
        if let TabKind::Model(m) = &mut app.state.tabs[idx].kind {
            m.tables = tables;
            m.fks = fks;
            m.status = msg.clone();
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
} // 块结束


// ---------------- Find in Database ----------------
pub(crate) fn find(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) {
    // 函数 find
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind {
        TabKind::Find(f) => f.conn_id.clone(),
        _ => return,
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2315} 查找于数据库"); // 调用 header
    card(pal).show(ui, |ui| {
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind {
            TabKind::Find(f) => f,
            _ => return,
        }; // 变量 d
        ui.horizontal(|ui| {
            // 语句
            ui.label("查找内容:"); // 语句
            ui.add(
                egui::TextEdit::singleline(&mut d.needle)
                    .desired_width(320.0)
                    .hint_text("在全部表的文本/数值列中搜索"),
            ); // 语句
            if ui
                .button(
                    RichText::new("\u{1F50E} 查找")
                        .color(pal.contrast_text(pal.accent))
                        .background_color(pal.accent),
                )
                .clicked()
            {
                go = true;
            } // 条件分支
        }); // 语句
        if !d.status.is_empty() {
            ui.add_space(4.0);
            ui.colored_label(pal.success, &d.status);
        } // 条件分支
        ui.add_space(4.0); // 语句
        egui::ScrollArea::both().max_height(480.0).show(ui, |ui| {
            // 调用 both
            egui::Grid::new("findgrid")
                .striped(true)
                .num_columns(3)
                .spacing([14.0, 4.0])
                .show(ui, |ui| {
                    // 调用 new
                    ui.label(RichText::new("表").strong());
                    ui.label(RichText::new("列").strong());
                    ui.label(RichText::new("值").strong());
                    ui.end_row(); // 语句
                    for (t, c, v) in &d.hits {
                        ui.label(RichText::new(t).size(11.5));
                        ui.label(RichText::new(c).size(11.5));
                        ui.label(RichText::new(v).size(11.5));
                        ui.end_row();
                    } // 循环
                }); // 语句
        }); // 语句
    }); // 语句
    if go {
        // 条件分支
        let needle = match &app.state.tabs[idx].kind {
            TabKind::Find(f) => f.needle.clone(),
            _ => return,
        }; // 变量 needle
        let hits = if let Some(e) = app.engines.get(&conn_id) {
            find_in_db(e.as_ref(), &needle)
        } else {
            Vec::new()
        }; // 变量 hits
        let msg = format!("找到 {} 处匹配", hits.len()); // 变量 msg
        if let TabKind::Find(f) = &mut app.state.tabs[idx].kind {
            f.hits = hits;
            f.status = msg.clone();
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
} // 块结束
