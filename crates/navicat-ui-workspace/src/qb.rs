use egui::{RichText, Stroke}; // 引入模块 egui::
use navicat_domain::sql::quote_ident; // 引入模块 navicat_domain::sql::quote_ident
use navicat_domain::{ObjKind, QbDoc, TabKind, UiDrawCtx}; // 引入模块 navicat_domain::
use navicat_ui_kit::{conn_badge, render_result, Palette}; // 引入模块 navicat_ui_kit::

pub fn draw(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 draw
    let mut reload_cols = false; // 声明可变变量 reload_cols
    let mut run = false; // 声明可变变量 run
    let mut open_as_query = false; // 声明可变变量 open_as_query
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::QueryBuilder(q) => q.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 结束代码块

    egui::Frame::none() // 字段/参数 egui
        .fill(pal.panel) // 调用方法 fill
        .inner_margin(egui::Margin::symmetric(8.0, 5.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            ui.horizontal(|ui| { // 执行语句
                conn_badge(ui, app, &conn_id); // 调用 conn_badge
                ui.label(RichText::new("\u{1F9F1} 查询构建器").strong().size(14.0)); // 执行语句
                ui.separator(); // 执行语句
                if ui // 条件判断
                    .button( // 调用方法 button
                        RichText::new("\u{25B6} 运行") // 执行语句
                            .color(pal.contrast_text(pal.success)) // 调用方法 color
                            .background_color(pal.success), // 调用方法 background_color
                    ) // 结束代码块
                    .clicked() // 调用方法 clicked
                { // 开始代码块
                    run = true; // 赋值 run
                } // 结束代码块
                if ui.button("\u{1F4C4} 在查询编辑器中打开").clicked() { // 条件判断
                    open_as_query = true; // 赋值 open_as_query
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
    ui.separator(); // 执行语句

    ui.columns(2, |cols| { // 执行语句
        egui::Frame::none() // 字段/参数 egui
            .fill(pal.panel) // 调用方法 fill
            .stroke(Stroke::new(1.0_f32, pal.border)) // 调用方法 stroke
            .inner_margin(egui::Margin::same(12.0)) // 调用方法 inner_margin
            .show(&mut cols[0], |ui| { // 调用方法 show
                let q = match &mut app.state.tabs[idx].kind { // 绑定变量 q
                    TabKind::QueryBuilder(q) => q, // 匹配分支处理
                    _ => return, // 匹配分支处理
                }; // 结束代码块
                ui.horizontal(|ui| { // 执行语句
                    ui.label("表:"); // 执行语句
                    let names: Vec<String> = app // 绑定变量 names
                        .engines // 调用方法 engines
                        .get(&q.conn_id) // 调用方法 get
                        .map(|e| { // 映射转换值
                            e.objects() // 执行语句
                                .into_iter() // 调用方法 into_iter
                                .filter(|o| o.kind == ObjKind::Table) // 按条件过滤
                                .map(|o| o.name) // 映射转换值
                                .collect() // 收集为集合
                        }) // 结束代码块
                        .unwrap_or_default(); // 调用方法 unwrap_or_default
                    egui::ComboBox::from_id_source("qbtable") // 字段/参数 egui
                        .selected_text(if q.table.is_empty() { // 调用方法 selected_text
                            "选择表".to_string() // 执行语句
                        } else { // 否则分支
                            q.table.clone() // 执行语句
                        }) // 结束代码块
                        .show_ui(ui, |ui| { // 调用方法 show_ui
                            for n in names { // 遍历循环
                                if ui.selectable_label(q.table == n, &n).clicked() { // 条件判断
                                    q.table = n.clone(); // 赋值 q.table
                                    reload_cols = true; // 赋值 reload_cols
                                } // 结束代码块
                            } // 结束代码块
                        }); // 结束代码块
                }); // 结束代码块
                ui.add_space(6.0); // 执行语句
                ui.label(RichText::new("选择列").strong()); // 执行语句
                egui::ScrollArea::vertical() // 字段/参数 egui
                    .id_source("qbcols") // 调用方法 id_source
                    .max_height(220.0) // 调用方法 max_height
                    .show(ui, |ui| { // 调用方法 show
                        for (c, on) in q.cols.iter_mut() { // 遍历循环
                            ui.checkbox(on, c.as_str()); // 执行语句
                        } // 结束代码块
                    }); // 结束代码块
                ui.add_space(6.0); // 执行语句
                ui.label(RichText::new("筛选条件").strong()); // 执行语句
                ui.horizontal(|ui| { // 执行语句
                    ui.add( // 执行语句
                        egui::TextEdit::singleline(&mut q.where_col) // 字段/参数 egui
                            .desired_width(90.0) // 调用方法 desired_width
                            .hint_text("列"), // 调用方法 hint_text
                    ); // 执行语句
                    egui::ComboBox::from_id_source("qbop") // 字段/参数 egui
                        .selected_text(q.where_op.clone()) // 调用方法 selected_text
                        .width(60.0) // 调用方法 width
                        .show_ui(ui, |ui| { // 调用方法 show_ui
                            for op in ["=", ">", "<", ">=", "<=", "LIKE", "!="] { // 遍历循环
                                if ui // 条件判断
                                    .selectable_value(&mut q.where_op, op.to_string(), op) // 调用方法 selectable_value
                                    .clicked() // 调用方法 clicked
                                {} // 执行语句
                            } // 结束代码块
                        }); // 结束代码块
                    ui.add( // 执行语句
                        egui::TextEdit::singleline(&mut q.where_val) // 字段/参数 egui
                            .desired_width(110.0) // 调用方法 desired_width
                            .hint_text("值"), // 调用方法 hint_text
                    ); // 执行语句
                }); // 结束代码块
                ui.add_space(6.0); // 执行语句
                ui.label(RichText::new("排序 / 限制").strong()); // 执行语句
                ui.horizontal(|ui| { // 执行语句
                    ui.add( // 执行语句
                        egui::TextEdit::singleline(&mut q.order_col) // 字段/参数 egui
                            .desired_width(90.0) // 调用方法 desired_width
                            .hint_text("排序列"), // 调用方法 hint_text
                    ); // 执行语句
                    ui.checkbox(&mut q.desc, "降序"); // 执行语句
                    ui.label("LIMIT"); // 执行语句
                    ui.add(egui::TextEdit::singleline(&mut q.limit).desired_width(60.0)); // 执行语句
                }); // 结束代码块
            }); // 结束代码块
        egui::Frame::none() // 字段/参数 egui
            .fill(pal.panel) // 调用方法 fill
            .stroke(Stroke::new(1.0_f32, pal.border)) // 调用方法 stroke
            .inner_margin(egui::Margin::same(12.0)) // 调用方法 inner_margin
            .show(&mut cols[1], |ui| { // 调用方法 show
                let sql = { // 绑定变量 sql
                    let q = match &app.state.tabs[idx].kind { // 绑定变量 q
                        TabKind::QueryBuilder(q) => q, // 匹配分支处理
                        _ => return, // 匹配分支处理
                    }; // 结束代码块
                    build_sql(q) // 调用 build_sql
                }; // 结束代码块
                ui.label(RichText::new("生成的 SQL").strong()); // 执行语句
                egui::Frame::none() // 字段/参数 egui
                    .fill(pal.bg) // 调用方法 fill
                    .rounding(egui::Rounding::same(6.0)) // 调用方法 rounding
                    .inner_margin(egui::Margin::same(8.0)) // 调用方法 inner_margin
                    .show(ui, |ui| { // 调用方法 show
                        ui.label(RichText::new(&sql).monospace().size(12.5)); // 执行语句
                    }); // 结束代码块
                ui.add_space(6.0); // 执行语句
                if let TabKind::QueryBuilder(q) = &app.state.tabs[idx].kind { // 模式匹配条件分支
                    if q.preview.error.is_some() || !q.preview.columns.is_empty() { // 条件判断
                        render_result(ui, pal, &q.preview); // 调用 render_result
                    } else { // 否则分支
                        ui.label(RichText::new("点击“运行”查看结果").color(pal.text_dim)); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
    }); // 结束代码块

    if reload_cols { // 条件判断
        if let TabKind::QueryBuilder(q) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            let tbl = q.table.clone(); // 绑定变量 tbl
            if let Some(eng) = app.engines.get(&q.conn_id) { // 模式匹配条件分支
                q.cols = eng // 赋值 q.cols
                    .columns(&tbl) // 调用方法 columns
                    .into_iter() // 调用方法 into_iter
                    .map(|c| (c.name, true)) // 映射转换值
                    .collect(); // 收集为集合
                q.where_col.clear(); // 执行语句
                q.order_col.clear(); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    if run { // 条件判断
        let sql = match &app.state.tabs[idx].kind { // 绑定变量 sql
            TabKind::QueryBuilder(q) => build_sql(q), // 匹配分支处理
            _ => String::new(), // 匹配分支处理
        }; // 结束代码块
        let res = if let TabKind::QueryBuilder(q) = &app.state.tabs[idx].kind { // 绑定变量 res
            app.engines // 执行语句
                .get(&q.conn_id) // 调用方法 get
                .map(|e| e.query(&sql)) // 映射转换值
                .unwrap_or_default() // 调用方法 unwrap_or_default
        } else { // 否则分支
            Default::default() // 执行语句
        }; // 结束代码块
        if let TabKind::QueryBuilder(q) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            q.status = format!("{} 行", res.rows.len()); // 赋值 q.status
            q.preview = res; // 赋值 q.preview
        } // 结束代码块
        app.log("查询构建器已执行"); // 执行语句
    } // 结束代码块
    if open_as_query { // 条件判断
        let sql = match &app.state.tabs[idx].kind { // 绑定变量 sql
            TabKind::QueryBuilder(q) => build_sql(q), // 匹配分支处理
            _ => String::new(), // 匹配分支处理
        }; // 结束代码块
        app.new_query(conn_id.clone()); // 执行语句
        let ni = app.state.tabs.len() - 1; // 绑定变量 ni
        if let TabKind::Query(q) = &mut app.state.tabs[ni].kind { // 模式匹配条件分支
            q.sql = sql; // 赋值 q.sql
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn build_sql(q: &QbDoc) -> String { // 定义函数 build_sql
    let cols: Vec<String> = q // 绑定变量 cols
        .cols // 调用方法 cols
        .iter() // 调用方法 iter
        .filter(|(_, on)| *on) // 按条件过滤
        .map(|(c, _)| quote_ident(c)) // 映射转换值
        .collect(); // 收集为集合
    let collist = if cols.is_empty() { // 绑定变量 collist
        "*".to_string() // 执行语句
    } else { // 否则分支
        cols.join(", ") // 执行语句
    }; // 结束代码块
    let mut sql = format!("SELECT {} FROM {}", collist, quote_ident(&q.table)); // 声明可变变量 sql
    if !q.where_col.trim().is_empty() { // 条件判断
        let op = match q.where_op.as_str() { // 绑定变量 op
            ">" | "<" | ">=" | "<=" | "LIKE" | "!=" => q.where_op.as_str(), // 匹配分支处理
            _ => "=", // 匹配分支处理
        }; // 结束代码块
        let val = if op == "LIKE" { // 绑定变量 val
            format!("'%{}%'", q.where_val.replace('\'', "''")) // 格式化字符串
        } else if q.where_val.parse::<f64>().is_ok() { // 否则若满足条件
            q.where_val.clone() // 执行语句
        } else { // 否则分支
            format!("'{}'", q.where_val.replace('\'', "''")) // 格式化字符串
        }; // 结束代码块
        sql.push_str(&format!( // 执行语句
            " WHERE {} {} {}", // 执行语句
            quote_ident(q.where_col.trim()), // 调用 quote_ident
            op, // 传入或列举 op
            val // 执行语句
        )); // 执行语句
    } // 结束代码块
    if !q.order_col.trim().is_empty() { // 条件判断
        sql.push_str(&format!( // 执行语句
            " ORDER BY {} {}", // 执行语句
            quote_ident(q.order_col.trim()), // 调用 quote_ident
            if q.desc { "DESC" } else { "ASC" } // 条件判断
        )); // 执行语句
    } // 结束代码块
    if let Ok(n) = q.limit.parse::<i64>() { // 模式匹配条件分支
        sql.push_str(&format!(" LIMIT {}", n.clamp(0, 1_000_000))); // 执行语句
    } // 结束代码块
    sql // 执行语句
} // 结束代码块
