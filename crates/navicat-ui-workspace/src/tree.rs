use egui::{RichText, Stroke}; // 引入模块 egui::
use navicat_domain::{Act, ConfirmData, DbKind, Dialog, ObjKind, UiDrawCtx}; // 引入模块 navicat_domain::
use navicat_ui_kit::Palette; // 引入模块 navicat_ui_kit::Palette

enum Pending { // 定义枚举 Pending
    Open(String), // 调用 Open
    Edit(String), // 调用 Edit
    Delete(String), // 调用 Delete
    Toggle(String), // 调用 Toggle
    Table(String, String), // 调用 Table
    Design(String, String), // 调用 Design
    Profiling(String, String), // 调用 Profiling
    Datagen(String, String), // 调用 Datagen
    Masking(String, String), // 调用 Masking
    Dict(String, String), // 调用 Dict
    Export(String, String), // 调用 Export
    DropTable(String, String), // 调用 DropTable
    Favorite(String, String), // 调用 Favorite
    Unfavorite(String, String), // 调用 Unfavorite
} // 结束代码块

pub fn draw(app: &mut UiDrawCtx<'_>, pal: &Palette, ctx: &egui::Context) { // 定义公开函数 draw
    egui::SidePanel::left("tree") // 字段/参数 egui
        .resizable(true) // 调用方法 resizable
        .default_width(app.state.left_w) // 调用方法 default_width
        .width_range(200.0..=520.0) // 调用方法 width_range
        .frame( // 调用方法 frame
            egui::Frame::none() // 字段/参数 egui
                .fill(pal.panel_alt) // 调用方法 fill
                .inner_margin(egui::Margin::same(6.0)), // 调用方法 inner_margin
        ) // 结束代码块
        .show(ctx, |ui| { // 调用方法 show
            let mut zoom = app.state.store.settings.tree_zoom.clamp(0.7, 1.9); // 声明可变变量 zoom
            let mut new_zoom: Option<f32> = None; // 声明可变变量 new_zoom
            ui.horizontal(|ui| { // 执行语句
                ui.label(RichText::new("连接").size(13.0 * zoom).strong()); // 执行语句
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                    if ui // 条件判断
                        .small_button("\u{2795}") // 调用方法 small_button
                        .on_hover_text("新建连接") // 调用方法 on_hover_text
                        .clicked() // 调用方法 clicked
                    { // 开始代码块
                        app.new_connection(DbKind::MySql); // 执行语句
                    } // 结束代码块
                    if ui // 条件判断
                        .small_button("\u{FF0B}") // 调用方法 small_button
                        .on_hover_text("放大树视图 (Ctrl+滚轮)") // 调用方法 on_hover_text
                        .clicked() // 调用方法 clicked
                    { // 开始代码块
                        new_zoom = Some((zoom + 0.1).min(1.9)); // 赋值 new_zoom
                    } // 结束代码块
                    if ui // 条件判断
                        .small_button("\u{FF0D}") // 调用方法 small_button
                        .on_hover_text("缩小树视图 (Ctrl+滚轮)") // 调用方法 on_hover_text
                        .clicked() // 调用方法 clicked
                    { // 开始代码块
                        new_zoom = Some((zoom - 0.1).max(0.7)); // 赋值 new_zoom
                    } // 结束代码块
                    ui.label( // 执行语句
                        RichText::new(format!("{:.0}%", zoom * 100.0)) // 执行语句
                            .size(11.0) // 调用方法 size
                            .color(pal.text_dim), // 调用方法 color
                    ) // 结束代码块
                    .on_hover_text("树形缩放（双击此处复位）"); // 调用方法 on_hover_text
                }); // 结束代码块
            }); // 结束代码块
            if ui.rect_contains_pointer(ui.max_rect()) { // 条件判断
                let (ctrl, scroll) = ui.input(|i| (i.modifiers.ctrl, i.raw_scroll_delta.y)); // 解构绑定变量
                if ctrl && scroll.abs() > 0.01 { // 条件判断
                    new_zoom = Some((zoom + scroll * 0.0012).clamp(0.7, 1.9)); // 赋值 new_zoom
                } // 结束代码块
            } // 结束代码块
            if let Some(z) = new_zoom { // 模式匹配条件分支
                let z = (z * 10.0).round() / 10.0; // 绑定变量 z
                app.state.store.settings.tree_zoom = z; // 赋值 app.state.store.setti...
                app.save_store_ignore_error(); // 执行语句
                zoom = z; // 赋值 zoom
            } // 结束代码块
            ui.add( // 执行语句
                egui::TextEdit::singleline(&mut app.state.tree_search) // 字段/参数 egui
                    .hint_text("\u{1F50D} 搜索连接/对象") // 调用方法 hint_text
                    .desired_width(f32::INFINITY), // 调用方法 desired_width
            ); // 执行语句
            ui.add_space(4.0); // 执行语句

            let mut pending: Option<Pending> = None; // 声明可变变量 pending
            let search = app.state.tree_search.to_lowercase(); // 绑定变量 search
            egui::ScrollArea::vertical() // 字段/参数 egui
                .id_source("treescroll") // 调用方法 id_source
                .auto_shrink([false, false]) // 调用方法 auto_shrink
                .show(ui, |ui| { // 调用方法 show
                    let favs: Vec<(String, String)> = app // 绑定变量 favs
                        .state // 调用方法 state
                        .store // 调用方法 store
                        .favorites // 调用方法 favorites
                        .iter() // 调用方法 iter
                        .filter_map(|k| { // 调用方法 filter_map
                            k.split_once("||") // 执行语句
                                .map(|(a, b)| (a.to_string(), b.to_string())) // 映射转换值
                        }) // 结束代码块
                        .collect(); // 收集为集合
                    if !favs.is_empty() { // 条件判断
                        ui.label( // 执行语句
                            RichText::new(format!("\u{2605} 收藏 ({})", favs.len())) // 执行语句
                                .size(12.0 * zoom) // 调用方法 size
                                .color(pal.warn), // 调用方法 color
                        ); // 执行语句
                        for (cid, t) in &favs { // 遍历循环
                            let resp = ui.add( // 绑定变量 resp
                                egui::Label::new( // 字段/参数 egui
                                    RichText::new(format!("\u{2605} {}", t)) // 执行语句
                                        .size(12.5 * zoom) // 调用方法 size
                                        .color(pal.text), // 调用方法 color
                                ) // 结束代码块
                                .sense(egui::Sense::click()), // 调用方法 sense
                            ); // 执行语句
                            if resp.clicked() { // 条件判断
                                pending = Some(Pending::Table(cid.clone(), t.clone())); // 赋值 pending
                            } // 结束代码块
                            let c2 = cid.clone(); // 绑定变量 c2
                            let t2 = t.clone(); // 绑定变量 t2
                            resp.context_menu(|ui| { // 执行语句
                                if ui.button("打开数据").clicked() { // 条件判断
                                    pending = Some(Pending::Table(c2.clone(), t2.clone())); // 赋值 pending
                                    ui.close_menu(); // 执行语句
                                } // 结束代码块
                                if ui.button("取消收藏").clicked() { // 条件判断
                                    pending = Some(Pending::Unfavorite(c2.clone(), t2.clone())); // 赋值 pending
                                    ui.close_menu(); // 执行语句
                                } // 结束代码块
                            }); // 结束代码块
                        } // 结束代码块
                        ui.separator(); // 执行语句
                    } // 结束代码块
                    let conns: Vec<(String, String, DbKind)> = app // 绑定变量 conns
                        .state // 调用方法 state
                        .store // 调用方法 store
                        .connections // 调用方法 connections
                        .iter() // 调用方法 iter
                        .map(|c| (c.id.clone(), c.name.clone(), c.kind)) // 映射转换值
                        .collect(); // 收集为集合
                    if conns.is_empty() { // 条件判断
                        ui.add_space(10.0); // 执行语句
                        ui.label(RichText::new("尚无连接").color(pal.text_dim)); // 执行语句
                        ui.label( // 执行语句
                            RichText::new("点击右上角 + 新建") // 执行语句
                                .size(11.0 * zoom) // 调用方法 size
                                .color(pal.text_dim), // 调用方法 color
                        ); // 执行语句
                    } // 结束代码块
                    for (id, name, kind) in conns { // 遍历循环
                        let is_open = app.engines.contains_key(&id); // 绑定变量 is_open
                        let expanded = *app.state.expanded.get(&id).unwrap_or(&false); // 绑定变量 expanded
                        let selected = app.state.selected_conn.as_deref() == Some(id.as_str()); // 绑定变量 selected
                        let bg = if selected { // 绑定变量 bg
                            pal.selection // 执行语句
                        } else { // 否则分支
                            egui::Color32::TRANSPARENT // 字段/参数 egui
                        }; // 结束代码块
                        egui::Frame::none() // 字段/参数 egui
                            .fill(bg) // 调用方法 fill
                            .rounding(egui::Rounding::same(5.0)) // 调用方法 rounding
                            .inner_margin(egui::Margin::symmetric(4.0, 2.0)) // 调用方法 inner_margin
                            .show(ui, |ui| { // 调用方法 show
                                ui.horizontal(|ui| { // 执行语句
                                    let arrow = if expanded { "\u{25BC}" } else { "\u{25B6}" }; // 绑定变量 arrow
                                    if ui.small_button(arrow).clicked() { // 条件判断
                                        if is_open { // 条件判断
                                            pending = Some(Pending::Toggle(id.clone())); // 赋值 pending
                                        } else { // 否则分支
                                            pending = Some(Pending::Open(id.clone())); // 赋值 pending
                                        } // 结束代码块
                                    } // 结束代码块
                                    let dot = RichText::new("\u{25CF}").color(kind.color()); // 绑定变量 dot
                                    ui.label(dot); // 执行语句
                                    let label = ui.add( // 绑定变量 label
                                        egui::Label::new( // 字段/参数 egui
                                            RichText::new(&name) // 执行语句
                                                .size(13.0 * zoom) // 调用方法 size
                                                .color(pal.text), // 调用方法 color
                                        ) // 结束代码块
                                        .sense(egui::Sense::click()), // 调用方法 sense
                                    ); // 执行语句
                                    if label.clicked() { // 条件判断
                                        pending = Some(Pending::Open(id.clone())); // 赋值 pending
                                    } // 结束代码块
                                    if label.double_clicked() { // 条件判断
                                        pending = Some(Pending::Edit(id.clone())); // 赋值 pending
                                    } // 结束代码块
                                    label.context_menu(|ui| { // 执行语句
                                        if ui.button("打开连接").clicked() { // 条件判断
                                            pending = Some(Pending::Open(id.clone())); // 赋值 pending
                                            ui.close_menu(); // 执行语句
                                        } // 结束代码块
                                        if ui.button("编辑连接…").clicked() { // 条件判断
                                            pending = Some(Pending::Edit(id.clone())); // 赋值 pending
                                            ui.close_menu(); // 执行语句
                                        } // 结束代码块
                                        if ui.button("删除连接").clicked() { // 条件判断
                                            pending = Some(Pending::Delete(id.clone())); // 赋值 pending
                                            ui.close_menu(); // 执行语句
                                        } // 结束代码块
                                    }); // 结束代码块
                                }); // 结束代码块
                            }); // 结束代码块

                        if is_open && expanded { // 条件判断
                            let objs = app.objects_for(&id); // 绑定变量 objs
                            let tables: Vec<String> = objs // 绑定变量 tables
                                .iter() // 调用方法 iter
                                .filter(|o| { // 按条件过滤
                                    o.kind == ObjKind::Table // 执行语句
                                        && (search.is_empty() // 执行语句
                                            || o.name.to_lowercase().contains(&search)) // 执行语句
                                }) // 结束代码块
                                .map(|o| o.name.clone()) // 映射转换值
                                .collect(); // 收集为集合
                            let views: Vec<String> = objs // 绑定变量 views
                                .iter() // 调用方法 iter
                                .filter(|o| { // 按条件过滤
                                    o.kind == ObjKind::View // 执行语句
                                        && (search.is_empty() // 执行语句
                                            || o.name.to_lowercase().contains(&search)) // 执行语句
                                }) // 结束代码块
                                .map(|o| o.name.clone()) // 映射转换值
                                .collect(); // 收集为集合
                            ui.indent(format!("obj{}", id), |ui| { // 执行语句
                                if !tables.is_empty() { // 条件判断
                                    egui::CollapsingHeader::new( // 字段/参数 egui
                                        RichText::new(format!("\u{25A6} 表 ({})", tables.len())) // 执行语句
                                            .size(12.0 * zoom) // 调用方法 size
                                            .color(pal.text_dim), // 调用方法 color
                                    ) // 结束代码块
                                    .id_source(format!("{}::grp::tables", id)) // 调用方法 id_source
                                    .default_open(true) // 调用方法 default_open
                                    .show(ui, |ui| { // 调用方法 show
                                        for t in &tables { // 遍历循环
                                            tree_item( // 调用 tree_item
                                                ui, // 传入或列举 ui
                                                app, // 传入或列举 app
                                                pal, // 传入或列举 pal
                                                &id, // 执行语句
                                                t, // 传入或列举 t
                                                "\u{25A6}", // 执行语句
                                                zoom, // 传入或列举 zoom
                                                &mut pending, // 执行语句
                                            ); // 执行语句
                                        } // 结束代码块
                                    }); // 结束代码块
                                } // 结束代码块
                                if !views.is_empty() { // 条件判断
                                    egui::CollapsingHeader::new( // 字段/参数 egui
                                        RichText::new(format!("\u{25C9} 视图 ({})", views.len())) // 执行语句
                                            .size(12.0 * zoom) // 调用方法 size
                                            .color(pal.text_dim), // 调用方法 color
                                    ) // 结束代码块
                                    .id_source(format!("{}::grp::views", id)) // 调用方法 id_source
                                    .default_open(true) // 调用方法 default_open
                                    .show(ui, |ui| { // 调用方法 show
                                        for v in &views { // 遍历循环
                                            tree_item( // 调用 tree_item
                                                ui, // 传入或列举 ui
                                                app, // 传入或列举 app
                                                pal, // 传入或列举 pal
                                                &id, // 执行语句
                                                v, // 传入或列举 v
                                                "\u{25C9}", // 执行语句
                                                zoom, // 传入或列举 zoom
                                                &mut pending, // 执行语句
                                            ); // 执行语句
                                        } // 结束代码块
                                    }); // 结束代码块
                                } // 结束代码块
                                for (fkey, flabel) in // 遍历循环
                                    [("backup", "备份"), ("model", "模型"), ("users", "用户")] // 执行语句
                                { // 开始代码块
                                    egui::CollapsingHeader::new( // 字段/参数 egui
                                        RichText::new(format!("\u{25A4} {}", flabel)) // 执行语句
                                            .size(12.0 * zoom) // 调用方法 size
                                            .color(pal.text_dim), // 调用方法 color
                                    ) // 结束代码块
                                    .id_source(format!("{}::grp::{}", id, fkey)) // 调用方法 id_source
                                    .default_open(false) // 调用方法 default_open
                                    .show(ui, |ui| { // 调用方法 show
                                        ui.label( // 执行语句
                                            RichText::new("（暂无内容）") // 执行语句
                                                .size(11.0 * zoom) // 调用方法 size
                                                .color(pal.text_dim), // 调用方法 color
                                        ); // 执行语句
                                    }); // 结束代码块
                                } // 结束代码块
                            }); // 结束代码块
                        } // 结束代码块
                    } // 结束代码块
                }); // 结束代码块

            if let Some(p) = pending { // 模式匹配条件分支
                match p { // 模式匹配分支
                    Pending::Open(id) => { // 匹配分支处理
                        if app.engines.contains_key(&id) { // 条件判断
                            let cur = *app.state.expanded.get(&id).unwrap_or(&false); // 绑定变量 cur
                            app.state.expanded.insert(id.clone(), !cur); // 执行语句
                            app.state.selected_conn = Some(id); // 赋值 app.state.selected_conn
                        } else { // 否则分支
                            app.open_connection(id); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    Pending::Toggle(id) => { // 匹配分支处理
                        let cur = *app.state.expanded.get(&id).unwrap_or(&false); // 绑定变量 cur
                        app.state.expanded.insert(id, !cur); // 执行语句
                    } // 结束代码块
                    Pending::Edit(id) => app.edit_connection(id), // 匹配分支处理
                    Pending::Delete(id) => app.request_delete_connection(id), // 匹配分支处理
                    Pending::Table(id, t) => app.open_table(id, t), // 匹配分支处理
                    Pending::Design(id, t) => app.open_designer(id, Some(t)), // 匹配分支处理
                    Pending::Profiling(id, t) => app.open_profiling(id, t), // 匹配分支处理
                    Pending::Datagen(id, t) => app.open_datagen(id, t), // 匹配分支处理
                    Pending::Masking(id, t) => app.open_masking(id, t), // 匹配分支处理
                    Pending::Dict(id, t) => app.open_dict(id, t), // 匹配分支处理
                    Pending::Export(id, t) => app.open_export(id, t), // 匹配分支处理
                    Pending::DropTable(id, t) => { // 匹配分支处理
                        app.state.dialog = Some(Dialog::Confirm(ConfirmData { // 赋值 app.state.dialog
                            title: "删除表".into(), // 字段/参数 title
                            msg: format!("确定删除表 “{}” 吗？", t), // 字段/参数 msg
                            action: Act::DropTable(id, t), // 字段/参数 action
                        })) // 执行语句
                    } // 结束代码块
                    Pending::Favorite(id, t) => { // 匹配分支处理
                        let key = format!("{}||{}", id, t); // 绑定变量 key
                        if !app.state.store.favorites.contains(&key) { // 条件判断
                            app.state.store.favorites.push(key); // 执行语句
                            app.save_store_ignore_error(); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    Pending::Unfavorite(id, t) => { // 匹配分支处理
                        let key = format!("{}||{}", id, t); // 绑定变量 key
                        app.state.store.favorites.retain(|k| k != &key); // 执行语句
                        app.save_store_ignore_error(); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        }); // 结束代码块
} // 结束代码块

#[allow(clippy::too_many_arguments)] // 忽略指定编译警告
fn tree_item( // 定义函数 tree_item
    ui: &mut egui::Ui, // 字段/参数 ui
    app: &UiDrawCtx<'_>, // 字段/参数 app
    pal: &Palette, // 字段/参数 pal
    conn_id: &str, // 字段/参数 conn_id
    name: &str, // 字段/参数 name
    icon: &str, // 字段/参数 icon
    zoom: f32, // 字段/参数 zoom
    pending: &mut Option<Pending>, // 字段/参数 pending
) { // 执行语句
    let resp = ui.add( // 绑定变量 resp
        egui::Label::new( // 字段/参数 egui
            RichText::new(format!("{} {}", icon, name)) // 执行语句
                .size(12.5 * zoom) // 调用方法 size
                .color(pal.text), // 调用方法 color
        ) // 结束代码块
        .sense(egui::Sense::click()), // 调用方法 sense
    ); // 执行语句
    if resp.clicked() { // 条件判断
        *pending = Some(Pending::Table(conn_id.to_string(), name.to_string())); // 赋值 *pending
    } // 结束代码块
    let cid = conn_id.to_string(); // 绑定变量 cid
    let nm = name.to_string(); // 绑定变量 nm
    let key = format!("{}||{}", conn_id, name); // 绑定变量 key
    let is_fav = app.state.store.favorites.contains(&key); // 绑定变量 is_fav
    resp.context_menu(|ui| { // 执行语句
        if ui.button("打开数据").clicked() { // 条件判断
            *pending = Some(Pending::Table(cid.clone(), nm.clone())); // 赋值 *pending
            ui.close_menu(); // 执行语句
        } // 结束代码块
        if ui.button("设计表").clicked() { // 条件判断
            *pending = Some(Pending::Design(cid.clone(), nm.clone())); // 赋值 *pending
            ui.close_menu(); // 执行语句
        } // 结束代码块
        if ui.button("数据剖析").clicked() { // 条件判断
            *pending = Some(Pending::Profiling(cid.clone(), nm.clone())); // 赋值 *pending
            ui.close_menu(); // 执行语句
        } // 结束代码块
        if ui.button("数据生成").clicked() { // 条件判断
            *pending = Some(Pending::Datagen(cid.clone(), nm.clone())); // 赋值 *pending
            ui.close_menu(); // 执行语句
        } // 结束代码块
        if ui.button("数据脱敏").clicked() { // 条件判断
            *pending = Some(Pending::Masking(cid.clone(), nm.clone())); // 赋值 *pending
            ui.close_menu(); // 执行语句
        } // 结束代码块
        if ui.button("数据字典").clicked() { // 条件判断
            *pending = Some(Pending::Dict(cid.clone(), nm.clone())); // 赋值 *pending
            ui.close_menu(); // 执行语句
        } // 结束代码块
        if ui.button("导出").clicked() { // 条件判断
            *pending = Some(Pending::Export(cid.clone(), nm.clone())); // 赋值 *pending
            ui.close_menu(); // 执行语句
        } // 结束代码块
        if is_fav { // 条件判断
            if ui.button("\u{2605} 取消收藏").clicked() { // 条件判断
                *pending = Some(Pending::Unfavorite(cid.clone(), nm.clone())); // 赋值 *pending
                ui.close_menu(); // 执行语句
            } // 结束代码块
        } else if ui.button("\u{2606} 收藏此表").clicked() { // 否则若满足条件
            *pending = Some(Pending::Favorite(cid.clone(), nm.clone())); // 赋值 *pending
            ui.close_menu(); // 执行语句
        } // 结束代码块
        ui.separator(); // 执行语句
        if ui.button("删除表").clicked() { // 条件判断
            *pending = Some(Pending::DropTable(cid.clone(), nm.clone())); // 赋值 *pending
            ui.close_menu(); // 执行语句
        } // 结束代码块
    }); // 结束代码块
    let _ = Stroke::NONE; // 绑定变量 _
} // 结束代码块
