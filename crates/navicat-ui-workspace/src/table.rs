use egui::RichText; // 引入模块 egui::RichText
use navicat_domain::{Act, Column, ConfirmData, Dialog, TabKind, UiDrawCtx}; // 引入模块 navicat_domain::
use navicat_ui_kit::{conn_badge, Palette}; // 引入模块 navicat_ui_kit::

pub fn draw(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 draw
    let mut commit: Option<(i64, String, String, bool)> = None; // 声明可变变量 commit
    let mut refresh = false; // 声明可变变量 refresh
    let mut new_row = false; // 声明可变变量 new_row
    let mut del_row: Option<i64> = None; // 声明可变变量 del_row
    let mut new_page: Option<usize> = None; // 声明可变变量 new_page
    let mut sort_req: Option<String> = None; // 声明可变变量 sort_req
    let mut do_export = false; // 声明可变变量 do_export

    let (conn_id, table, has_rowid) = match &app.state.tabs[idx].kind { // 解构绑定变量
        TabKind::Table(t) => (t.conn_id.clone(), t.table.clone(), t.has_rowid), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 结束代码块

    egui::Frame::none() // 字段/参数 egui
        .fill(pal.panel) // 调用方法 fill
        .inner_margin(egui::Margin::symmetric(8.0, 5.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            ui.horizontal_wrapped(|ui| { // 执行语句
                conn_badge(ui, app, &conn_id); // 调用 conn_badge
                ui.label(RichText::new("\u{1F5CB}").size(16.0)); // 执行语句
                ui.label(RichText::new(&table).strong().size(14.0)); // 执行语句
                ui.separator(); // 执行语句
                if ui.button("\u{2795} 添加记录").clicked() { // 条件判断
                    new_row = true; // 赋值 new_row
                } // 结束代码块
                if ui.button("\u{1F5D1} 删除记录").clicked() { // 条件判断
                    if let TabKind::Table(t) = &app.state.tabs[idx].kind { // 模式匹配条件分支
                        if let Some(r) = t.selected_row { // 模式匹配条件分支
                            if let Some((rowid, _)) = t.rows.get(r) { // 模式匹配条件分支
                                del_row = Some(*rowid); // 赋值 del_row
                            } // 结束代码块
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                if ui.button("\u{1F504} 刷新").clicked() { // 条件判断
                    refresh = true; // 赋值 refresh
                } // 结束代码块
                ui.separator(); // 执行语句
                if ui.button("\u{2B06} 导出").clicked() { // 条件判断
                    do_export = true; // 赋值 do_export
                } // 结束代码块
                if ui.button("\u{1F527} 设计表").clicked() { // 条件判断
                    app.open_designer(conn_id.clone(), Some(table.clone())); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            ui.horizontal_wrapped(|ui| { // 执行语句
                ui.label("过滤:"); // 执行语句
                if let TabKind::Table(t) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
                    let resp = ui.add( // 绑定变量 resp
                        egui::TextEdit::singleline(&mut t.filter) // 字段/参数 egui
                            .hint_text("如 country = 'China'") // 调用方法 hint_text
                            .desired_width(320.0), // 调用方法 desired_width
                    ); // 执行语句
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { // 条件判断
                        refresh = true; // 赋值 refresh
                    } // 结束代码块
                    ui.label( // 执行语句
                        RichText::new(format!("共 {} 行", t.total)) // 执行语句
                            .color(pal.text_dim) // 调用方法 color
                            .size(12.0), // 调用方法 size
                    ); // 执行语句
                    ui.separator(); // 执行语句
                    let pages = ((t.total as f64) / (t.page_size as f64)).ceil() as i64; // 绑定变量 pages
                    let pages = pages.max(1); // 绑定变量 pages
                    if ui.button("\u{25C0}").clicked() && t.page > 0 { // 条件判断
                        new_page = Some(t.page - 1); // 赋值 new_page
                    } // 结束代码块
                    ui.label(format!("第 {}/{} 页", t.page + 1, pages)); // 执行语句
                    if ui.button("\u{25B6}").clicked() && ((t.page + 1) as i64) < pages { // 条件判断
                        new_page = Some(t.page + 1); // 赋值 new_page
                    } // 结束代码块
                    let mut ps = t.page_size as i64; // 声明可变变量 ps
                    if ui // 条件判断
                        .add( // 调用方法 add
                            egui::DragValue::new(&mut ps) // 字段/参数 egui
                                .range(10..=5000) // 调用方法 range
                                .prefix("每页 "), // 调用方法 prefix
                        ) // 结束代码块
                        .changed() // 调用方法 changed
                    { // 开始代码块
                        t.page_size = ps as usize; // 赋值 t.page_size
                        t.page = 0; // 赋值 t.page
                        refresh = true; // 赋值 refresh
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
    ui.separator(); // 执行语句

    let t = match &mut app.state.tabs[idx].kind { // 绑定变量 t
        TabKind::Table(t) => t, // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 结束代码块
    if !t.error.is_empty() { // 条件判断
        ui.colored_label(pal.danger, &t.error); // 执行语句
    } // 结束代码块
    let cols = t.columns.clone(); // 绑定变量 cols
    if cols.is_empty() { // 条件判断
        ui.label("（无列 / 视图无 schema）"); // 执行语句
    } else { // 否则分支
        egui::ScrollArea::both() // 字段/参数 egui
            .id_source("gridscroll") // 调用方法 id_source
            .auto_shrink([false, false]) // 调用方法 auto_shrink
            .show(ui, |ui| { // 调用方法 show
                egui::Grid::new("datagrid") // 字段/参数 egui
                    .striped(true) // 调用方法 striped
                    .min_col_width(60.0) // 调用方法 min_col_width
                    .spacing([1.0, 1.0]) // 调用方法 spacing
                    .show(ui, |ui| { // 调用方法 show
                        ui.label(RichText::new("#").size(12.0).color(pal.text_dim)); // 执行语句
                        for c in &cols { // 遍历循环
                            let arrow = match &t.order { // 绑定变量 arrow
                                Some((oc, asc)) if oc == &c.name => { // 构造有值选项
                                    if *asc { // 条件判断
                                        " \u{25B2}" // 执行语句
                                    } else { // 否则分支
                                        " \u{25BC}" // 执行语句
                                    } // 结束代码块
                                } // 结束代码块
                                _ => "", // 匹配分支处理
                            }; // 结束代码块
                            let label = format!("{}{}", c.name, arrow); // 绑定变量 label
                            let mut txt = RichText::new(label).size(12.5).strong(); // 声明可变变量 txt
                            if c.pk { // 条件判断
                                txt = txt.color(pal.accent); // 赋值 txt
                            } // 结束代码块
                            let resp = ui.add(egui::Label::new(txt).sense(egui::Sense::click())); // 绑定变量 resp
                            if resp.clicked() { // 条件判断
                                sort_req = Some(c.name.clone()); // 赋值 sort_req
                            } // 结束代码块
                            resp.on_hover_text(format!( // 执行语句
                                "{}{}", // 执行语句
                                c.decl_type, // 执行语句
                                if c.notnull { " NOT NULL" } else { "" } // 条件判断
                            )); // 执行语句
                        } // 结束代码块
                        ui.end_row(); // 执行语句

                        for (ri, (_rowid, vals)) in t.rows.iter().enumerate() { // 遍历循环
                            let num = ui.add( // 绑定变量 num
                                egui::Label::new( // 字段/参数 egui
                                    RichText::new(format!("{}", ri + 1)) // 执行语句
                                        .size(11.0) // 调用方法 size
                                        .color(pal.text_dim), // 调用方法 color
                                ) // 结束代码块
                                .sense(egui::Sense::click()), // 调用方法 sense
                            ); // 执行语句
                            if num.clicked() { // 条件判断
                                t.selected_row = Some(ri); // 赋值 t.selected_row
                            } // 结束代码块
                            for ci in 0..cols.len() { // 遍历循环
                                let val = vals.get(ci).cloned().flatten(); // 绑定变量 val
                                let editing = t.editing == Some((ri, ci)); // 绑定变量 editing
                                if editing { // 条件判断
                                    let id = ui.make_persistent_id(("cell", ri, ci)); // 绑定变量 id
                                    let resp = ui.add( // 绑定变量 resp
                                        egui::TextEdit::singleline(&mut t.edit_buf) // 字段/参数 egui
                                            .id(id) // 调用方法 id
                                            .desired_width(120.0), // 调用方法 desired_width
                                    ); // 执行语句
                                    if resp.lost_focus() { // 条件判断
                                        commit = Some(( // 赋值 commit
                                            _rowid_clone(&t.rows, ri), // 调用 _rowid_clone
                                            cols[ci].name.clone(), // 执行语句
                                            t.edit_buf.clone(), // 执行语句
                                            true, // 布尔常量值
                                        )); // 执行语句
                                    } // 结束代码块
                                } else { // 否则分支
                                    let shown = match &val { // 绑定变量 shown
                                        Some(s) => s.clone(), // 构造有值选项
                                        None => "NULL".to_string(), // 匹配分支处理
                                    }; // 结束代码块
                                    let color = if val.is_none() { // 绑定变量 color
                                        pal.text_dim // 执行语句
                                    } else { // 否则分支
                                        pal.text // 执行语句
                                    }; // 结束代码块
                                    let mut txt = RichText::new(shown).size(12.5).color(color); // 声明可变变量 txt
                                    if matches!( // 条件判断
                                        cols[ci].decl_type.to_uppercase().as_str(), // 执行语句
                                        "INTEGER" | "REAL" | "NUMERIC" // 执行语句
                                    ) { // 执行语句
                                        txt = txt.monospace(); // 赋值 txt
                                    } // 结束代码块
                                    let resp = // 绑定变量 resp
                                        ui.add(egui::Label::new(txt).sense(egui::Sense::click())); // 执行语句
                                    if resp.clicked() { // 条件判断
                                        t.selected_row = Some(ri); // 赋值 t.selected_row
                                    } // 结束代码块
                                    if resp.double_clicked() { // 条件判断
                                        t.editing = Some((ri, ci)); // 赋值 t.editing
                                        t.edit_buf = val.clone().unwrap_or_default(); // 赋值 t.edit_buf
                                    } // 结束代码块
                                } // 结束代码块
                            } // 结束代码块
                            ui.end_row(); // 执行语句
                        } // 结束代码块
                    }); // 结束代码块
            }); // 结束代码块
    } // 结束代码块

    if let Some((rowid, colname, val, _)) = commit { // 模式匹配条件分支
        if let Some(eng) = app.engines.get(&conn_id) { // 模式匹配条件分支
            let v = if val.is_empty() { // 绑定变量 v
                None // 空选项值
            } else { // 否则分支
                Some(val.as_str()) // 构造有值选项
            }; // 结束代码块
            let _ = eng.update_cell(&table, rowid, &colname, v); // 绑定变量 _
        } // 结束代码块
        if let TabKind::Table(t) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            t.editing = None; // 赋值 t.editing
        } // 结束代码块
        refresh = true; // 赋值 refresh
    } // 结束代码块
    if new_row { // 条件判断
        if let Some(eng) = app.engines.get(&conn_id) { // 模式匹配条件分支
            let cols: Vec<Column> = match &app.state.tabs[idx].kind { // 绑定变量 cols
                TabKind::Table(t) => t.columns.clone(), // 匹配分支处理
                _ => Vec::new(), // 匹配分支处理
            }; // 结束代码块
            let names: Vec<String> = cols // 绑定变量 names
                .iter() // 调用方法 iter
                .filter(|c| !c.pk) // 按条件过滤
                .map(|c| c.name.clone()) // 映射转换值
                .collect(); // 收集为集合
            let make_vals = |suffix: &str| -> Vec<Option<String>> { // 绑定变量 make_vals
                cols.iter() // 执行语句
                    .filter(|c| !c.pk) // 按条件过滤
                    .map(|c| { // 映射转换值
                        if c.notnull { // 条件判断
                            let t = c.decl_type.to_uppercase(); // 绑定变量 t
                            if t.contains("INT") // 条件判断
                                || t.contains("REAL") // 执行语句
                                || t.contains("NUM") // 执行语句
                                || t.contains("DEC") // 执行语句
                                || t.contains("BIG") // 执行语句
                                || t.contains("BOOL") // 执行语句
                            { // 开始代码块
                                Some("0".to_string()) // 构造有值选项
                            } else { // 否则分支
                                Some(suffix.to_string()) // 构造有值选项
                            } // 结束代码块
                        } else { // 否则分支
                            None // 空选项值
                        } // 结束代码块
                    }) // 结束代码块
                    .collect() // 收集为集合
            }; // 结束代码块
            let mut result = eng.insert_row(&table, &names, &make_vals("")); // 声明可变变量 result
            if result.is_err() { // 条件判断
                let suffix = format!("v{}", rand::random::<u32>() % 100000); // 绑定变量 suffix
                result = eng.insert_row(&table, &names, &make_vals(&suffix)); // 赋值 result
            } // 结束代码块
            match result { // 模式匹配分支
                Ok(_) => app.log(format!("已添加记录到 {table}")), // 返回成功结果
                Err(e) => { // 返回错误结果
                    if let TabKind::Table(t) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
                        t.error = format!("添加失败: {e}"); // 赋值 t.error
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        refresh = true; // 赋值 refresh
    } // 结束代码块
    if let Some(rowid) = del_row { // 模式匹配条件分支
        if app.state.store.settings.confirm_delete { // 条件判断
            app.state.dialog = Some(Dialog::Confirm(ConfirmData { // 赋值 app.state.dialog
                title: "删除记录".into(), // 字段/参数 title
                msg: format!("确定删除表 “{}” 中的这条记录吗？此操作不可撤销。", table), // 字段/参数 msg
                action: Act::DeleteRow(conn_id.clone(), table.clone(), rowid), // 字段/参数 action
            })); // 执行语句
        } else if let Some(eng) = app.engines.get(&conn_id) { // 否则若满足条件
            let _ = eng.delete_row(&table, rowid); // 绑定变量 _
            app.log("已删除记录"); // 执行语句
            refresh = true; // 赋值 refresh
        } // 结束代码块
    } // 结束代码块
    if let Some(p) = new_page { // 模式匹配条件分支
        if let TabKind::Table(t) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            t.page = p; // 赋值 t.page
            t.editing = None; // 赋值 t.editing
        } // 结束代码块
        refresh = true; // 赋值 refresh
    } // 结束代码块
    if let Some(col) = sort_req { // 模式匹配条件分支
        if let TabKind::Table(t) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            t.order = match &t.order { // 赋值 t.order
                Some((oc, asc)) if oc == &col => Some((col.clone(), !*asc)), // 构造有值选项
                _ => Some((col.clone(), true)), // 匹配分支处理
            }; // 结束代码块
        } // 结束代码块
        refresh = true; // 赋值 refresh
    } // 结束代码块
    if do_export { // 条件判断
        app.open_export(conn_id.clone(), table.clone()); // 执行语句
    } // 结束代码块
    if refresh { // 条件判断
        app.refresh_table_doc(idx); // 执行语句
    } // 结束代码块
    let _ = has_rowid; // 绑定变量 _
} // 结束代码块

fn _rowid_clone(rows: &[(i64, Vec<Option<String>>)], ri: usize) -> i64 { // 定义函数 _rowid_clone
    rows.get(ri).map(|r| r.0).unwrap_or(-1) // 执行语句
} // 结束代码块
