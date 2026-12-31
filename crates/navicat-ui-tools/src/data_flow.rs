//! 数据流转工具模块：数据传输、导入导出、备份还原、数据/结构同步与数据泵。

use crate::{header, html_escape, tables_of}; // 引入模块 crate::
use egui::RichText; // 引入模块 egui::RichText
use navicat_domain::fs::same_path; // 引入模块 navicat_domain::fs::same_path
use navicat_domain::sql::{self, rename_create_table}; // 引入模块 navicat_domain::sql::
pub use navicat_domain::sql::import_json_text; // 引入模块 navicat_domain::sql::import_json_text
use navicat_domain::{Column, DbEngine, TabKind, UiDrawCtx}; // 引入模块 navicat_domain::
use navicat_ui_kit::{card, Palette}; // 引入模块 navicat_ui_kit::

// ---------------- Transfer ----------------（中文说明）
pub(crate) fn transfer(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 transfer
    // 函数 transfer
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Transfer(t) => t.src_conn.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{21C4} 数据传输"); // 调用 header
    let conns: Vec<(String, String)> = app // 绑定变量 conns
        .state.store // 调用方法 state
        .connections // 调用方法 connections
        .iter() // 调用方法 iter
        .map(|c| (c.id.clone(), c.name.clone())) // 映射转换值
        .collect(); // 变量 conns
    let tables = tables_of(app, &conn_id); // 变量 tables
                                           // reload columns when the source table changed（中文说明：加载、表）
    let need_cols = matches!(&app.state.tabs[idx].kind, TabKind::Transfer(t) if t.cols.is_empty() && !t.table.is_empty()); // 变量 need_cols
    if need_cols { // 条件判断
        // 条件分支
        let tbl = match &app.state.tabs[idx].kind { // 绑定变量 tbl
            TabKind::Transfer(t) => t.table.clone(), // 匹配分支处理
            _ => String::new(), // 匹配分支处理
        }; // 变量 tbl
        let cols: Vec<(String, bool)> = app // 绑定变量 cols
            .engines // 调用方法 engines
            .get(&conn_id) // 调用方法 get
            .map(|e| { // 映射转换值
                e.columns(&tbl) // 执行语句
                    .into_iter() // 调用方法 into_iter
                    .map(|c| (c.name, true)) // 映射转换值
                    .collect() // 收集为集合
            }) // 结束代码块
            .unwrap_or_default(); // 变量 cols
        if let TabKind::Transfer(t) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            t.cols = cols; // 赋值 t.cols
        } // 条件分支
    } // 块结束
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let t = match &mut app.state.tabs[idx].kind { // 绑定变量 t
            TabKind::Transfer(t) => t, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 t
        egui::Grid::new("trgrid") // 字段/参数 egui
            .num_columns(2) // 调用方法 num_columns
            .spacing([10.0, 8.0]) // 调用方法 spacing
            .show(ui, |ui| { // 调用方法 show
                // 调用 new
                ui.label("源表"); // 语句
                egui::ComboBox::from_id_source("trsrc") // 字段/参数 egui
                    .selected_text(if t.table.is_empty() { // 调用方法 selected_text
                        "选择表".to_string() // 执行语句
                    } else { // 否则分支
                        t.table.clone() // 执行语句
                    }) // 调用 from_id_source
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        for tb in &tables { // 遍历循环
                            if ui.selectable_label(t.table == *tb, tb).clicked() { // 条件判断
                                t.table = tb.clone(); // 赋值 t.table
                                t.dst_table = tb.clone(); // 赋值 t.dst_table
                                t.cols.clear(); // 执行语句
                            } // 结束代码块
                        } // 结束代码块
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("目标连接"); // 语句
                egui::ComboBox::from_id_source("trdst") // 字段/参数 egui
                    .selected_text( // 调用方法 selected_text
                        conns // 执行语句
                            .iter() // 调用方法 iter
                            .find(|(id, _)| id == &t.dst_conn) // 调用方法 find
                            .map(|(_, n)| n.clone()) // 映射转换值
                            .unwrap_or("选择".into()), // 调用方法 unwrap_or
                    ) // 调用 from_id_source
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        for (id, name) in &conns { // 遍历循环
                            if ui.selectable_label(&t.dst_conn == id, name).clicked() { // 条件判断
                                t.dst_conn = id.clone(); // 赋值 t.dst_conn
                            } // 结束代码块
                        } // 结束代码块
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("目标表名"); // 语句
                ui.add(egui::TextEdit::singleline(&mut t.dst_table).desired_width(240.0)); // 语句
                ui.end_row(); // 语句
                ui.label("过滤条件 (WHERE)"); // 语句
                ui.add( // 执行语句
                    egui::TextEdit::singleline(&mut t.where_clause) // 字段/参数 egui
                        .desired_width(300.0) // 调用方法 desired_width
                        .hint_text("如 country = 'China'（可留空）"), // 调用方法 hint_text
                ); // 语句
                ui.end_row(); // 语句
                ui.label("安全选项"); // 语句
                ui.checkbox(&mut t.overwrite, "允许删除并覆盖同名目标表（危险）"); // 默认拒绝覆盖
                ui.end_row(); // 语句
            }); // 语句
        ui.add_space(4.0); // 语句
        ui.label(RichText::new("字段映射（勾选要传输的列）").strong()); // 语句
        ui.horizontal_wrapped(|ui| { // 执行语句
            // 语句
            for (cname, sel) in t.cols.iter_mut() { // 遍历循环
                // 循环
                ui.checkbox(sel, cname.as_str()); // 语句
            } // 块结束
        }); // 语句
        ui.add_space(8.0); // 语句
        if ui // 条件判断
            .button( // 调用方法 button
                RichText::new("开始传输") // 执行语句
                    .color(pal.contrast_text(pal.accent)) // 调用方法 color
                    .background_color(pal.accent), // 调用方法 background_color
            ) // 结束代码块
            .clicked() // 调用方法 clicked
        { // 开始代码块
            go = true; // 赋值 go
        } // 条件分支
        if !t.status.is_empty() { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui.colored_label(pal.success, &t.status); // 执行语句
        } // 条件分支
    }); // 语句
    if go { // 条件判断
        // 条件分支
        let (src, dst, table, dst_table, cols, whr, overwrite) = match &app.state.tabs[idx].kind { // 解构绑定变量
            TabKind::Transfer(t) => ( // 匹配分支处理
                t.src_conn.clone(), // 执行语句
                t.dst_conn.clone(), // 执行语句
                t.table.clone(), // 执行语句
                t.dst_table.clone(), // 执行语句
                t.cols.clone(), // 执行语句
                t.where_clause.clone(), // 执行语句
                t.overwrite, // 执行语句
            ), // 结束代码块
            _ => return, // 匹配分支处理
        }; // 匹配分支
        app.ensure_engine(&dst); // 语句
        let selected: Vec<String> = cols // 绑定变量 selected
            .into_iter() // 调用方法 into_iter
            .filter(|(_, s)| *s) // 按条件过滤
            .map(|(c, _)| c) // 映射转换值
            .collect(); // 变量 selected
        let target_exists = app // 绑定变量 target_exists
            .engines // 调用方法 engines
            .get(&dst) // 调用方法 get
            .map(|e| !e.columns(&dst_table).is_empty()) // 映射转换值
            .unwrap_or(false); // 目标是否已有同名表
        let res = if target_exists && !overwrite { // 绑定变量 res
            // 默认阻止误删
            format!( // 格式化字符串
                "目标表 {} 已存在，已阻止覆盖；确认需要覆盖时请勾选“允许删除并覆盖同名目标表”", // 执行语句
                dst_table // 执行语句
            ) // 安全提示
        } else { // 否则分支
            // 明确允许覆盖
            do_transfer( // 调用 do_transfer
                app, &src, &dst, &table, &dst_table, &selected, &whr, overwrite, // 执行语句
            ) // 执行传输
        }; // if 结束
        if let TabKind::Transfer(t) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            t.status = res.clone(); // 赋值 t.status
        } // 条件分支
        app.log(res); // 语句
    } // 块结束
} // 块结束

fn do_transfer( // 定义函数 do_transfer
    app: &mut UiDrawCtx<'_>, // 字段/参数 app
    src: &str, // 字段/参数 src
    dst: &str, // 字段/参数 dst
    table: &str, // 字段/参数 table
    dst_table: &str, // 字段/参数 dst_table
    selected: &[String], // 字段/参数 selected
    where_clause: &str, // 泛型约束条件
    overwrite: bool, // 字段/参数 overwrite
) -> String { // 执行语句
    // 函数 do_transfer
    let dst_table = if dst_table.trim().is_empty() { // 绑定变量 dst_table
        table // 执行语句
    } else { // 否则分支
        dst_table // 执行语句
    }; // 变量 dst_table
    let (create_sql, columns, rows) = { // 解构绑定变量
        // 调用 let
        let se = match app.engines.get(src) { // 绑定变量 se
            Some(e) => e, // 构造有值选项
            None => return "源未连接".into(), // 匹配分支处理
        }; // 变量 se
        let create_sql: String = se.object_sql("table", table).unwrap_or_default(); // 语句
        let all = se.columns(table); // 变量 all
        let columns: Vec<Column> = if selected.is_empty() { // 绑定变量 columns
            // 变量 columns
            all // 语句
        } else { // 否则分支
            // 语句
            all.into_iter() // 执行语句
                .filter(|c| selected.iter().any(|s| s == &c.name)) // 按条件过滤
                .collect() // 语句
        }; // 块结束
        let whr = if where_clause.trim().is_empty() { // 绑定变量 whr
            String::new() // 执行语句
        } else { // 否则分支
            format!(" WHERE {}", where_clause) // 格式化字符串
        }; // 变量 whr
        let colsel: Vec<String> = columns.iter().map(|c| sql::quote_ident(&c.name)).collect(); // 变量 colsel
        let q = se.query_all(&format!( // 绑定变量 q
            "SELECT {} FROM {}{}", // 执行语句
            colsel.join(", "), // 执行语句
            sql::quote_ident(table), // 字段/参数 sql
            whr // 执行语句
        )); // 变量 q
        if let Some(err) = q.error { // 模式匹配条件分支
            return format!("读取源表失败: {err}"); // 返回结果
        } // 读取失败
        (create_sql, columns, q.rows) // 语句
    }; // 块结束
    let de = match app.engines.get(dst) { // 绑定变量 de
        Some(e) => e, // 构造有值选项
        None => return "目标未连接".into(), // 匹配分支处理
    }; // 变量 de
    if !overwrite && !de.columns(dst_table).is_empty() { // 条件判断
        // 防御性检查
        return "目标表已存在；未勾选覆盖选项".into(); // 阻止误删
    } // if 结束
    if let Err(e) = de.begin_immediate() { // 模式匹配条件分支
        // 开启写事务
        return format!("无法开始事务: {e}"); // 返回错误
    } // if 结束
      // create table under the target name（中文说明：创建、获取）
    let create_sql = rename_create_table(&create_sql, dst_table); // 变量 create_sql
    let result = (|| -> anyhow::Result<usize> { // 绑定变量 result
        // 事务内执行
        de.execute_ddl(&format!("DROP TABLE IF EXISTS {}", sql::quote_ident(dst_table)))?; // 删除目标
        if !create_sql.is_empty() { // 条件判断
            // 有源建表语句
            de.execute_ddl(&create_sql)?; // 创建目标表
        } // if 结束
        let colnames: Vec<String> = columns.iter().map(|c| c.name.clone()).collect(); // 变量 colnames
        let mut n = 0; // 变量 n
        for row in &rows { // 遍历循环
            // 循环
            de.insert_row(dst_table, &colnames, row)?; // 失败则整体回滚
            n += 1; // 计数
        } // 块结束
        Ok(n) // 返回写入行数
    })(); // 执行
    match result { // 模式匹配分支
        // 提交或回滚
        Ok(n) => { // 返回成功结果
            // 成功
            if let Err(e) = de.commit() { // 模式匹配条件分支
                // 提交
                let _ = de.rollback(); // 尽力回滚
                return format!("提交失败，已回滚: {e}"); // 返回错误
            } // if 结束
            format!("传输完成: {} 行 · {} 列 -> {}", n, columns.len(), dst_table) // 格式化字符串
            // 成功消息
        } // 分支结束
        Err(e) => { // 返回错误结果
            // 任一步失败
            let _ = de.rollback(); // 撤销删除/建表/写入
            format!("传输失败，已回滚: {e}") // 返回错误
        } // 分支结束
    } // match 结束
} // 块结束



// ---------------- Export ----------------（中文说明：导出、端口）
pub(crate) fn export(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 export
    // 函数 export
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Export(e) => e.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2B06} 导出向导"); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let e = match &mut app.state.tabs[idx].kind { // 绑定变量 e
            TabKind::Export(e) => e, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 e
        egui::Grid::new("exgrid") // 字段/参数 egui
            .num_columns(2) // 调用方法 num_columns
            .spacing([10.0, 8.0]) // 调用方法 spacing
            .show(ui, |ui| { // 调用方法 show
                // 调用 new
                ui.label("表"); // 语句
                egui::ComboBox::from_id_source("extable") // 字段/参数 egui
                    .selected_text(if e.table.is_empty() { // 调用方法 selected_text
                        "选择表".to_string() // 执行语句
                    } else { // 否则分支
                        e.table.clone() // 执行语句
                    }) // 调用 from_id_source
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        for t in &tables { // 遍历循环
                            if ui.selectable_label(e.table == *t, t).clicked() { // 条件判断
                                e.table = t.clone(); // 赋值 e.table
                            } // 结束代码块
                        } // 结束代码块
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("格式"); // 语句
                egui::ComboBox::from_id_source("exfmt") // 字段/参数 egui
                    .selected_text(e.format.clone()) // 调用方法 selected_text
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        // 调用 from_id_source
                        for f in ["CSV", "JSON", "SQL", "HTML"] { // 遍历循环
                            if ui.selectable_label(e.format == f, f).clicked() { // 条件判断
                                e.format = f.to_string(); // 赋值 e.format
                            } // 结束代码块
                        } // 循环
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("导出路径"); // 语句
                ui.add(egui::TextEdit::singleline(&mut e.path).desired_width(420.0)); // 语句
                ui.end_row(); // 语句
            }); // 语句
        ui.add_space(8.0); // 语句
        if ui // 条件判断
            .button( // 调用方法 button
                RichText::new("开始导出") // 执行语句
                    .color(pal.contrast_text(pal.accent)) // 调用方法 color
                    .background_color(pal.accent), // 调用方法 background_color
            ) // 结束代码块
            .clicked() // 调用方法 clicked
        { // 开始代码块
            go = true; // 赋值 go
        } // 条件分支
        if !e.status.is_empty() { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui.colored_label(pal.success, &e.status); // 执行语句
        } // 条件分支
    }); // 语句
    if go { // 条件判断
        // 条件分支
        let (table, fmt, path) = match &app.state.tabs[idx].kind { // 解构绑定变量
            TabKind::Export(e) => (e.table.clone(), e.format.clone(), e.path.clone()), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 匹配分支
        let status = do_export(app, &conn_id, &table, &fmt, &path); // 变量 status
        if let TabKind::Export(e) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            e.status = status.clone(); // 赋值 e.status
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
} // 块结束

fn do_export(app: &UiDrawCtx<'_>, conn_id: &str, table: &str, fmt: &str, path: &str) -> String { // 定义函数 do_export
    // 函数 do_export
    let e = match app.engines.get(conn_id) { // 绑定变量 e
        Some(e) => e, // 构造有值选项
        None => return "未连接".into(), // 匹配分支处理
    }; // 变量 e
    if table.is_empty() { // 条件判断
        return "请选择表".into(); // 返回结果
    } // 条件分支
    if path.trim().is_empty() { // 条件判断
        return "导出路径不能为空".into(); // 返回结果
    } // 条件分支
    if e.path() != ":memory:" // 条件判断
        && !e.path().is_empty() // 执行语句
        && same_path( // 执行语句
            std::path::Path::new(&e.path()), // 字段/参数 std
            std::path::Path::new(path), // 字段/参数 std
        ) // 结束代码块
    { // 开始代码块
        // 防止覆盖当前数据库
        return "导出路径不能是当前数据库文件".into(); // 返回错误
    } // if 结束
    let r = e.query_all(&format!("SELECT * FROM {}", sql::quote_ident(table))); // 导出需要完整结果
    if let Some(err) = &r.error { // 模式匹配条件分支
        return format!("读取失败: {err}"); // 返回结果
    } // 查询失败时不覆盖输出文件
    let content = match fmt { // 绑定变量 content
        // 变量 content
        "JSON" => { // 匹配分支处理
            // 匹配分支
            let arr: Vec<serde_json::Value> = r // 绑定变量 arr
                .rows // 调用方法 rows
                .iter() // 调用方法 iter
                .map(|row| { // 映射转换值
                    // 变量 arr
                    let mut o = serde_json::Map::new(); // 变量 o
                    for (i, c) in r.columns.iter().enumerate() { // 遍历循环
                        o.insert(c.clone(), opt_json(row.get(i).cloned().flatten())); // 执行语句
                    } // 循环
                    serde_json::Value::Object(o) // 调用 Object
                }) // 结束代码块
                .collect(); // 语句
            serde_json::to_string_pretty(&arr).unwrap_or_default() // 调用 to_string_pretty
        } // 块结束
        "SQL" => { // 匹配分支处理
            // 匹配分支
            let create: String = e.object_sql("table", table).unwrap_or_default(); // 变量 create
            let mut s = format!("{}\n\n", create); // 变量 s
            for row in &r.rows { // 遍历循环
                // 循环
                let vals: Vec<String> = row // 绑定变量 vals
                    .iter() // 调用方法 iter
                    .map(|v| match v { // 映射转换值
                        Some(s) => format!("'{}'", s.replace('\'', "''")), // 构造有值选项
                        None => "NULL".into(), // 匹配分支处理
                    }) // 结束代码块
                    .collect(); // 变量 vals
                s.push_str(&format!( // 执行语句
                    "INSERT INTO {} VALUES ({});\n", // 执行语句
                    sql::quote_ident(table), // 字段/参数 sql
                    vals.join(", ") // 执行语句
                )); // 语句
            } // 块结束
            s // 语句
        } // 块结束
        "HTML" => { // 匹配分支处理
            // 匹配分支
            let mut s = String::new(); // 变量 s
            s.push_str("<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\"><title>"); // 语句
            s.push_str(&html_escape(table)); // 语句
            s.push_str("</title><style>body{font-family:Segoe UI,Arial,sans-serif;margin:24px;}table{border-collapse:collapse;}th,td{border:1px solid #ccc;padding:6px 10px;font-size:13px;}th{background:#2e86c1;color:#fff;}tr:nth-child(even){background:#f4f6f8;}</style></head><body>"); // 语句
            s.push_str(&format!("<h2>{}</h2>", html_escape(table))); // 语句
            s.push_str("<table><thead><tr>"); // 语句
            for c in &r.columns { // 遍历循环
                s.push_str(&format!("<th>{}</th>", html_escape(c))); // 执行语句
            } // 循环
            s.push_str("</tr></thead><tbody>"); // 语句
            for row in &r.rows { // 遍历循环
                // 循环
                s.push_str("<tr>"); // 语句
                for v in row { // 遍历循环
                    s.push_str(&format!( // 执行语句
                        "<td>{}</td>", // 执行语句
                        html_escape(v.as_deref().unwrap_or("")) // 调用 html_escape
                    )); // 执行语句
                } // 循环
                s.push_str("</tr>"); // 语句
            } // 块结束
            s.push_str("</tbody></table></body></html>"); // 语句
            s // 语句
        } // 块结束
        _ => { // 匹配分支处理
            // 匹配分支
            let mut s = String::new(); // 变量 s
                                       // UTF-8 BOM so Excel opens Chinese text correctly（中文说明：打开）
            s.push('\u{FEFF}'); // 语句
            s.push_str( // 执行语句
                &r.columns // 执行语句
                    .iter() // 调用方法 iter
                    .map(|c| csv_escape(c)) // 映射转换值
                    .collect::<Vec<_>>() // 收集为集合
                    .join(","), // 调用方法 join
            ); // 语句
            s.push('\n'); // 语句
            for row in &r.rows { // 遍历循环
                // 循环
                let line: Vec<String> = row // 绑定变量 line
                    .iter() // 调用方法 iter
                    .map(|v| csv_escape(&v.clone().unwrap_or_default())) // 映射转换值
                    .collect(); // 变量 line
                s.push_str(&line.join(",")); // 语句
                s.push('\n'); // 语句
            } // 块结束
            s // 语句
        } // 块结束
    }; // 块结束
    match std::fs::write(path, content) { // 模式匹配分支
        // 分支匹配
        Ok(_) => format!("已导出 {} 行 -> {}", r.rows.len(), path), // 匹配分支
        Err(e) => format!("写入失败: {e}"),                         // 匹配分支
    } // 块结束
} // 块结束

fn csv_escape(s: &str) -> String { // 定义函数 csv_escape
    // 函数 csv_escape
    let neutralized = csv_neutralize_formula(s); // 防止 Excel/WPS 公式注入
    if neutralized.contains(',') // 条件判断
        || neutralized.contains('"') // 执行语句
        || neutralized.contains('\n') // 执行语句
        || neutralized.contains('\r') // 执行语句
    { // 开始代码块
        // 条件分支
        format!("\"{}\"", neutralized.replace('"', "\"\"")) // 语句
    } else { // 否则分支
        neutralized // 执行语句
    } // 语句
} // 块结束
fn csv_neutralize_formula(s: &str) -> String { // 定义函数 csv_neutralize_formula
    // 中和电子表格公式前缀
    let trimmed = s.trim_start_matches([' ', '\t']); // 允许前导空白后的危险字符
    let first = trimmed.chars().next(); // 首个有效字符
    let dangerous = matches!(first, Some('=' | '+' | '@' | '\t' | '\r')) // 常见公式前缀
        || (first == Some('-') && s.parse::<f64>().is_err()); // 负号不是普通数字
    if dangerous { // 条件判断
        // 需要按文本处理
        format!("'{s}") // 前导单引号让 Excel/WPS 按文本显示
    } else { // 否则分支
        // 普通值
        s.to_string() // 原样返回
    } // if 结束
} // 块结束

fn opt_json(v: Option<String>) -> serde_json::Value { // 定义函数 opt_json
    // 函数 opt_json
    match v { // 模式匹配分支
        // 分支匹配
        Some(s) => { // 构造有值选项
            // 匹配分支
            if let Ok(i) = s.parse::<i64>() { // 模式匹配条件分支
                serde_json::Value::from(i) // 字段/参数 serde_json
            } // 结束代码块
            // 条件分支
            else if let Ok(f) = s.parse::<f64>() { // 否则若满足条件
                serde_json::Value::from(f) // 字段/参数 serde_json
            } // 结束代码块
            // 条件分支
            else { // 否则分支
                serde_json::Value::from(s) // 字段/参数 serde_json
            } // 否则分支
        } // 块结束
        None => serde_json::Value::Null, // 匹配分支
    } // 块结束
} // 块结束


// ---------------- Import ----------------（中文说明：导入、端口）
pub(crate) fn import(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 import
    // 函数 import
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Import(i) => i.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{2B07} 导入向导"); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind { // 绑定变量 d
            TabKind::Import(i) => i, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 d
        egui::Grid::new("imgrid") // 字段/参数 egui
            .num_columns(2) // 调用方法 num_columns
            .spacing([10.0, 8.0]) // 调用方法 spacing
            .show(ui, |ui| { // 调用方法 show
                // 调用 new
                ui.label("目标表"); // 语句
                egui::ComboBox::from_id_source("imtable") // 字段/参数 egui
                    .selected_text(if d.table.is_empty() { // 调用方法 selected_text
                        "选择表(需已存在)".to_string() // 执行语句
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
                ui.end_row(); // 语句
                ui.label("格式"); // 语句
                egui::ComboBox::from_id_source("imfmt") // 字段/参数 egui
                    .selected_text(d.format.clone()) // 调用方法 selected_text
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        // 调用 from_id_source
                        for f in ["CSV", "JSON", "SQL"] { // 遍历循环
                            if ui.selectable_label(d.format == f, f).clicked() { // 条件判断
                                d.format = f.to_string(); // 赋值 d.format
                            } // 结束代码块
                        } // 循环
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("文件路径"); // 语句
                ui.add( // 执行语句
                    egui::TextEdit::singleline(&mut d.path) // 字段/参数 egui
                        .desired_width(420.0) // 调用方法 desired_width
                        .hint_text("文件路径：CSV 首行为列名；JSON 为对象数组；SQL 为可执行脚本"), // 调用方法 hint_text
                ); // 语句
                ui.end_row(); // 语句
            }); // 语句
        ui.add_space(8.0); // 语句
        if ui // 条件判断
            .button( // 调用方法 button
                RichText::new("开始导入") // 执行语句
                    .color(pal.contrast_text(pal.accent)) // 调用方法 color
                    .background_color(pal.accent), // 调用方法 background_color
            ) // 结束代码块
            .clicked() // 调用方法 clicked
        { // 开始代码块
            go = true; // 赋值 go
        } // 条件分支
        if !d.status.is_empty() { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui.colored_label(pal.success, &d.status); // 执行语句
        } // 条件分支
    }); // 语句
    if go { // 条件判断
        // 条件分支
        let (table, path, fmt) = match &app.state.tabs[idx].kind { // 解构绑定变量
            TabKind::Import(i) => (i.table.clone(), i.path.clone(), i.format.clone()), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 匹配分支
        let status = do_import(app, &conn_id, &table, &path, &fmt); // 变量 status
        if let TabKind::Import(i) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            i.status = status.clone(); // 赋值 i.status
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
} // 块结束

fn do_import(app: &UiDrawCtx<'_>, conn_id: &str, table: &str, path: &str, fmt: &str) -> String { // 定义函数 do_import
    // 函数 do_import
    const MAX_IMPORT_BYTES: u64 = 128 * 1024 * 1024; // 限制单次导入文件大小，避免老设备内存耗尽
    let e = match app.engines.get(conn_id) { // 绑定变量 e
        Some(e) => e, // 构造有值选项
        None => return "未连接".into(), // 匹配分支处理
    }; // 变量 e
    match std::fs::metadata(path) { // 模式匹配分支
        // 读取文件元数据
        Ok(meta) if meta.len() > MAX_IMPORT_BYTES => { // 返回成功结果
            return format!( // 返回结果
                "文件过大（{} MiB），单次导入上限为 128 MiB", // 执行语句
                meta.len() / 1024 / 1024 // 执行语句
            ) // 结束代码块
        } // 拒绝超大文件
        Err(err) => return format!("读取失败: {err}"), // 文件不可读
        _ => {}                                        // 大小合法
    } // match 结束
    let content = match std::fs::read_to_string(path) { // 绑定变量 content
        Ok(c) => c, // 返回成功结果
        Err(err) => return format!("读取失败: {err}"), // 返回错误结果
    }; // 变量 content
    match fmt { // 模式匹配分支
        // 分支匹配
        "SQL" => { // 匹配分支处理
            // 匹配分支
            let results = e.run_script_atomic(&content); // 整段脚本失败时整体回滚
            let errs = results.iter().filter(|r| r.error.is_some()).count(); // 变量 errs
            if let Some(first) = results.iter().find(|r| r.error.is_some()) { // 模式匹配条件分支
                // 条件分支
                return format!( // 返回结果
                    "SQL 导入失败，已回滚：{} 条语句，{} 条出错：{}", // 执行语句
                    results.len(), // 执行语句
                    errs, // 传入或列举 errs
                    first.error.clone().unwrap_or_default() // 执行语句
                ); // 返回
            } // 块结束
            format!("SQL 导入完成: {} 条语句", results.len()) // 语句
        } // 块结束
        "JSON" => { // 匹配分支处理
            // 匹配分支
            if table.is_empty() { // 条件判断
                return "请选择目标表".into(); // 返回结果
            } // 条件分支
            match import_json_text(e.as_ref(), table, &content) { // 模式匹配分支
                // 分支匹配
                Ok(n) => format!("JSON 导入完成: {} 行 -> {}", n, table), // 匹配分支
                Err(err) => err,                                          // 匹配分支
            } // 块结束
        } // 块结束
        _ => { // 匹配分支处理
            // 匹配分支
            if table.is_empty() { // 条件判断
                return "请选择目标表".into(); // 返回结果
            } // 条件分支
            let mut rdr = csv::ReaderBuilder::new() // 声明可变变量 rdr
                .has_headers(true) // 调用方法 has_headers
                .flexible(true) // 调用方法 flexible
                .from_reader(content.as_bytes()); // 使用标准 CSV 解析器
            let header: Vec<String> = match rdr.headers() { // 绑定变量 header
                // 读取表头
                Ok(h) => h // 返回成功结果
                    .iter() // 调用方法 iter
                    .enumerate() // 调用方法 enumerate
                    .map(|(i, s)| { // 映射转换值
                        // 处理 BOM 与空白
                        let s = if i == 0 { // 绑定变量 s
                            s.trim_start_matches('\u{FEFF}') // 执行语句
                        } else { // 否则分支
                            s // 执行语句
                        }; // 首列去 BOM
                        s.trim().to_string() // 去空白
                    }) // 结束代码块
                    .collect(), // 收集表头
                Err(err) => return format!("CSV 表头解析失败: {err}"), // 错误
            }; // match 结束
            if header.is_empty() || header.iter().all(|h| h.is_empty()) { // 条件判断
                return "空文件或表头为空".into(); // 返回结果
            } // 空文件
            if let Err(err) = e.begin_immediate() { // 模式匹配条件分支
                return format!("无法开始事务: {err}"); // 返回结果
            } // 批量导入事务
            let mut n = 0; // 变量 n
            for (line_no, record) in rdr.records().enumerate() { // 遍历循环
                // 逐条解析（支持引号内换行）
                let record = match record { // 绑定变量 record
                    // 解析结果
                    Ok(r) => r, // 成功
                    Err(err) => { // 返回错误结果
                        // 失败
                        let _ = e.rollback(); // 回滚已导入行
                        return format!("CSV 第 {} 行解析失败: {err}", line_no + 2); // 返回结果
                        // 返回行号
                    } // 分支结束
                }; // match 结束
                if record.iter().all(|v| v.is_empty()) { // 条件判断
                    continue; // 跳过本轮继续循环
                } // 跳过空行
                let vals: Vec<Option<String>> = header // 绑定变量 vals
                    .iter() // 调用方法 iter
                    .enumerate() // 调用方法 enumerate
                    .map(|(i, _)| { // 映射转换值
                        // 按表头对齐
                        record // 执行语句
                            .get(i) // 调用方法 get
                            .map(|v| v.to_string()) // 映射转换值
                            .filter(|v| !v.is_empty()) // 空字符串按 NULL
                    }) // 结束代码块
                    .collect(); // 收集值
                if let Err(err) = e.insert_row(table, &header, &vals) { // 模式匹配条件分支
                    // 写入
                    let _ = e.rollback(); // 整批回滚
                    return format!("CSV 第 {} 行导入失败: {err}", line_no + 2); // 返回错误
                } // if 结束
                n += 1; // 计数
            } // 块结束
            if let Err(err) = e.commit() { // 模式匹配条件分支
                // 提交
                let _ = e.rollback(); // 尽力回滚
                return format!("CSV 导入提交失败，已回滚: {err}"); // 返回错误
            } // if 结束
            format!("导入完成: {} 行 -> {}", n, table) // 语句
        } // 块结束
    } // 块结束
} // 块结束

// ---------------- Backup ----------------（中文说明）
pub(crate) fn backup(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 backup
    // 函数 backup
    let mut do_backup = false; // 变量 do_backup
    let mut do_restore = false; // 变量 do_restore
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Backup(b) => b.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F4BE} 备份 / 还原"); // 调用 header
    let dbfile = app // 绑定变量 dbfile
        .conn(&conn_id) // 调用方法 conn
        .map(|c| c.sqlite_path.clone()) // 映射转换值
        .unwrap_or_default(); // 变量 dbfile
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let b = match &mut app.state.tabs[idx].kind { // 绑定变量 b
            TabKind::Backup(b) => b, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 b
        ui.label(format!( // 执行语句
            "数据库文件: {}", // 执行语句
            if dbfile.is_empty() { // 条件判断
                "内存库（示例，支持 VACUUM INTO 备份）" // 执行语句
            } else { // 否则分支
                &dbfile // 执行语句
            } // 结束代码块
        )); // 语句
        ui.add_space(6.0); // 语句
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label("备份/还原路径:"); // 语句
            ui.add(egui::TextEdit::singleline(&mut b.path).desired_width(420.0)); // 执行语句
            // 语句
        }); // 语句
        ui.add_space(8.0); // 语句
        ui.horizontal(|ui| { // 执行语句
            // 语句
            if ui // 条件判断
                .button( // 调用方法 button
                    RichText::new("备份到文件") // 执行语句
                        .color(pal.contrast_text(pal.accent)) // 调用方法 color
                        .background_color(pal.accent), // 调用方法 background_color
                ) // 结束代码块
                .clicked() // 调用方法 clicked
            { // 开始代码块
                do_backup = true; // 赋值 do_backup
            } // 条件分支
            if ui.button("从文件还原").clicked() { // 条件判断
                do_restore = true; // 赋值 do_restore
            } // 条件分支
        }); // 语句
        if !b.status.is_empty() { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui.colored_label(pal.success, &b.status); // 执行语句
        } // 条件分支
    }); // 语句
    let path = match &app.state.tabs[idx].kind { // 绑定变量 path
        TabKind::Backup(b) => b.path.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 path
    if do_backup { // 条件判断
        // 条件分支
        // Works for both file and in-memory databases via VACUUM INTO (consistent snapshot).（中文说明：数据库、文件）
        let status = if let Some(e) = app.engines.get(&conn_id) { // 绑定变量 status
            // 变量 status
            match e.vacuum_into(&path) { // 模式匹配分支
                Ok(_) => format!("已备份 -> {path}"), // 返回成功结果
                Err(err) => format!("备份失败: {err}"), // 返回错误结果
            } // 分支匹配
        } else { // 否则分支
            "未连接".into() // 执行语句
        }; // 语句
        if let TabKind::Backup(b) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            b.status = status.clone(); // 赋值 b.status
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
    if do_restore { // 条件判断
        // 条件分支
        let status = if dbfile.is_empty() { // 绑定变量 status
            // 内存库
            restore_into_memory(app, &conn_id, &path) // 使用 SQLite 在线备份 API
        } else { // 否则分支
            // 文件库
            restore_file_db(app, &conn_id, &dbfile, &path) // 校验后原子替换
        }; // 块结束
        if let TabKind::Backup(b) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            b.status = status.clone(); // 赋值 b.status
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
} // 块结束

fn restore_into_memory(app: &mut UiDrawCtx<'_>, conn_id: &str, path: &str) -> String { // 定义函数 restore_into_memory
    if !app.engines.contains_key(conn_id) { // 条件判断
        return "未连接".into(); // 返回结果
    } // 结束代码块
    match app.services.restore_into_memory(path) { // 模式匹配分支
        Ok(restored) => { // 返回成功结果
            app.engines.insert(conn_id.to_string(), restored); // 执行语句
            format!("已从 {} 还原（内存库，SQLite 在线备份）", path) // 格式化字符串
        } // 结束代码块
        Err(msg) => msg, // 返回错误结果
    } // 结束代码块
} // 结束代码块

fn restore_file_db(app: &mut UiDrawCtx<'_>, conn_id: &str, dbfile: &str, backup_path: &str) -> String { // 定义函数 restore_file_db
    // 校验并安全还原文件库
    let src = std::path::Path::new(backup_path); // 备份源
    let dst = std::path::Path::new(dbfile); // 当前数据库
    if !src.is_file() { // 条件判断
        return format!("备份文件不存在: {backup_path}"); // 返回结果
    } // 检查存在
    if same_path(src, dst) { // 条件判断
        // 同路径会截断数据库
        return "备份路径与当前数据库是同一个文件，已拒绝还原".into(); // 阻止自覆盖
    } // if 结束
    let check = match app.services.open_read_only_engine(backup_path) { // 绑定变量 check
        // 只读校验备份，不修改源文件
        Ok(c) => c,                                                          // 成功
        Err(err) => return format!("备份文件不是有效 SQLite 数据库: {err}"), // 失败
    }; // match 结束
    if !check.integrity_check().to_lowercase().contains("ok") { // 条件判断
        // 完整性检查
        return "备份完整性检查失败，未执行还原".into(); // 中止
    } // if 结束
    drop(check); // 关闭校验连接
    let safety = format!("{dbfile}.before-restore"); // 当前库安全快照
    if let Some(e) = app.engines.get(conn_id) { // 模式匹配条件分支
        // 当前引擎
        e.wal_checkpoint_truncate(); // 尽力把 WAL 合并回主库
        if let Err(err) = e.vacuum_into(&safety) { // 模式匹配条件分支
            // 先备份当前库
            return format!("还原前备份失败，已中止: {err}"); // 不冒险
        } // if 结束
    } // if 结束
    app.engines.remove(conn_id); // 关闭当前连接
    let stamp = std::time::SystemTime::now() // 绑定变量 stamp
        .duration_since(std::time::UNIX_EPOCH) // 调用方法 duration_since
        .map(|d| d.as_nanos()) // 映射转换值
        .unwrap_or(0); // 唯一后缀
    let mut sidecars = match move_database_sidecars(dst, &stamp) { // 声明可变变量 sidecars
        // 移走旧 WAL/SHM/journal
        Ok(v) => v, // 成功
        Err(err) => { // 返回错误结果
            // 失败
            app.ensure_engine(conn_id); // 恢复连接
            return format!("无法隔离旧数据库日志，已中止还原: {err}"); // 返回错误
        } // 分支结束
    }; // match 结束
    let tmp = dst.with_file_name(format!( // 绑定变量 tmp
        ".{}.restore-{stamp}", // 执行语句
        dst.file_name() // 执行语句
            .and_then(|s| s.to_str()) // 映射转换值
            .unwrap_or("navicat-rs.sqlite") // 调用方法 unwrap_or
    )); // 临时文件
    let result = (|| -> Result<(), String> { // 绑定变量 result
        // 复制并原子替换
        std::fs::copy(src, &tmp).map_err(|e| e.to_string())?; // 复制到临时文件
        let f = std::fs::OpenOptions::new() // 绑定变量 f
            .write(true) // 调用方法 write
            .open(&tmp) // 调用方法 open
            .map_err(|e| e.to_string())?; // 打开临时文件
        f.sync_all().map_err(|e| e.to_string())?; // 落盘
        drop(f); // 关闭
        let tmp_text = tmp.to_string_lossy().to_string(); // 临时文件路径
        let verify = app.services.open_read_only_engine(&tmp_text) // 绑定变量 verify
            .map_err(|e| e.to_string())?; // 只读校验临时副本
        if !verify.integrity_check().to_lowercase().contains("ok") { // 条件判断
            return Err("临时副本完整性检查失败".into()); // 返回结果
        } // 校验
        drop(verify); // 关闭
        app.services.replace_file(&tmp, dst).map_err(|e| e.to_string())?; // 原子替换
        app.services.restrict_file_permissions(dst); // 数据库文件仅当前用户可读写
        Ok(()) // 成功
    })(); // 执行
    if let Err(err) = result { // 模式匹配条件分支
        // 失败
        let _ = std::fs::remove_file(&tmp); // 清理临时文件
        restore_database_sidecars(&sidecars); // 放回旧的伴随文件
        app.ensure_engine(conn_id); // 重新打开原库
        return format!("还原失败，原数据库保持不变: {err}"); // 返回错误
    } // if 结束
    for (_, moved) in sidecars.drain(..) { // 遍历循环
        let _ = std::fs::remove_file(moved); // 绑定变量 _
    } // 新库已落地，旧伴随文件只保留安全快照中的内容
    if !app.ensure_engine(conn_id) { // 条件判断
        // 新库无法打开
        app.engines.remove(conn_id); // 清理
        let recover = (|| -> Result<(), String> { // 绑定变量 recover
            // 从安全快照恢复
            let tmp2 = dst.with_file_name(format!( // 绑定变量 tmp2
                ".{}.recover-{stamp}", // 执行语句
                dst.file_name() // 执行语句
                    .and_then(|s| s.to_str()) // 映射转换值
                    .unwrap_or("navicat-rs.sqlite") // 调用方法 unwrap_or
            )); // 恢复临时文件
            std::fs::copy(&safety, &tmp2).map_err(|e| e.to_string())?; // 复制安全快照
            app.services.replace_file(&tmp2, dst).map_err(|e| e.to_string())?; // 替换
            app.services.restrict_file_permissions(dst); // 收紧权限
            Ok(()) // 成功
        })(); // 执行
        let _ = app.ensure_engine(conn_id); // 再打开
        return match recover { // 返回结果
            // 返回恢复结果
            Ok(_) => "还原后的数据库无法打开，已自动恢复还原前快照".into(), // 恢复成功
            Err(err) => format!("还原后的数据库无法打开，自动恢复也失败: {err}；快照位于 {safety}"), // 恢复失败
        }; // match 结束
    } // if 结束
    format!("已从 {} 还原；还原前快照: {}", backup_path, safety) // 成功消息
} // 函数结束

fn move_database_sidecars( // 定义函数 move_database_sidecars
    dst: &std::path::Path, // 字段/参数 dst
    stamp: &u128, // 字段/参数 stamp
) -> Result<Vec<(std::path::PathBuf, std::path::PathBuf)>, String> { // 执行语句
    // 隔离 SQLite 伴随文件
    let parent = dst.parent().unwrap_or_else(|| std::path::Path::new(".")); // 目标目录
    let base = dst // 绑定变量 base
        .file_name() // 调用方法 file_name
        .and_then(|s| s.to_str()) // 映射转换值
        .unwrap_or("navicat-rs.sqlite"); // 目标文件名
    let mut moved = Vec::new(); // 已移动文件
    for (index, suffix) in ["-wal", "-shm", "-journal"].iter().enumerate() { // 遍历循环
        // SQLite 可能生成的副作用文件
        let sidecar = std::path::PathBuf::from(format!("{}{suffix}", dst.to_string_lossy())); // 原路径
        if !sidecar.is_file() { // 条件判断
            continue; // 跳过本轮继续循环
        } // 不存在则跳过
        let backup = parent.join(format!(".{base}.sidecar-{stamp}-{index}")); // 唯一备份路径
        if let Err(err) = std::fs::rename(&sidecar, &backup) { // 模式匹配条件分支
            // 移走旧文件
            restore_database_sidecars(&moved); // 恢复已移动文件
            return Err(format!("{}: {err}", sidecar.display())); // 返回错误
        } // if 结束
        moved.push((sidecar, backup)); // 记录移动
    } // for 结束
    Ok(moved) // 返回移动集合
} // 函数结束

fn restore_database_sidecars(moved: &[(std::path::PathBuf, std::path::PathBuf)]) { // 定义函数 restore_database_sidecars
    // 还原伴随文件
    for (original, backup) in moved.iter().rev() { // 遍历循环
        // 逆序恢复
        let _ = std::fs::rename(backup, original); // 尽力放回
    } // for 结束
} // 函数结束


// ---------------- Data / Structure Synchronization ----------------（中文说明）
pub(crate) fn sync(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 sync
    // 函数 sync
    let mut analyze = false; // 变量 analyze
    let mut run = false; // 变量 run
    let src = match &app.state.tabs[idx].kind { // 绑定变量 src
        TabKind::Sync(s) => s.src_conn.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 src
    header(app, pal, ui, &src, "\u{21CB} 同步（数据 / 结构）"); // 调用 header
    let conns: Vec<(String, String)> = app // 绑定变量 conns
        .state.store // 调用方法 state
        .connections // 调用方法 connections
        .iter() // 调用方法 iter
        .map(|c| (c.id.clone(), c.name.clone())) // 映射转换值
        .collect(); // 变量 conns
    let tables = tables_of(app, &src); // 变量 tables
    let src_name = conns // 绑定变量 src_name
        .iter() // 调用方法 iter
        .find(|(id, _)| id == &src) // 调用方法 find
        .map(|(_, n)| n.clone()) // 映射转换值
        .unwrap_or_default(); // 变量 src_name
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let s = match &mut app.state.tabs[idx].kind { // 绑定变量 s
            TabKind::Sync(s) => s, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 s
        egui::Grid::new("sygrid") // 字段/参数 egui
            .num_columns(2) // 调用方法 num_columns
            .spacing([10.0, 8.0]) // 调用方法 spacing
            .show(ui, |ui| { // 调用方法 show
                // 调用 new
                ui.label("源连接"); // 语句
                ui.label(&src_name); // 语句
                ui.end_row(); // 语句
                ui.label("目标连接"); // 语句
                egui::ComboBox::from_id_source("sydst") // 字段/参数 egui
                    .selected_text( // 调用方法 selected_text
                        conns // 执行语句
                            .iter() // 调用方法 iter
                            .find(|(id, _)| id == &s.dst_conn) // 调用方法 find
                            .map(|(_, n)| n.clone()) // 映射转换值
                            .unwrap_or("选择".into()), // 调用方法 unwrap_or
                    ) // 调用 from_id_source
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        for (id, name) in &conns { // 遍历循环
                            if ui.selectable_label(&s.dst_conn == id, name).clicked() { // 条件判断
                                s.dst_conn = id.clone(); // 赋值 s.dst_conn
                            } // 结束代码块
                        } // 结束代码块
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("表"); // 语句
                egui::ComboBox::from_id_source("sytable") // 字段/参数 egui
                    .selected_text(if s.table.is_empty() { // 调用方法 selected_text
                        "选择表".to_string() // 执行语句
                    } else { // 否则分支
                        s.table.clone() // 执行语句
                    }) // 调用 from_id_source
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        for t in &tables { // 遍历循环
                            if ui.selectable_label(s.table == *t, t).clicked() { // 条件判断
                                s.table = t.clone(); // 赋值 s.table
                            } // 结束代码块
                        } // 结束代码块
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("模式"); // 语句
                egui::ComboBox::from_id_source("symode") // 字段/参数 egui
                    .selected_text(s.mode.clone()) // 调用 from_id_source
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        for m in ["数据同步", "结构同步"] { // 遍历循环
                            if ui.selectable_label(s.mode == m, m).clicked() { // 条件判断
                                s.mode = m.to_string(); // 赋值 s.mode
                            } // 结束代码块
                        } // 结束代码块
                    }); // 语句
                ui.end_row(); // 语句
            }); // 语句
        ui.add_space(8.0); // 语句
        ui.horizontal(|ui| { // 执行语句
            // 语句
            if ui.button("分析差异").clicked() { // 条件判断
                analyze = true; // 赋值 analyze
            } // 条件分支
            if ui // 条件判断
                .button( // 调用方法 button
                    RichText::new("执行同步") // 执行语句
                        .color(pal.contrast_text(pal.accent)) // 调用方法 color
                        .background_color(pal.accent), // 调用方法 background_color
                ) // 结束代码块
                .clicked() // 调用方法 clicked
            { // 开始代码块
                run = true; // 赋值 run
            } // 条件分支
        }); // 语句
        if !s.status.is_empty() { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui.colored_label(pal.success, &s.status); // 执行语句
        } // 条件分支
        if !s.diff.is_empty() { // 条件判断
            // 条件分支
            ui.add_space(8.0); // 语句
            ui.label(RichText::new("差异清单").strong()); // 语句
            egui::ScrollArea::vertical() // 字段/参数 egui
                .max_height(200.0) // 调用方法 max_height
                .show(ui, |ui| { // 调用方法 show
                    // 调用 vertical
                    for d in &s.diff { // 遍历循环
                        ui.label(RichText::new(format!("\u{2022} {}", d)).size(12.0)); // 执行语句
                    } // 循环
                }); // 语句
        } // 块结束
    }); // 语句
    if analyze { // 条件判断
        // 条件分支
        let (dst, table, mode) = match &app.state.tabs[idx].kind { // 解构绑定变量
            TabKind::Sync(s) => (s.dst_conn.clone(), s.table.clone(), s.mode.clone()), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 匹配分支
        let (status, diff) = analyze_sync(app, &src, &dst, &table, &mode); // 调用 let
        if let TabKind::Sync(s) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            s.status = status; // 赋值 s.status
            s.diff = diff; // 赋值 s.diff
        } // 条件分支
    } // 块结束
    if run { // 条件判断
        // 条件分支
        let (dst, table, mode) = match &app.state.tabs[idx].kind { // 解构绑定变量
            TabKind::Sync(s) => (s.dst_conn.clone(), s.table.clone(), s.mode.clone()), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 匹配分支
        app.ensure_engine(&dst); // 语句
        let (status, diff) = do_sync(app, &src, &dst, &table, &mode); // 调用 let
        if let TabKind::Sync(s) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            s.status = status.clone(); // 赋值 s.status
            if !diff.is_empty() { // 条件判断
                s.diff = diff; // 赋值 s.diff
            } // 结束代码块
        } // 条件分支
        app.log(status); // 语句
    } // 块结束
} // 块结束

fn table_create_sql(e: &dyn DbEngine, table: &str) -> String { // 定义函数 table_create_sql
    e.object_sql("table", table).unwrap_or_default() // 执行语句
} // 结束代码块

fn analyze_sync( // 定义函数 analyze_sync
    app: &UiDrawCtx<'_>, // 字段/参数 app
    src: &str, // 字段/参数 src
    dst: &str, // 字段/参数 dst
    table: &str, // 字段/参数 table
    mode: &str, // 字段/参数 mode
) -> (String, Vec<String>) { // 执行语句
    // 函数 analyze_sync
    if table.is_empty() { // 条件判断
        return ("请选择表".into(), Vec::new()); // 返回结果
    } // 条件分支
    let se = match app.engines.get(src) { // 绑定变量 se
        Some(e) => e, // 构造有值选项
        None => return ("源未连接".into(), Vec::new()), // 匹配分支处理
    }; // 变量 se
    let de = match app.engines.get(dst) { // 绑定变量 de
        Some(e) => e, // 构造有值选项
        None => return ("目标未连接".into(), Vec::new()), // 匹配分支处理
    }; // 变量 de
    let mut diff = Vec::new(); // 变量 diff
    if mode == "结构同步" { // 条件判断
        // 条件分支
        let sc = se.columns(table); // 变量 sc
        let dc = de.columns(table); // 变量 dc
        if dc.is_empty() { // 条件判断
            // 条件分支
            diff.push(format!("目标缺少表 {}，将按源结构创建", table)); // 语句
        } else { // 否则分支
            // 语句
            for c in &sc { // 遍历循环
                if !dc.iter().any(|d| d.name == c.name) { // 条件判断
                    diff.push(format!("目标缺少列: {} {}", c.name, c.decl_type)); // 执行语句
                } // 结束代码块
            } // 循环
            for d in &dc { // 遍历循环
                if !sc.iter().any(|c| c.name == d.name) { // 条件判断
                    diff.push(format!( // 执行语句
                        "目标多出列: {} {}（不会删除）", // 执行语句
                        d.name, d.decl_type // 执行语句
                    )); // 执行语句
                } // 结束代码块
            } // 循环
        } // 块结束
    } else { // 否则分支
        // 语句
        let sn = se.count(table); // 变量 sn
        let dn = if de.columns(table).is_empty() { // 绑定变量 dn
            0 // 执行语句
        } else { // 否则分支
            de.count(table) // 执行语句
        }; // 变量 dn
        diff.push(format!("源 {} 行 / 目标 {} 行", sn, dn)); // 语句
    } // 块结束
    if diff.is_empty() { // 条件判断
        diff.push("无差异".into()); // 执行语句
    } // 条件分支
    (format!("分析完成：{} 项", diff.len()), diff) // 语句
} // 块结束

fn do_sync( // 定义函数 do_sync
    app: &mut UiDrawCtx<'_>, // 字段/参数 app
    src: &str, // 字段/参数 src
    dst: &str, // 字段/参数 dst
    table: &str, // 字段/参数 table
    mode: &str, // 字段/参数 mode
) -> (String, Vec<String>) { // 执行语句
    // 函数 do_sync
    if table.is_empty() { // 条件判断
        return ("请选择表".into(), Vec::new()); // 返回结果
    } // 条件分支
    let (create_sql, src_cols, src_rows) = { // 解构绑定变量
        // 调用 let
        let se = match app.engines.get(src) { // 绑定变量 se
            Some(e) => e, // 构造有值选项
            None => return ("源未连接".into(), Vec::new()), // 匹配分支处理
        }; // 变量 se
        let q = se.query_all(&format!("SELECT * FROM {}", sql::quote_ident(table))); // 同步需要完整结果
        if let Some(err) = q.error { // 模式匹配条件分支
            return (format!("读取源表失败: {err}"), Vec::new()); // 返回结果
        } // 读取失败
        (table_create_sql(se.as_ref(), table), se.columns(table), q.rows) // 返回源结构与数据
    }; // 块结束
    let de = match app.engines.get(dst) { // 绑定变量 de
        Some(e) => e, // 构造有值选项
        None => return ("目标未连接".into(), Vec::new()), // 匹配分支处理
    }; // 变量 de
    let dst_exists = !de.columns(table).is_empty(); // 变量 dst_exists
    let mut diff = Vec::new(); // 变量 diff
    if let Err(e) = de.begin_immediate() { // 模式匹配条件分支
        return (format!("无法开始事务: {e}"), diff); // 返回结果
    } // 开始写入事务
    let result = (|| -> anyhow::Result<(String, Vec<String>)> { // 绑定变量 result
        // 事务内完成全部结构或数据变更
        if !dst_exists { // 条件判断
            // 目标表不存在
            if create_sql.is_empty() { // 条件判断
                anyhow::bail!("无法读取源建表语句"); // 立即返回错误
            } // 缺少建表语句
            de.execute_ddl(&create_sql)?; // 创建目标表
            diff.push(format!("已在目标创建表 {}", table)); // 记录
        } // if 结束
        if mode == "结构同步" { // 条件判断
            // 仅同步结构
            let old = de.columns(table); // 目标现有列
            let mut added = 0; // 新增列数
            for c in &src_cols { // 遍历循环
                // 遍历源列
                if !old.iter().any(|o| o.name == c.name) { // 条件判断
                    // 目标缺少该列
                    let mut d = format!( // 声明可变变量 d
                        "ALTER TABLE {} ADD COLUMN {} {}", // 执行语句
                        sql::quote_ident(table), // 字段/参数 sql
                        sql::quote_ident(&c.name), // 字段/参数 sql
                        if c.decl_type.is_empty() { // 条件判断
                            "TEXT" // 执行语句
                        } else { // 否则分支
                            &c.decl_type // 执行语句
                        } // 结束代码块
                    ); // 构造 ALTER
                    if let Some(def) = &c.default { // 模式匹配条件分支
                        if !def.is_empty() { // 条件判断
                            d.push_str(&format!(" DEFAULT {}", def)); // 执行语句
                        } // 结束代码块
                    } // 默认值
                    de.execute_ddl(&d)?; // 失败则回滚全部结构变更
                    added += 1; // 计数
                    diff.push(format!("新增列: {} {}", c.name, c.decl_type)); // 记录
                } // if 结束
            } // for 结束
            return Ok(( // 返回结果
                format!("结构同步完成：新增 {} 列", added), // 格式化字符串
                std::mem::take(&mut diff), // 字段/参数 std
            )); // 返回结构同步结果
        } // if 结束
        let names: Vec<String> = src_cols.iter().map(|c| c.name.clone()).collect(); // 列名
        let mut n = 0; // 写入行数
        for row in &src_rows { // 遍历循环
            // 遍历源行
            de.insert_or_replace_row(table, &names, row)?; // 失败则整体回滚
            n += 1; // 计数
        } // for 结束
        diff.push(format!("已写入 {} 行", n)); // 记录
        Ok(( // 返回成功结果
            format!("数据同步完成：{} 行 -> {}", n, table), // 格式化字符串
            std::mem::take(&mut diff), // 字段/参数 std
        )) // 返回数据同步结果
    })(); // 执行
    match result { // 模式匹配分支
        // 提交或回滚
        Ok((message, changes)) => { // 返回成功结果
            // 成功
            if let Err(e) = de.commit() { // 模式匹配条件分支
                // 提交
                let _ = de.rollback(); // 尽力回滚
                return (format!("数据同步提交失败，已回滚: {e}"), changes); // 返回错误
            } // if 结束
            (message, changes) // 返回结果
        } // 分支结束
        Err(e) => { // 返回错误结果
            // 失败
            let _ = de.rollback(); // 回滚所有变更
            (format!("数据同步失败，已回滚: {e}"), diff) // 返回错误
        } // 分支结束
    } // match 结束
} // 块结束


// ---------------- Data Pump (SQL dump / load) ----------------（中文说明）
pub(crate) fn pump(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 pump
    // 函数 pump
    let mut dump = false; // 变量 dump
    let mut load = false; // 变量 load
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Pump(p) => p.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{21E3} 数据泵（SQL 导出 / 执行）"); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind { // 绑定变量 d
            TabKind::Pump(p) => p, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 d
        egui::Grid::new("pumpgrid") // 字段/参数 egui
            .num_columns(2) // 调用方法 num_columns
            .spacing([10.0, 8.0]) // 调用方法 spacing
            .show(ui, |ui| { // 调用方法 show
                // 调用 new
                ui.label("范围"); // 语句
                egui::ComboBox::from_id_source("pumptable") // 字段/参数 egui
                    .selected_text(if d.table.is_empty() { // 调用方法 selected_text
                        "整个数据库".to_string() // 执行语句
                    } else { // 否则分支
                        d.table.clone() // 执行语句
                    }) // 调用 from_id_source
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        // 语句
                        if ui // 条件判断
                            .selectable_label(d.table.is_empty(), "整个数据库") // 调用方法 selectable_label
                            .clicked() // 调用方法 clicked
                        { // 开始代码块
                            d.table.clear(); // 执行语句
                        } // 条件分支
                        for t in &tables { // 遍历循环
                            if ui.selectable_label(d.table == *t, t).clicked() { // 条件判断
                                d.table = t.clone(); // 赋值 d.table
                            } // 结束代码块
                        } // 循环
                    }); // 语句
                ui.end_row(); // 语句
                ui.label("SQL 文件"); // 语句
                ui.add(egui::TextEdit::singleline(&mut d.path).desired_width(420.0)); // 语句
                ui.end_row(); // 语句
            }); // 语句
        ui.add_space(8.0); // 语句
        ui.horizontal(|ui| { // 执行语句
            // 语句
            if ui // 条件判断
                .button( // 调用方法 button
                    RichText::new("导出 SQL 脚本") // 执行语句
                        .color(pal.contrast_text(pal.accent)) // 调用方法 color
                        .background_color(pal.accent), // 调用方法 background_color
                ) // 结束代码块
                .clicked() // 调用方法 clicked
            { // 开始代码块
                dump = true; // 赋值 dump
            } // 条件分支
            if ui.button("执行 SQL 脚本").clicked() { // 条件判断
                load = true; // 赋值 load
            } // 条件分支
        }); // 语句
        if !d.status.is_empty() { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui.colored_label(pal.success, &d.status); // 执行语句
        } // 条件分支
    }); // 语句
    if dump { // 条件判断
        // 条件分支
        let (table, path) = match &app.state.tabs[idx].kind { // 解构绑定变量
            TabKind::Pump(p) => (p.table.clone(), p.path.clone()), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 匹配分支
        let msg = if let Some(e) = app.engines.get(&conn_id) { // 绑定变量 msg
            // 变量 msg
            let script = e.dump_sql(if table.is_empty() { // 绑定变量 script
                None // 空选项值
            } else { // 否则分支
                Some(table.as_str()) // 构造有值选项
            }); // 变量 script
            match std::fs::write(&path, script) { // 模式匹配分支
                Ok(_) => format!("已导出 SQL: {path}"), // 返回成功结果
                Err(err) => format!("写入失败: {err}"), // 返回错误结果
            } // 分支匹配
        } else { // 否则分支
            "未连接".into() // 执行语句
        }; // 语句
        if let TabKind::Pump(p) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            p.status = msg.clone(); // 赋值 p.status
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
    if load { // 条件判断
        // 条件分支
        let path = match &app.state.tabs[idx].kind { // 绑定变量 path
            TabKind::Pump(p) => p.path.clone(), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 path
        let msg = if let Some(e) = app.engines.get(&conn_id) { // 绑定变量 msg
            // 变量 msg
            match std::fs::read_to_string(&path) { // 模式匹配分支
                // 分支匹配
                Ok(script) => { // 返回成功结果
                    // 匹配分支
                    let results = e.run_script(&script); // 变量 results
                    let errs = results.iter().filter(|r| r.error.is_some()).count(); // 变量 errs
                    if errs == 0 { // 条件判断
                        format!("已执行 {} 条语句", results.len()) // 格式化字符串
                    } else { // 否则分支
                        format!("执行完成，{} 条出错", errs) // 格式化字符串
                    } // 条件分支
                } // 块结束
                Err(err) => format!("读取失败: {err}"), // 匹配分支
            } // 块结束
        } else { // 否则分支
            "未连接".into() // 执行语句
        }; // 语句
        if let TabKind::Pump(p) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            p.status = msg.clone(); // 赋值 p.status
        } // 条件分支
        app.log(msg); // 语句
    } // 块结束
} // 块结束

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn csv_formula_prefixes_are_neutralized() { // 定义函数 csv_formula_prefixes_are_neutralized
        assert_eq!(csv_escape("=cmd|calc"), "'=cmd|calc"); // 断言校验结果
        assert_eq!(csv_escape("+SUM(A1:A2)"), "'+SUM(A1:A2)"); // 断言校验结果
        assert_eq!(csv_escape("-1"), "-1"); // 断言校验结果
        assert_eq!(csv_escape("-1+cmd"), "'-1+cmd"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn unicode_prefix_does_not_break_create_table_rename() { // 定义函数 unicode_prefix_does_not_break_create_table_rename
        let renamed = rename_create_table("é\nCREATE TABLE \"old\" (id INTEGER)", "new"); // 绑定变量 renamed
        assert!(renamed.contains("CREATE TABLE \"new\"")); // 断言校验结果
    } // 结束代码块
} // 结束代码块
