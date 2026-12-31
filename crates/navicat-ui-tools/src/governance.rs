//! 数据治理与建模工具模块：数据生成、数据字典、数据脱敏、对象管理、模式分析、模型与全局查找。

use crate::{header, tables_of}; // 引入模块 crate::
use egui::{RichText, Stroke}; // 引入模块 egui::
use navicat_domain::sql; // 引入模块 navicat_domain::sql
pub use navicat_domain::sql::{find_in_db, mask_value}; // 引入模块 navicat_domain::sql::
use navicat_domain::{DbEngine, ObjKind, TabKind, UiDrawCtx}; // 引入模块 navicat_domain::
use navicat_ui_kit::{card, Palette}; // 引入模块 navicat_ui_kit::

// ---------------- DataGen ----------------（中文说明）
pub(crate) fn datagen(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 datagen
    // 函数 datagen
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::DataGen(g) => g.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F9EA} 数据生成"); // 调用 header
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind { // 绑定变量 d
            TabKind::DataGen(g) => g, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 d
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label("目标表:"); // 语句
            ui.add(egui::TextEdit::singleline(&mut d.table).desired_width(200.0)); // 语句
            ui.label("生成行数:"); // 语句
            let mut c = d.count as i64; // 变量 c
            if ui // 条件判断
                .add(egui::DragValue::new(&mut c).range(1..=100000)) // 调用方法 add
                .changed() // 调用方法 changed
            { // 开始代码块
                d.count = c as usize; // 赋值 d.count
            } // 条件分支
            if ui // 条件判断
                .button( // 调用方法 button
                    RichText::new("生成数据") // 执行语句
                        .color(pal.contrast_text(pal.accent)) // 调用方法 color
                        .background_color(pal.accent), // 调用方法 background_color
                ) // 结束代码块
                .clicked() // 调用方法 clicked
            { // 开始代码块
                go = true; // 赋值 go
            } // 条件分支
        }); // 语句
        ui.add_space(6.0); // 语句
        ui.label(RichText::new("根据列名智能生成: name/email/city/country/phone/date/price/age 等；其余列生成随机值。").size(11.0).color(pal.text_dim)); // 语句
        if !d.status.is_empty() { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui.colored_label(pal.success, &d.status); // 执行语句
        } // 条件分支
    }); // 语句
    if go { // 条件判断
        // 条件分支
        let (table, count) = match &app.state.tabs[idx].kind { // 解构绑定变量
            TabKind::DataGen(g) => (g.table.clone(), g.count), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 匹配分支
        let status = do_datagen(app, &conn_id, &table, count); // 变量 status
        if let TabKind::DataGen(g) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            g.status = status.clone(); // 赋值 g.status
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
} // 块结束

fn do_datagen(app: &UiDrawCtx<'_>, conn_id: &str, table: &str, count: usize) -> String { // 定义函数 do_datagen
    // 函数 do_datagen
    let e = match app.engines.get(conn_id) { // 绑定变量 e
        Some(e) => e, // 构造有值选项
        None => return "未连接".into(), // 匹配分支处理
    }; // 变量 e
    let cols = e.columns(table); // 变量 cols
    if cols.is_empty() { // 条件判断
        return "表不存在或无列".into(); // 返回结果
    } // 条件分支
    let first = [ // 绑定变量 first
        "Alice", "Bob", "Carol", "David", "Eve", "Frank", "Grace", "Henry", "Ivy", "Jack", // 执行语句
    ]; // 变量 first
    let last = ["Zhang", "Li", "Wang", "Chen", "Liu", "Wu", "Xu", "Sun"]; // 变量 last
    let cities = [ // 绑定变量 cities
        "Beijing", // 执行语句
        "Shanghai", // 执行语句
        "Shenzhen", // 执行语句
        "Hangzhou", // 执行语句
        "Chengdu", // 执行语句
        "Guangzhou", // 执行语句
    ]; // 变量 cities
    if let Err(err) = e.begin_immediate() { // 模式匹配条件分支
        return format!("无法开始事务: {err}"); // 返回结果
    } // 批量生成放入单事务
    let mut n = 0; // 变量 n
    for i in 0..count { // 遍历循环
        // 循环
        let mut names = Vec::new(); // 变量 names
        let mut vals = Vec::new(); // 变量 vals
        for c in &cols { // 遍历循环
            // 循环
            let ln = c.name.to_lowercase(); // 变量 ln
            let v: Option<String> = if c.pk { // 绑定变量 v
                None // 空选项值
            } else if ln.contains("mail") { // 否则若满足条件
                Some(format!( // 构造有值选项
                    "user{}@example.com", // 执行语句
                    rand::random::<u32>() % 100000 // 字段/参数 rand
                )) // 执行语句
            } // 结束代码块
            // 变量 v
            else if ln.contains("name") { // 否则若满足条件
                Some(format!( // 构造有值选项
                    "{} {}", // 执行语句
                    first[(i + 3) % first.len()], // 执行语句
                    last[i % last.len()] // 执行语句
                )) // 执行语句
            } // 结束代码块
            // 条件分支
            else if ln.contains("city") { // 否则若满足条件
                Some(cities[i % cities.len()].into()) // 构造有值选项
            } // 结束代码块
            // 条件分支
            else if ln.contains("country") { // 否则若满足条件
                Some(cities[i % cities.len()].into()) // 构造有值选项
            } // 结束代码块
            // 条件分支
            else if ln.contains("phone") { // 否则若满足条件
                Some(format!("138{:08}", rand::random::<u32>() % 100000000)) // 构造有值选项
            } // 结束代码块
            // 条件分支
            else if ln.contains("date") || ln.contains("time") { // 否则若满足条件
                Some(chrono::Local::now().format("%Y-%m-%d").to_string()) // 构造有值选项
            } // 结束代码块
            // 条件分支
            else if ln.contains("price") || ln.contains("salary") || ln.contains("total") { // 否则若满足条件
                Some(format!( // 构造有值选项
                    "{:.2}", // 执行语句
                    (rand::random::<u32>() % 9000) as f64 / 10.0 // 执行语句
                )) // 执行语句
            } // 结束代码块
            // 条件分支
            else if ln.contains("age") // 否则若满足条件
                || ln.contains("qty") // 执行语句
                || ln.contains("quantity") // 执行语句
                || ln.contains("stock") // 执行语句
            { // 开始代码块
                Some((18 + (i % 40)).to_string()) // 构造有值选项
            } // 结束代码块
            // 条件分支
            else { // 否则分支
                Some(format!("val_{}_{}", i, c.name)) // 构造有值选项
            }; // 否则分支
               // skip autoincrement integer pk（中文说明）
            let skip = c.pk && (c.decl_type.to_uppercase().contains("INT")); // 变量 skip
            if skip { // 条件判断
                continue; // 跳过本轮继续循环
            } // 条件分支
            names.push(c.name.clone()); // 语句
            vals.push(v); // 语句
        } // 块结束
        if let Err(err) = e.insert_row(table, &names, &vals) { // 模式匹配条件分支
            // 插入失败
            let _ = e.rollback(); // 撤销整批
            return format!("生成失败，已回滚: {err}"); // 返回错误
        } // if 结束
        n += 1; // 计数
    } // 块结束
    if let Err(err) = e.commit() { // 模式匹配条件分支
        // 提交
        let _ = e.rollback(); // 尽力回滚
        return format!("生成提交失败，已回滚: {err}"); // 返回错误
    } // if 结束
    format!("已生成 {} 行 -> {}", n, table) // 语句
} // 块结束


// ---------------- Dict ----------------（中文说明）
pub(crate) fn dict(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 dict
    // 函数 dict
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Dict(d) => d.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F4D6} 数据字典"); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    let sel = match &app.state.tabs[idx].kind { // 绑定变量 sel
        TabKind::Dict(d) => d.table.clone(), // 匹配分支处理
        _ => String::new(), // 匹配分支处理
    }; // 变量 sel
    let mut newsel: Option<String> = None; // 变量 newsel
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label("表:"); // 语句
            egui::ComboBox::from_id_source("dicttable") // 字段/参数 egui
                .selected_text(if sel.is_empty() { // 调用方法 selected_text
                    "全部".to_string() // 执行语句
                } else { // 否则分支
                    sel.clone() // 执行语句
                }) // 调用 from_id_source
                .show_ui(ui, |ui| { // 调用方法 show_ui
                    // 语句
                    if ui.selectable_label(sel.is_empty(), "全部表").clicked() { // 条件判断
                        newsel = Some(String::new()); // 赋值 newsel
                    } // 条件分支
                    for t in &tables { // 遍历循环
                        if ui.selectable_label(sel == *t, t).clicked() { // 条件判断
                            newsel = Some(t.clone()); // 赋值 newsel
                        } // 结束代码块
                    } // 循环
                }); // 语句
        }); // 语句
        ui.add_space(6.0); // 语句
        if let Some(e) = app.engines.get(&conn_id) { // 模式匹配条件分支
            // 条件分支
            let list: Vec<String> = if sel.is_empty() { // 绑定变量 list
                tables.clone() // 执行语句
            } else { // 否则分支
                vec![sel.clone()] // 执行语句
            }; // 变量 list
            egui::ScrollArea::vertical() // 字段/参数 egui
                .max_height(520.0) // 调用方法 max_height
                .show(ui, |ui| { // 调用方法 show
                    // 调用 vertical
                    for t in list { // 遍历循环
                        // 循环
                        let cols = e.columns(&t); // 元数据只读取一次，避免每帧全表 COUNT
                        ui.label( // 执行语句
                            RichText::new(format!("\u{1F5C2} {}  ({} 列)", t, cols.len())) // 执行语句
                                .strong() // 调用方法 strong
                                .color(pal.accent), // 调用方法 color
                        ); // 语句
                        egui::Grid::new(format!("dg{}", t)) // 字段/参数 egui
                            .num_columns(4) // 调用方法 num_columns
                            .striped(true) // 调用方法 striped
                            .spacing([14.0, 3.0]) // 调用方法 spacing
                            .show(ui, |ui| { // 调用方法 show
                                // 调用 new
                                for h in ["列名", "类型", "主键", "非空"] { // 遍历循环
                                    ui.label(RichText::new(h).size(11.0).color(pal.text_dim)); // 执行语句
                                } // 循环
                                ui.end_row(); // 语句
                                for c in cols { // 遍历循环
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
    if let Some(ns) = newsel { // 模式匹配条件分支
        // 条件分支
        if let TabKind::Dict(d) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            d.table = ns; // 赋值 d.table
        } // 条件分支
    } // 块结束
} // 块结束


// ---------------- Data Masking ----------------（中文说明）
const MASK_RULES: &[&str] = &[ // 定义常量 MASK_RULES
    "全遮蔽 (***)", // 执行语句
    "姓名保留首字", // 执行语句
    "邮箱掩码", // 执行语句
    "手机掩码", // 执行语句
    "随机数字", // 执行语句
]; // 常量 MASK_RULES

pub(crate) fn masking(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 masking
    // 函数 masking
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Masking(m) => m.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{25D0} 数据脱敏"); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    let cur_table = match &app.state.tabs[idx].kind { // 绑定变量 cur_table
        TabKind::Masking(m) => m.table.clone(), // 匹配分支处理
        _ => String::new(), // 匹配分支处理
    }; // 变量 cur_table
    let cols: Vec<String> = app // 变量 cols
        .engines // 语句
        .get(&conn_id) // 语句
        .map(|e| { // 映射转换值
            e.columns(&cur_table) // 执行语句
                .into_iter() // 调用方法 into_iter
                .filter(|c| !c.pk) // 按条件过滤
                .map(|c| c.name) // 映射转换值
                .collect() // 收集为集合
        }) // 语句
        .unwrap_or_default(); // 语句
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let m = match &mut app.state.tabs[idx].kind { // 绑定变量 m
            TabKind::Masking(m) => m, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 m
        egui::Grid::new("mkgrid") // 字段/参数 egui
            .num_columns(2) // 调用方法 num_columns
            .spacing([10.0, 8.0]) // 调用方法 spacing
            .show(ui, |ui| { // 调用方法 show
                // 调用 new
                ui.label("表"); // 语句
                egui::ComboBox::from_id_source("mktable") // 字段/参数 egui
                    .selected_text(if m.table.is_empty() { // 调用方法 selected_text
                        "选择表".to_string() // 执行语句
                    } else { // 否则分支
                        m.table.clone() // 执行语句
                    }) // 调用 from_id_source
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        for t in &tables { // 遍历循环
                            if ui.selectable_label(m.table == *t, t).clicked() { // 条件判断
                                m.table = t.clone(); // 赋值 m.table
                                m.column.clear(); // 执行语句
                            } // 结束代码块
                        } // 结束代码块
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("列"); // 语句
                egui::ComboBox::from_id_source("mkcol") // 字段/参数 egui
                    .selected_text(if m.column.is_empty() { // 调用方法 selected_text
                        "选择列".to_string() // 执行语句
                    } else { // 否则分支
                        m.column.clone() // 执行语句
                    }) // 调用 from_id_source
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        for c in &cols { // 遍历循环
                            if ui.selectable_label(m.column == *c, c).clicked() { // 条件判断
                                m.column = c.clone(); // 赋值 m.column
                            } // 结束代码块
                        } // 结束代码块
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("脱敏规则"); // 语句
                egui::ComboBox::from_id_source("mkrule") // 字段/参数 egui
                    .selected_text(m.rule.clone()) // 调用 from_id_source
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        for r in MASK_RULES { // 遍历循环
                            if ui.selectable_label(m.rule == *r, *r).clicked() { // 条件判断
                                m.rule = r.to_string(); // 赋值 m.rule
                            } // 结束代码块
                        } // 结束代码块
                    }); // 语句
                ui.end_row(); // 语句
            }); // 语句
        ui.add_space(8.0); // 语句
        ui.label( // 执行语句
            RichText::new("对所选列就地脱敏（直接更新数据，无法撤销，请先备份）。") // 执行语句
                .size(11.0) // 调用方法 size
                .color(pal.text_dim), // 调用方法 color
        ); // 语句
        if ui // 条件判断
            .button( // 调用方法 button
                RichText::new("执行脱敏") // 执行语句
                    .color(pal.contrast_text(pal.accent)) // 调用方法 color
                    .background_color(pal.accent), // 调用方法 background_color
            ) // 结束代码块
            .clicked() // 调用方法 clicked
        { // 开始代码块
            go = true; // 赋值 go
        } // 条件分支
        if !m.status.is_empty() { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui.colored_label(pal.success, &m.status); // 执行语句
        } // 条件分支
    }); // 语句
    if go { // 条件判断
        // 条件分支
        let (table, column, rule) = match &app.state.tabs[idx].kind { // 解构绑定变量
            TabKind::Masking(m) => (m.table.clone(), m.column.clone(), m.rule.clone()), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 匹配分支
        let status = do_masking(app, &conn_id, &table, &column, &rule); // 变量 status
        if let TabKind::Masking(m) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            m.status = status.clone(); // 赋值 m.status
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
} // 块结束


fn do_masking(app: &UiDrawCtx<'_>, conn_id: &str, table: &str, column: &str, rule: &str) -> String { // 定义函数 do_masking
    // 函数 do_masking
    let e = match app.engines.get(conn_id) { // 绑定变量 e
        Some(e) => e, // 构造有值选项
        None => return "未连接".into(), // 匹配分支处理
    }; // 变量 e
    if table.is_empty() || column.is_empty() { // 条件判断
        return "请选择表与列".into(); // 返回结果
    } // 条件分支
    let q = e.query_all(&format!( // 绑定变量 q
        "SELECT rowid, {} FROM {}", // 执行语句
        sql::quote_ident(column), // 字段/参数 sql
        sql::quote_ident(table) // 字段/参数 sql
    )); // 脱敏必须覆盖全部行
    if let Some(err) = q.error.clone() { // 模式匹配条件分支
        return format!("读取失败: {err}"); // 返回结果
    } // 条件分支
    if let Err(err) = e.begin_immediate() { // 模式匹配条件分支
        return format!("无法开始事务: {err}"); // 返回结果
    } // 开启事务
    let mut n = 0; // 变量 n
    let mut failure = None; // 首个失败原因
    for row in &q.rows { // 遍历循环
        // 循环
        let rowid = row // 绑定变量 rowid
            .get(0) // 调用方法 get
            .cloned() // 调用方法 cloned
            .flatten() // 调用方法 flatten
            .and_then(|s| s.parse::<i64>().ok()); // 变量 rowid
        let val = row.get(1).cloned().flatten().unwrap_or_default(); // 变量 val
        if let Some(rid) = rowid { // 模式匹配条件分支
            // 条件分支
            let masked = mask_value(&val, rule); // 变量 masked
            match e.update_cell(table, rid, column, Some(&masked)) { // 模式匹配分支
                // 更新
                Ok(_) => n += 1, // 成功计数
                Err(err) => { // 返回错误结果
                    failure = Some(err.to_string()); // 赋值 failure
                    break; // 跳出循环
                } // 记录并停止
            } // match 结束
        } // 块结束
    } // 块结束
    if let Some(err) = failure { // 模式匹配条件分支
        // 有失败
        let _ = e.rollback(); // 回滚全部脱敏
        return format!("脱敏失败，已回滚: {err}"); // 返回错误
    } // if 结束
    if let Err(err) = e.commit() { // 模式匹配条件分支
        // 提交
        let _ = e.rollback(); // 尽力回滚
        return format!("脱敏提交失败，已回滚: {err}"); // 返回错误
    } // if 结束
    format!("已脱敏 {} 行 ({} . {}) 规则={}", n, table, column, rule) // 语句
} // 块结束


// ---------------- Structure Objects (index / trigger / view) ----------------（中文说明：索引）
pub(crate) fn objects(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 objects
    // 函数 objects
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Objects(o) => o.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header( // 调用 header
        app, // 传入或列举 app
        pal, // 传入或列举 pal
        ui, // 传入或列举 ui
        &conn_id, // 执行语句
        "\u{25A4} 对象管理（索引 / 触发器 / 视图）", // 执行语句
    ); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    let (cur_kind, cur_table) = match &app.state.tabs[idx].kind { // 解构绑定变量
        TabKind::Objects(o) => (o.kind.clone(), o.table.clone()), // 匹配分支处理
        _ => (String::new(), String::new()), // 匹配分支处理
    }; // 匹配分支
    let list: Vec<(String, String)> = if let Some(e) = app.engines.get(&conn_id) { // 绑定变量 list
        // 变量 list
        match cur_kind.as_str() { // 模式匹配分支
            // 分支匹配
            "索引" => e.indexes(&cur_table),       // 匹配分支
            "触发器" => e.triggers_of(&cur_table), // 匹配分支
            _ => e.views_list(),                   // 匹配分支
        } // 块结束
    } else { // 否则分支
        Vec::new() // 执行语句
    }; // 语句

    let mut create = false; // 变量 create
    let mut drop_obj: Option<(String, String)> = None; // (kind_cn, name)（声明可变变量 drop_obj）
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind { // 绑定变量 d
            TabKind::Objects(o) => o, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 d
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label("类型:"); // 语句
            egui::ComboBox::from_id_source("objkind") // 字段/参数 egui
                .selected_text(d.kind.clone()) // 调用 from_id_source
                .show_ui(ui, |ui| { // 调用方法 show_ui
                    for k in ["索引", "触发器", "视图"] { // 遍历循环
                        if ui.selectable_label(d.kind == k, k).clicked() { // 条件判断
                            d.kind = k.to_string(); // 赋值 d.kind
                        } // 结束代码块
                    } // 结束代码块
                }); // 语句
            if d.kind == "索引" || d.kind == "触发器" { // 条件判断
                // 条件分支
                ui.label("表:"); // 语句
                egui::ComboBox::from_id_source("objtable") // 字段/参数 egui
                    .selected_text(if d.table.is_empty() { // 调用方法 selected_text
                        "选择表".to_string() // 执行语句
                    } else { // 否则分支
                        d.table.clone() // 执行语句
                    }) // 调用 from_id_source
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        for t in &tables { // 遍历循环
                            if ui.selectable_label(d.table == *t, t).clicked() { // 条件判断
                                d.table = t.clone(); // 赋值 d.table
                            } // 结束代码块
                        } // 结束代码块
                    }); // 语句
            } // 块结束
        }); // 语句
        ui.add_space(6.0); // 语句
        ui.label(RichText::new("现有对象").strong()); // 语句
        egui::ScrollArea::vertical() // 字段/参数 egui
            .max_height(220.0) // 调用方法 max_height
            .show(ui, |ui| { // 调用方法 show
                // 调用 vertical
                if list.is_empty() { // 条件判断
                    ui.label(RichText::new("（无）").color(pal.text_dim)); // 执行语句
                } // 条件分支
                for (name, sql) in &list { // 遍历循环
                    // 循环
                    ui.horizontal(|ui| { // 执行语句
                        // 语句
                        ui.label(RichText::new(name).strong().size(12.5)); // 语句
                        if ui.small_button("删除").clicked() { // 条件判断
                            drop_obj = Some((d.kind.clone(), name.clone())); // 赋值 drop_obj
                        } // 条件分支
                    }); // 语句
                    ui.label( // 执行语句
                        RichText::new(sql) // 执行语句
                            .monospace() // 调用方法 monospace
                            .size(11.0) // 调用方法 size
                            .color(pal.text_dim), // 调用方法 color
                    ); // 语句
                    ui.separator(); // 语句
                } // 块结束
            }); // 语句
        ui.add_space(6.0); // 语句
        ui.label(RichText::new("新建").strong()); // 语句
        egui::Grid::new("objgrid") // 字段/参数 egui
            .num_columns(2) // 调用方法 num_columns
            .spacing([10.0, 6.0]) // 调用方法 spacing
            .show(ui, |ui| { // 调用方法 show
                // 调用 new
                ui.label("名称"); // 语句
                ui.add(egui::TextEdit::singleline(&mut d.new_name).desired_width(240.0)); // 语句
                ui.end_row(); // 语句
                match d.kind.as_str() { // 模式匹配分支
                    // 分支匹配
                    "索引" => { // 匹配分支处理
                        // 匹配分支
                        ui.label("列（逗号分隔）"); // 语句
                        ui.add( // 执行语句
                            egui::TextEdit::singleline(&mut d.new_sql) // 字段/参数 egui
                                .desired_width(400.0) // 调用方法 desired_width
                                .hint_text("如 name, country"), // 调用方法 hint_text
                        ); // 语句
                        ui.end_row(); // 语句
                        ui.label(""); // 语句
                        ui.checkbox(&mut d.unique, "UNIQUE 唯一索引"); // 语句
                        ui.end_row(); // 语句
                    } // 块结束
                    "触发器" => { // 匹配分支处理
                        // 匹配分支
                        ui.label("定义 SQL"); // 语句
                        ui.add( // 执行语句
                            egui::TextEdit::multiline(&mut d.new_sql) // 字段/参数 egui
                                .code_editor() // 调用方法 code_editor
                                .desired_rows(4) // 调用方法 desired_rows
                                .desired_width(460.0) // 语句
                                .hint_text( // 调用方法 hint_text
                                    "CREATE TRIGGER trg AFTER INSERT ON customers BEGIN ... END;", // 执行语句
                                ), // 结束代码块
                        ); // 语句
                        ui.end_row(); // 语句
                    } // 块结束
                    _ => { // 匹配分支处理
                        // 匹配分支
                        ui.label("视图定义 SQL"); // 语句
                        ui.add( // 执行语句
                            egui::TextEdit::multiline(&mut d.new_sql) // 字段/参数 egui
                                .code_editor() // 调用方法 code_editor
                                .desired_rows(3) // 调用方法 desired_rows
                                .desired_width(460.0) // 语句
                                .hint_text("SELECT ... FROM ..."), // 调用方法 hint_text
                        ); // 语句
                        ui.end_row(); // 语句
                    } // 块结束
                } // 块结束
            }); // 语句
        ui.add_space(8.0); // 语句
        if ui // 条件判断
            .button( // 调用方法 button
                RichText::new("创建") // 执行语句
                    .color(pal.contrast_text(pal.accent)) // 调用方法 color
                    .background_color(pal.accent), // 调用方法 background_color
            ) // 结束代码块
            .clicked() // 调用方法 clicked
        { // 开始代码块
            create = true; // 赋值 create
        } // 条件分支
        if !d.status.is_empty() { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui.colored_label(pal.success, &d.status); // 执行语句
        } // 条件分支
    }); // 语句

    if let Some((k, name)) = drop_obj { // 模式匹配条件分支
        // 条件分支
        let sqlkind = match k.as_str() { // 绑定变量 sqlkind
            "索引" => "INDEX", // 匹配分支处理
            "触发器" => "TRIGGER", // 匹配分支处理
            _ => "VIEW", // 匹配分支处理
        }; // 变量 sqlkind
        let msg = if let Some(e) = app.engines.get(&conn_id) { // 绑定变量 msg
            // 变量 msg
            match e.drop_object(sqlkind, &name) { // 模式匹配分支
                Ok(_) => format!("已删除 {}: {}", k, name), // 返回成功结果
                Err(err) => format!("删除失败: {err}"), // 返回错误结果
            } // 分支匹配
        } else { // 否则分支
            "未连接".into() // 执行语句
        }; // 语句
        if let TabKind::Objects(o) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            o.status = msg.clone(); // 赋值 o.status
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
    if create { // 条件判断
        // 条件分支
        let (kind, table, name, sql, uniq) = match &app.state.tabs[idx].kind { // 解构绑定变量
            TabKind::Objects(o) => ( // 匹配分支处理
                o.kind.clone(), // 执行语句
                o.table.clone(), // 执行语句
                o.new_name.clone(), // 执行语句
                o.new_sql.clone(), // 执行语句
                o.unique, // 执行语句
            ), // 结束代码块
            _ => return, // 匹配分支处理
        }; // 匹配分支
        let msg = if let Some(e) = app.engines.get(&conn_id) { // 绑定变量 msg
            // 变量 msg
            if name.trim().is_empty() { // 条件判断
                "请填写名称".to_string() // 执行语句
            } // 结束代码块
            // 条件分支
            else { // 否则分支
                // 否则分支
                match kind.as_str() { // 模式匹配分支
                    // 分支匹配
                    "索引" => { // 匹配分支处理
                        // 匹配分支
                        let cols: Vec<String> = sql // 绑定变量 cols
                            .split(',') // 调用方法 split
                            .map(|s| s.trim().to_string()) // 映射转换值
                            .filter(|s| !s.is_empty()) // 按条件过滤
                            .collect(); // 变量 cols
                        match e.create_index(&name, &table, &cols, uniq) { // 模式匹配分支
                            Ok(_) => format!("已创建索引 {}", name), // 返回成功结果
                            Err(err) => format!("创建失败: {err}"), // 返回错误结果
                        } // 分支匹配
                    } // 块结束
                    "触发器" => match e.execute_ddl(&sql) { // 匹配分支处理
                        Ok(_) => format!("已创建触发器 {}", name), // 返回成功结果
                        Err(err) => format!("创建失败: {err}"), // 返回错误结果
                    }, // 匹配分支
                    _ => match e.create_view(&name, &sql) { // 匹配分支处理
                        Ok(_) => format!("已创建视图 {}", name), // 返回成功结果
                        Err(err) => format!("创建失败: {err}"), // 返回错误结果
                    }, // 匹配分支
                } // 块结束
            } // 块结束
        } else { // 否则分支
            "未连接".into() // 执行语句
        }; // 语句
        if let TabKind::Objects(o) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            o.status = msg.clone(); // 赋值 o.status
            o.new_name.clear(); // 执行语句
            o.new_sql.clear(); // 执行语句
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
} // 块结束


// ---------------- Schema Analysis ----------------（中文说明）
fn compute_schema(e: &dyn DbEngine) -> Vec<(String, String)> { // 定义函数 compute_schema
    // 函数 compute_schema
    let mut rows = Vec::new(); // 变量 rows
    let tables: Vec<String> = e // 绑定变量 tables
        .objects() // 调用方法 objects
        .into_iter() // 调用方法 into_iter
        .filter(|o| o.kind == ObjKind::Table) // 按条件过滤
        .map(|o| o.name) // 映射转换值
        .collect(); // 变量 tables
    rows.push(("数据库".into(), format!("{} 张表", tables.len()))); // 语句
    for t in &tables { // 遍历循环
        // 循环
        let cols = e.columns(t); // 变量 cols
        let idx = e.indexes(t).len(); // 变量 idx
        let pk: Vec<String> = cols // 绑定变量 pk
            .iter() // 调用方法 iter
            .filter(|c| c.pk) // 按条件过滤
            .map(|c| c.name.clone()) // 映射转换值
            .collect(); // 变量 pk
        let cnt = e.count(t); // 变量 cnt
        rows.push(( // 执行语句
            format!("表 {}", t), // 格式化字符串
            format!( // 格式化字符串
                "{} 行 · {} 列 · {} 索引 · 主键: {}", // 执行语句
                cnt, // 传入或列举 cnt
                cols.len(), // 执行语句
                idx, // 传入或列举 idx
                if pk.is_empty() { // 条件判断
                    "无".to_string() // 执行语句
                } else { // 否则分支
                    pk.join(",") // 执行语句
                } // 结束代码块
            ), // 结束代码块
        )); // 语句
        if pk.is_empty() { // 条件判断
            rows.push(( // 执行语句
                "⚠ 警告".into(), // 执行语句
                format!("表 {} 没有主键（不利于更新/复制定位）", t), // 格式化字符串
            )); // 执行语句
        } // 条件分支
        if cnt == 0 { // 条件判断
            rows.push(("提示".into(), format!("表 {} 为空", t))); // 执行语句
        } // 条件分支
    } // 块结束
    for (child, _cc, parent, pc) in e.foreign_keys() { // 遍历循环
        // 循环
        let has_idx = e // 绑定变量 has_idx
            .indexes(&child) // 调用方法 indexes
            .iter() // 调用方法 iter
            .any(|(_, sql)| sql.to_lowercase().contains(&pc.to_lowercase())); // 变量 has_idx
        if !has_idx { // 条件判断
            rows.push(( // 执行语句
                "⚠ 提示".into(), // 执行语句
                format!("外键 {}.{} -> {} 可能缺少索引", child, pc, parent), // 格式化字符串
            )); // 执行语句
        } // 条件分支
    } // 块结束
    rows // 语句
} // 块结束

pub(crate) fn schema(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 schema
    // 函数 schema
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Schema(s) => s.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2317} 模式分析（Schema Analysis）"); // 调用 header
                                                                       // auto-compute on first show（中文说明：计算）
    let need = matches!(&app.state.tabs[idx].kind, TabKind::Schema(s) if !s.computed); // 变量 need
    if need { // 条件判断
        // 条件分支
        let rows = if let Some(e) = app.engines.get(&conn_id) { // 绑定变量 rows
            compute_schema(e.as_ref()) // 调用 compute_schema
        } else { // 否则分支
            Vec::new() // 执行语句
        }; // 变量 rows
        if let TabKind::Schema(s) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            s.rows = rows; // 赋值 s.rows
            s.computed = true; // 赋值 s.computed
        } // 条件分支
    } // 块结束
    let mut re = false; // 变量 re
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let s = match &mut app.state.tabs[idx].kind { // 绑定变量 s
            TabKind::Schema(s) => s, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 s
        if ui.button("\u{1F504} 重新分析").clicked() { // 条件判断
            re = true; // 赋值 re
        } // 条件分支
        ui.add_space(6.0); // 语句
        egui::ScrollArea::vertical() // 字段/参数 egui
            .max_height(560.0) // 调用方法 max_height
            .show(ui, |ui| { // 调用方法 show
                // 调用 vertical
                egui::Grid::new("schemagrid") // 字段/参数 egui
                    .num_columns(2) // 调用方法 num_columns
                    .striped(true) // 调用方法 striped
                    .spacing([16.0, 5.0]) // 调用方法 spacing
                    .show(ui, |ui| { // 调用方法 show
                        // 调用 new
                        for (k, v) in &s.rows { // 遍历循环
                            // 循环
                            let color = if k.starts_with('⚠') { // 绑定变量 color
                                pal.danger // 执行语句
                            } else if k == "提示" { // 否则若满足条件
                                pal.text_dim // 执行语句
                            } else { // 否则分支
                                pal.text // 执行语句
                            }; // 变量 color
                            ui.label(RichText::new(k).strong().size(12.0).color( // 执行语句
                                if k.starts_with('⚠') { // 条件判断
                                    pal.danger // 执行语句
                                } else { // 否则分支
                                    pal.text // 执行语句
                                }, // 结束代码块
                            )); // 语句
                            ui.label(RichText::new(v).size(12.0).color(color)); // 语句
                            ui.end_row(); // 语句
                        } // 块结束
                    }); // 语句
            }); // 语句
    }); // 语句
    if re { // 条件判断
        // 条件分支
        let rows = if let Some(e) = app.engines.get(&conn_id) { // 绑定变量 rows
            compute_schema(e.as_ref()) // 调用 compute_schema
        } else { // 否则分支
            Vec::new() // 执行语句
        }; // 变量 rows
        if let TabKind::Schema(s) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            s.rows = rows; // 赋值 s.rows
        } // 条件分支
    } // 块结束
} // 块结束


// ---------------- Model (conceptual / logical / physical) ----------------（中文说明：模型）
pub(crate) fn model(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 model
    // 函数 model
    let mut reload = false; // 变量 reload
    let mut export_sql = false; // 变量 export_sql
    let mut compare = false; // 变量 compare
    let mut sync_db = false; // 变量 sync_db
    let mut import_sql = false; // 变量 import_sql
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Model(m) => m.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{25A6} 模型设计器"); // 调用 header
    let conns: Vec<(String, String)> = app // 绑定变量 conns
        .state.store // 调用方法 state
        .connections // 调用方法 connections
        .iter() // 调用方法 iter
        .map(|c| (c.id.clone(), c.name.clone())) // 映射转换值
        .collect(); // 变量 conns
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind { // 绑定变量 d
            TabKind::Model(m) => m, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 d
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label("视图:"); // 语句
            for v in ["概念模型", "逻辑模型", "物理模型"] { // 遍历循环
                // 循环
                if ui.selectable_label(d.view == v, v).clicked() { // 条件判断
                    d.view = v.to_string(); // 赋值 d.view
                } // 条件分支
            } // 块结束
        }); // 语句
        ui.add_space(4.0); // 语句
        ui.horizontal_wrapped(|ui| { // 执行语句
            // 语句
            if ui.button("\u{1F504} 反向工程（从数据库）").clicked() { // 条件判断
                reload = true; // 赋值 reload
            } // 条件分支
            if ui.button("\u{2B06} 导出模型为 SQL").clicked() { // 条件判断
                export_sql = true; // 赋值 export_sql
            } // 条件分支
            if ui.button("\u{1F504} 从模型同步到数据库").clicked() { // 条件判断
                sync_db = true; // 赋值 sync_db
            } // 条件分支
            if ui.button("\u{21C4} 模型对比").clicked() { // 条件判断
                compare = true; // 赋值 compare
            } // 条件分支
        }); // 语句
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label("对比目标连接:"); // 语句
            egui::ComboBox::from_id_source("cmpsel") // 字段/参数 egui
                .selected_text( // 调用方法 selected_text
                    conns // 执行语句
                        .iter() // 调用方法 iter
                        .find(|(id, _)| id == &d.cmp_conn) // 调用方法 find
                        .map(|(_, n)| n.clone()) // 映射转换值
                        .unwrap_or("选择".into()), // 调用方法 unwrap_or
                ) // 调用 from_id_source
                .show_ui(ui, |ui| { // 调用方法 show_ui
                    for (id, name) in &conns { // 遍历循环
                        if ui.selectable_label(&d.cmp_conn == id, name).clicked() { // 条件判断
                            d.cmp_conn = id.clone(); // 赋值 d.cmp_conn
                        } // 结束代码块
                    } // 结束代码块
                }); // 语句
        }); // 语句
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label("SQL 文件:"); // 语句
            ui.add(egui::TextEdit::singleline(&mut d.sql_path).desired_width(360.0)); // 语句
            if ui.button("导入 SQL 到模型").clicked() { // 条件判断
                import_sql = true; // 赋值 import_sql
            } // 条件分支
        }); // 语句
        if !d.status.is_empty() { // 条件判断
            ui.add_space(4.0); // 执行语句
            ui.colored_label(pal.success, &d.status); // 执行语句
        } // 条件分支
    }); // 语句
    ui.add_space(6.0); // 语句
    let (view, tables, fks, diff) = match &app.state.tabs[idx].kind { // 解构绑定变量
        TabKind::Model(m) => ( // 匹配分支处理
            m.view.clone(), // 执行语句
            m.tables.clone(), // 执行语句
            m.fks.clone(), // 执行语句
            m.diff.clone(), // 执行语句
        ), // 结束代码块
        _ => return, // 匹配分支处理
    }; // 匹配分支
    egui::ScrollArea::vertical() // 字段/参数 egui
        .auto_shrink([false, false]) // 调用方法 auto_shrink
        .show(ui, |ui| { // 调用方法 show
            // 调用 vertical
            for (tname, cols) in &tables { // 遍历循环
                // 循环
                egui::Frame::none() // 字段/参数 egui
                    .fill(pal.panel) // 调用方法 fill
                    .stroke(Stroke::new(1.0_f32, pal.accent)) // 调用方法 stroke
                    .rounding(egui::Rounding::same(8.0)) // 调用方法 rounding
                    .inner_margin(egui::Margin::same(10.0)) // 调用方法 inner_margin
                    .show(ui, |ui| { // 调用方法 show
                        // 调用 none
                        ui.set_width(ui.available_width().min(620.0)); // 语句
                        ui.horizontal(|ui| { // 执行语句
                            // 语句
                            ui.label(RichText::new(tname).strong().size(13.5).color(pal.accent)); // 语句
                            ui.label( // 执行语句
                                RichText::new(format!("· {} 字段", cols.len())) // 执行语句
                                    .size(11.0) // 调用方法 size
                                    .color(pal.text_dim), // 调用方法 color
                            ); // 语句
                        }); // 语句
                        ui.separator(); // 语句
                        let body = match view.as_str() { // 绑定变量 body
                            // 变量 body
                            "概念模型" => format!("实体（{} 个字段）", cols.len()), // 匹配分支
                            "物理模型" => cols.join("   \u{00B7}   "),              // 匹配分支
                            _ => cols // 匹配分支处理
                                .iter() // 调用方法 iter
                                .map(|c| { // 映射转换值
                                    c.split_whitespace() // 执行语句
                                        .next() // 调用方法 next
                                        .unwrap_or(c.as_str()) // 调用方法 unwrap_or
                                        .to_string() // 类型/字符串转换
                                }) // 结束代码块
                                .collect::<Vec<_>>() // 收集为集合
                                .join("   \u{00B7}   "), // 匹配分支
                        }; // 块结束
                        ui.add(egui::Label::new( // 执行语句
                            RichText::new(body).size(11.0).color(pal.text), // 执行语句
                        )); // 语句
                    }); // 语句
                ui.add_space(6.0); // 语句
            } // 块结束
            ui.add_space(8.0); // 语句
            if !fks.is_empty() { // 条件判断
                // 条件分支
                ui.label(RichText::new("关系 (外键)").strong()); // 语句
                for (child, cc, parent, pc) in &fks { // 遍历循环
                    // 循环
                    ui.label( // 执行语句
                        RichText::new(format!("\u{2192} {}.{}  =  {}.{}", child, cc, parent, pc)) // 赋值 RichText::new(format!...
                            .size(11.5) // 调用方法 size
                            .color(pal.text_dim), // 调用方法 color
                    ); // 语句
                } // 块结束
            } // 块结束
            if !diff.is_empty() { // 条件判断
                // 条件分支
                ui.add_space(8.0); // 语句
                ui.label(RichText::new("模型对比结果").strong()); // 语句
                for line in &diff { // 遍历循环
                    ui.label(RichText::new(line).size(11.5)); // 执行语句
                } // 循环
            } // 块结束
        }); // 语句

    if reload { // 条件判断
        // 条件分支
        let (tables, fks) = app.reload_model(&conn_id); // 调用 let
        let msg = format!("已反向工程: {} 张表", tables.len()); // 变量 msg
        if let TabKind::Model(m) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            m.tables = tables; // 赋值 m.tables
            m.fks = fks; // 赋值 m.fks
            m.status = msg.clone(); // 赋值 m.status
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
    if export_sql { // 条件判断
        // 条件分支
        let (path, tables) = match &app.state.tabs[idx].kind { // 解构绑定变量
            TabKind::Model(m) => (m.sql_path.clone(), m.tables.clone()), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 匹配分支
        let mut sql = String::from("-- 由 Navicat-RS 模型导出\n"); // 变量 sql
        for (t, cols) in &tables { // 遍历循环
            // 循环
            let defs: Vec<String> = cols // 绑定变量 defs
                .iter() // 调用方法 iter
                .map(|c| { // 映射转换值
                    // 变量 defs
                    let mut parts = c.splitn(2, ' '); // 变量 parts
                    let name = parts.next().unwrap_or("c"); // 变量 name
                    let ty = parts.next().unwrap_or("TEXT"); // 变量 ty
                    format!("  {} {}", sql::quote_ident(name), ty) // 语句
                }) // 结束代码块
                .collect(); // 语句
            sql.push_str(&format!( // 执行语句
                "CREATE TABLE {} (\n{}\n);\n", // 执行语句
                sql::quote_ident(t), // 字段/参数 sql
                defs.join(",\n") // 执行语句
            )); // 语句
        } // 块结束
        let msg = match std::fs::write(&path, &sql) { // 绑定变量 msg
            Ok(_) => format!("已导出模型 SQL -> {path}"), // 返回成功结果
            Err(e) => format!("写入失败: {e}"), // 返回错误结果
        }; // 变量 msg
        if let TabKind::Model(m) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            m.status = msg.clone(); // 赋值 m.status
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
    if compare { // 条件判断
        // 条件分支
        let (cmp, tables) = match &app.state.tabs[idx].kind { // 解构绑定变量
            TabKind::Model(m) => (m.cmp_conn.clone(), m.tables.clone()), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 匹配分支
        let other = app.reload_model(&cmp).0; // 变量 other
        let mut diff: Vec<String> = Vec::new(); // 变量 diff
        let names_a: Vec<&String> = tables.iter().map(|(t, _)| t).collect(); // 变量 names_a
        let names_b: Vec<&String> = other.iter().map(|(t, _)| t).collect(); // 变量 names_b
        for t in &names_a { // 遍历循环
            if !names_b.contains(t) { // 条件判断
                diff.push(format!("仅在源存在: 表 {}", t)); // 执行语句
            } // 结束代码块
        } // 循环
        for t in &names_b { // 遍历循环
            if !names_a.contains(t) { // 条件判断
                diff.push(format!("仅在目标存在: 表 {}", t)); // 执行语句
            } // 结束代码块
        } // 循环
        for (t, cols) in &tables { // 遍历循环
            // 循环
            if let Some((_, ocols)) = other.iter().find(|(ot, _)| ot == t) { // 模式匹配条件分支
                // 条件分支
                for c in cols { // 遍历循环
                    if !ocols.contains(c) { // 条件判断
                        diff.push(format!("表 {} 列差异(源): {}", t, c)); // 执行语句
                    } // 结束代码块
                } // 循环
                for c in ocols { // 遍历循环
                    if !cols.contains(c) { // 条件判断
                        diff.push(format!("表 {} 列差异(目标): {}", t, c)); // 执行语句
                    } // 结束代码块
                } // 循环
            } // 块结束
        } // 块结束
        if diff.is_empty() { // 条件判断
            diff.push("两个模型结构一致（表与列相同）。".into()); // 执行语句
        } // 条件分支
        if let TabKind::Model(m) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            m.diff = diff.clone(); // 赋值 m.diff
            m.status = "模型对比完成".into(); // 赋值 m.status
        } // 条件分支
    } // 块结束
    if sync_db { // 条件判断
        // 条件分支
        app.open_sync(conn_id.clone()); // 语句
    } // 块结束
    if import_sql { // 条件判断
        // 条件分支
        let path = match &app.state.tabs[idx].kind { // 绑定变量 path
            TabKind::Model(m) => m.sql_path.clone(), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 path
        let script = match std::fs::read_to_string(&path) { // 绑定变量 script
            Ok(s) => s, // 返回成功结果
            Err(e) => { // 返回错误结果
                if let TabKind::Model(m) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
                    m.status = format!("读取失败: {e}"); // 赋值 m.status
                } // 结束代码块
                return; // 返回结果
            } // 结束代码块
        }; // 变量 script
        if let Some(e) = app.engines.get(&conn_id) { // 模式匹配条件分支
            let _ = e.run_script(&script); // 绑定变量 _
        } // 条件分支
        let (tables, fks) = app.reload_model(&conn_id); // 调用 let
        let msg = format!("已导入 SQL 到模型: 现有 {} 张表", tables.len()); // 变量 msg
        if let TabKind::Model(m) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            m.tables = tables; // 赋值 m.tables
            m.fks = fks; // 赋值 m.fks
            m.status = msg.clone(); // 赋值 m.status
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
} // 块结束


// ---------------- Find in Database ----------------（中文说明：查找、数据库）
pub(crate) fn find(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 find
    // 函数 find
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Find(f) => f.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2315} 查找于数据库"); // 调用 header
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind { // 绑定变量 d
            TabKind::Find(f) => f, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 d
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label("查找内容:"); // 语句
            ui.add( // 执行语句
                egui::TextEdit::singleline(&mut d.needle) // 字段/参数 egui
                    .desired_width(320.0) // 调用方法 desired_width
                    .hint_text("在全部表的文本/数值列中搜索"), // 调用方法 hint_text
            ); // 语句
            if ui // 条件判断
                .button( // 调用方法 button
                    RichText::new("\u{1F50E} 查找") // 执行语句
                        .color(pal.contrast_text(pal.accent)) // 调用方法 color
                        .background_color(pal.accent), // 调用方法 background_color
                ) // 结束代码块
                .clicked() // 调用方法 clicked
            { // 开始代码块
                go = true; // 赋值 go
            } // 条件分支
        }); // 语句
        if !d.status.is_empty() { // 条件判断
            ui.add_space(4.0); // 执行语句
            ui.colored_label(pal.success, &d.status); // 执行语句
        } // 条件分支
        ui.add_space(4.0); // 语句
        egui::ScrollArea::both().max_height(480.0).show(ui, |ui| { // 字段/参数 egui
            // 调用 both
            egui::Grid::new("findgrid") // 字段/参数 egui
                .striped(true) // 调用方法 striped
                .num_columns(3) // 调用方法 num_columns
                .spacing([14.0, 4.0]) // 调用方法 spacing
                .show(ui, |ui| { // 调用方法 show
                    // 调用 new
                    ui.label(RichText::new("表").strong()); // 执行语句
                    ui.label(RichText::new("列").strong()); // 执行语句
                    ui.label(RichText::new("值").strong()); // 执行语句
                    ui.end_row(); // 语句
                    for (t, c, v) in &d.hits { // 遍历循环
                        ui.label(RichText::new(t).size(11.5)); // 执行语句
                        ui.label(RichText::new(c).size(11.5)); // 执行语句
                        ui.label(RichText::new(v).size(11.5)); // 执行语句
                        ui.end_row(); // 执行语句
                    } // 循环
                }); // 语句
        }); // 语句
    }); // 语句
    if go { // 条件判断
        // 条件分支
        let needle = match &app.state.tabs[idx].kind { // 绑定变量 needle
            TabKind::Find(f) => f.needle.clone(), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 needle
        let hits = if let Some(e) = app.engines.get(&conn_id) { // 绑定变量 hits
            find_in_db(e.as_ref(), &needle) // 调用 find_in_db
        } else { // 否则分支
            Vec::new() // 执行语句
        }; // 变量 hits
        let msg = format!("找到 {} 处匹配", hits.len()); // 变量 msg
        if let TabKind::Find(f) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            f.hits = hits; // 赋值 f.hits
            f.status = msg.clone(); // 赋值 f.status
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
} // 块结束
