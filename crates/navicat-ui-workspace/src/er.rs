use egui::{Color32, Pos2, Rect, RichText, Stroke, Vec2}; // 引入模块 egui::
use navicat_domain::{TabKind, UiDrawCtx}; // 引入模块 navicat_domain::
use navicat_ui_kit::{conn_badge, Palette}; // 引入模块 navicat_ui_kit::

pub fn draw(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 draw
    let mut refresh = false; // 声明可变变量 refresh
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Er(e) => e.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 结束代码块
    egui::Frame::none() // 字段/参数 egui
        .fill(pal.panel) // 调用方法 fill
        .inner_margin(egui::Margin::symmetric(8.0, 5.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            ui.horizontal(|ui| { // 执行语句
                conn_badge(ui, app, &conn_id); // 调用 conn_badge
                ui.label(RichText::new("\u{1F5FA} ER 图 / 模型").strong().size(14.0)); // 执行语句
                ui.separator(); // 执行语句
                if ui.button("\u{1F504} 刷新").clicked() { // 条件判断
                    refresh = true; // 赋值 refresh
                } // 结束代码块
                if let TabKind::Er(e) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
                    ui.label("缩放:"); // 执行语句
                    ui.add(egui::Slider::new(&mut e.zoom, 0.4..=2.0).show_value(false)); // 执行语句
                    ui.label(format!("{} 张表 · {} 个外键", e.tables.len(), e.fks.len())); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
    ui.separator(); // 执行语句

    let avail = ui.available_rect_before_wrap(); // 绑定变量 avail
    let painter = ui.painter_at(avail); // 绑定变量 painter
    painter.rect_filled(avail, 0.0, pal.bg); // 执行语句
    let grid = 24.0; // 绑定变量 grid
    let mut gx = avail.left(); // 声明可变变量 gx
    while gx < avail.right() { // 条件循环
        let mut gy = avail.top(); // 声明可变变量 gy
        while gy < avail.bottom() { // 条件循环
            painter.circle_filled(Pos2::new(gx, gy), 0.6, pal.border); // 执行语句
            gy += grid; // 执行语句
        } // 结束代码块
        gx += grid; // 执行语句
    } // 结束代码块

    let e = match &mut app.state.tabs[idx].kind { // 绑定变量 e
        TabKind::Er(e) => e, // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 结束代码块
    let zoom = e.zoom; // 绑定变量 zoom
    let origin = avail.min; // 绑定变量 origin
    let mut centers = std::collections::HashMap::new(); // 声明可变变量 centers
    for (child, _cc, parent, _pc) in &e.fks { // 遍历循环
        if let (Some(cp), Some(pp)) = (e.pos.get(child), e.pos.get(parent)) { // 模式匹配条件分支
            let c = origin + Vec2::new(cp.0 + 100.0, cp.1 + 20.0) * zoom; // 绑定变量 c
            let p = origin + Vec2::new(pp.0 + 100.0, pp.1 + 20.0) * zoom; // 绑定变量 p
            painter.line_segment([c, p], Stroke::new(1.4_f32, pal.accent.gamma_multiply(0.7))); // 执行语句
            painter.circle_filled(p, 3.0, pal.accent); // 执行语句
        } // 结束代码块
    } // 结束代码块
    let mut i = 0; // 声明可变变量 i
    for (name, cols) in &e.tables { // 遍历循环
        let p = e // 绑定变量 p
            .pos // 调用方法 pos
            .get(name) // 调用方法 get
            .copied() // 调用方法 copied
            .unwrap_or((40.0, 40.0 + i as f32 * 30.0)); // 调用方法 unwrap_or
        i += 1; // 执行语句
        let w = 210.0 * zoom; // 绑定变量 w
        let head_h = 26.0 * zoom; // 绑定变量 head_h
        let row_h = 17.0 * zoom; // 绑定变量 row_h
        let h = head_h + row_h * cols.len() as f32 + 6.0 * zoom; // 绑定变量 h
        let rect = Rect::from_min_size(origin + Vec2::new(p.0, p.1) * zoom, Vec2::new(w, h)); // 绑定变量 rect
        painter.rect_filled(rect, 6.0, pal.panel); // 执行语句
        painter.rect_stroke(rect, 6.0, Stroke::new(1.2_f32, pal.border)); // 执行语句
        let head = Rect::from_min_size(rect.min, Vec2::new(w, head_h)); // 绑定变量 head
        painter.rect_filled(head, 6.0, pal.accent); // 执行语句
        painter.text( // 执行语句
            head.center(), // 执行语句
            egui::Align2::CENTER_CENTER, // 字段/参数 egui
            name, // 传入或列举 name
            egui::FontId::proportional(13.0 * zoom.min(1.3)), // 字段/参数 egui
            Color32::WHITE, // 执行语句
        ); // 执行语句
        for (ci, c) in cols.iter().enumerate() { // 遍历循环
            let y = rect.min.y + head_h + row_h * ci as f32 + row_h * 0.5; // 绑定变量 y
            painter.text( // 执行语句
                Pos2::new(rect.min.x + 10.0 * zoom, y), // 执行语句
                egui::Align2::LEFT_CENTER, // 字段/参数 egui
                c, // 传入或列举 c
                egui::FontId::proportional(11.5), // 字段/参数 egui
                pal.text, // 执行语句
            ); // 执行语句
        } // 结束代码块
        centers.insert(name.clone(), rect.center()); // 执行语句
    } // 结束代码块
    if e.tables.is_empty() { // 条件判断
        painter.text( // 执行语句
            avail.center(), // 执行语句
            egui::Align2::CENTER_CENTER, // 字段/参数 egui
            "无表可显示", // 执行语句
            egui::FontId::proportional(16.0), // 字段/参数 egui
            pal.text_dim, // 执行语句
        ); // 执行语句
    } // 结束代码块
    if refresh { // 条件判断
        app.open_er(conn_id); // 执行语句
    } // 结束代码块
} // 结束代码块
