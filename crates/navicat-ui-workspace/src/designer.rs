use egui::{RichText, Stroke}; // 引入模块 egui::
use navicat_domain::{Column, TabKind, UiDrawCtx}; // 引入模块 navicat_domain::
use navicat_ui_kit::{conn_badge, Palette}; // 引入模块 navicat_ui_kit::

pub fn draw(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 draw
    let mut save = false; // 声明可变变量 save
    let mut add_col = false; // 声明可变变量 add_col
    let mut del_col: Option<usize> = None; // 声明可变变量 del_col

    let (conn_id, original) = match &app.state.tabs[idx].kind { // 解构绑定变量
        TabKind::Designer(d) => (d.conn_id.clone(), d.original.clone()), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 结束代码块

    egui::Frame::none() // 字段/参数 egui
        .fill(pal.panel) // 调用方法 fill
        .inner_margin(egui::Margin::symmetric(8.0, 5.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            ui.horizontal(|ui| { // 执行语句
                conn_badge(ui, app, &conn_id); // 调用 conn_badge
                ui.label(RichText::new("\u{1F527}").size(16.0)); // 执行语句
                ui.label( // 执行语句
                    RichText::new(match &original { // 执行语句
                        Some(t) => format!("设计表: {t}"), // 构造有值选项
                        None => "新建表".into(), // 匹配分支处理
                    }) // 结束代码块
                    .strong() // 调用方法 strong
                    .size(14.0), // 调用方法 size
                ); // 执行语句
                ui.separator(); // 执行语句
                if ui // 条件判断
                    .button( // 调用方法 button
                        RichText::new("\u{1F4BE} 保存") // 执行语句
                            .color(pal.contrast_text(pal.accent)) // 调用方法 color
                            .background_color(pal.accent), // 调用方法 background_color
                    ) // 结束代码块
                    .clicked() // 调用方法 clicked
                { // 开始代码块
                    save = true; // 赋值 save
                } // 结束代码块
                if ui.button("\u{2795} 添加列").clicked() { // 条件判断
                    add_col = true; // 赋值 add_col
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
    ui.separator(); // 执行语句

    egui::Frame::none() // 字段/参数 egui
        .fill(pal.panel) // 调用方法 fill
        .stroke(Stroke::new(1.0_f32, pal.border)) // 调用方法 stroke
        .inner_margin(egui::Margin::same(12.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            let d = match &mut app.state.tabs[idx].kind { // 绑定变量 d
                TabKind::Designer(d) => d, // 匹配分支处理
                _ => return, // 匹配分支处理
            }; // 结束代码块
            ui.horizontal(|ui| { // 执行语句
                ui.label("表名:"); // 执行语句
                ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(240.0)); // 执行语句
            }); // 结束代码块
            ui.add_space(8.0); // 执行语句
            if !d.error.is_empty() { // 条件判断
                ui.colored_label(pal.danger, &d.error); // 执行语句
            } // 结束代码块
            egui::ScrollArea::vertical() // 字段/参数 egui
                .id_source("designerscroll") // 调用方法 id_source
                .auto_shrink([false, false]) // 调用方法 auto_shrink
                .show(ui, |ui| { // 调用方法 show
                    egui::Grid::new("colsgrid") // 字段/参数 egui
                        .striped(true) // 调用方法 striped
                        .spacing([8.0, 6.0]) // 调用方法 spacing
                        .show(ui, |ui| { // 调用方法 show
                            for h in ["#", "名称", "类型", "非空", "主键", "默认值", ""] { // 遍历循环
                                ui.label(RichText::new(h).size(12.0).strong()); // 执行语句
                            } // 结束代码块
                            ui.end_row(); // 执行语句
                            for (i, c) in d.columns.iter_mut().enumerate() { // 遍历循环
                                ui.label( // 执行语句
                                    RichText::new(format!("{}", i + 1)) // 执行语句
                                        .size(11.0) // 调用方法 size
                                        .color(pal.text_dim), // 调用方法 color
                                ); // 执行语句
                                ui.add( // 执行语句
                                    egui::TextEdit::singleline(&mut c.name).desired_width(140.0), // 字段/参数 egui
                                ); // 执行语句
                                egui::ComboBox::from_id_source(("typ", i)) // 字段/参数 egui
                                    .selected_text(if c.decl_type.is_empty() { // 调用方法 selected_text
                                        "TEXT" // 执行语句
                                    } else { // 否则分支
                                        &c.decl_type // 执行语句
                                    }) // 结束代码块
                                    .width(130.0) // 调用方法 width
                                    .show_ui(ui, |ui| { // 调用方法 show_ui
                                        for t in [ // 遍历循环
                                            "INTEGER", // 执行语句
                                            "TEXT", // 执行语句
                                            "REAL", // 执行语句
                                            "BLOB", // 执行语句
                                            "NUMERIC", // 执行语句
                                            "BOOLEAN", // 执行语句
                                            "DATE", // 执行语句
                                            "DATETIME", // 执行语句
                                            "VARCHAR(255)", // 执行语句
                                            "DECIMAL(10,2)", // 执行语句
                                            "BIGINT", // 执行语句
                                        ] { // 执行语句
                                            if ui // 条件判断
                                                .selectable_value(&mut c.decl_type, t.to_string(), t) // 调用方法 selectable_value
                                                .clicked() // 调用方法 clicked
                                            {} // 执行语句
                                        } // 结束代码块
                                    }); // 结束代码块
                                ui.checkbox(&mut c.notnull, ""); // 执行语句
                                ui.checkbox(&mut c.pk, ""); // 执行语句
                                let mut def = c.default.clone().unwrap_or_default(); // 声明可变变量 def
                                if ui // 条件判断
                                    .add(egui::TextEdit::singleline(&mut def).desired_width(90.0)) // 调用方法 add
                                    .changed() // 调用方法 changed
                                { // 开始代码块
                                    c.default = if def.is_empty() { None } else { Some(def) }; // 赋值 c.default
                                } // 结束代码块
                                if ui.small_button("\u{2716}").clicked() { // 条件判断
                                    del_col = Some(i); // 赋值 del_col
                                } // 结束代码块
                                ui.end_row(); // 执行语句
                            } // 结束代码块
                        }); // 结束代码块
                }); // 结束代码块
            ui.add_space(8.0); // 执行语句
            ui.label( // 执行语句
                RichText::new( // 执行语句
                    "提示: SQLite 修改表结构支持新增列；重命名/删除列请通过 SQL 或新建表完成。", // 执行语句
                ) // 结束代码块
                .size(11.0) // 调用方法 size
                .color(pal.text_dim), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块

    if add_col { // 条件判断
        if let TabKind::Designer(d) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            let cid = d.columns.len() as i64; // 绑定变量 cid
            d.columns.push(Column { // 执行语句
                cid, // 传入或列举 cid
                name: format!("column_{}", cid + 1), // 字段/参数 name
                decl_type: "TEXT".into(), // 字段/参数 decl_type
                notnull: false, // 字段/参数 notnull
                default: None, // 字段/参数 default
                pk: false, // 字段/参数 pk
            }); // 结束代码块
        } // 结束代码块
    } // 结束代码块
    if let Some(i) = del_col { // 模式匹配条件分支
        if let TabKind::Designer(d) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            if i < d.columns.len() { // 条件判断
                d.columns.remove(i); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    if save { // 条件判断
        app.save_designer(idx); // 执行语句
    } // 结束代码块
} // 结束代码块
