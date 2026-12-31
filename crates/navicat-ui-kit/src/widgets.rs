//! 跨视图复用的通用 UI 组件（卡片、徽标、工具栏页眉与查询结果表）。

use crate::theme::Palette; // 引入模块 crate::theme::Palette
use egui::{Color32, RichText, Stroke}; // 引入模块 egui::
use navicat_domain::{short_id, QueryResult, UiDrawCtx, QUERY_PAGE_ROWS}; // 引入模块 navicat_domain::

/// 统一卡片容器样式。
pub fn card(pal: &Palette) -> egui::Frame { // 定义公开函数 card
    egui::Frame::none() // 字段/参数 egui
        .fill(pal.panel) // 调用方法 fill
        .stroke(Stroke::new(1.0_f32, pal.border)) // 调用方法 stroke
        .rounding(egui::Rounding::same(8.0)) // 调用方法 rounding
        .inner_margin(egui::Margin::same(14.0)) // 调用方法 inner_margin
} // 结束代码块

/// 小徽标（带半透明底色的小标签）。
pub fn mini_badge(ui: &mut egui::Ui, text: &str, color: Color32) { // 定义公开函数 mini_badge
    egui::Frame::none() // 字段/参数 egui
        .fill(color.gamma_multiply(0.15)) // 调用方法 fill
        .rounding(egui::Rounding::same(6.0)) // 调用方法 rounding
        .inner_margin(egui::Margin::symmetric(6.0, 2.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            ui.label(RichText::new(text).size(11.0).color(color)); // 执行语句
        }); // 结束代码块
} // 结束代码块

/// 连接徽标（引擎简写 + 短 id）。
pub fn conn_badge(ui: &mut egui::Ui, app: &UiDrawCtx<'_>, conn_id: &str) { // 定义公开函数 conn_badge
    if let Some(c) = app.conn(conn_id) { // 模式匹配条件分支
        egui::Frame::none() // 字段/参数 egui
            .fill(c.color32().gamma_multiply(0.15)) // 调用方法 fill
            .rounding(egui::Rounding::same(5.0)) // 调用方法 rounding
            .inner_margin(egui::Margin::symmetric(6.0, 2.0)) // 调用方法 inner_margin
            .show(ui, |ui| { // 调用方法 show
                ui.label( // 执行语句
                    RichText::new(format!("{} {}", c.kind.short(), short_id(&c.id))) // 执行语句
                        .size(11.0) // 调用方法 size
                        .color(c.color32()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 工具页顶部统一页眉条。
pub fn tool_header( // 定义公开函数 tool_header
    ui: &mut egui::Ui, // 字段/参数 ui
    app: &UiDrawCtx<'_>, // 字段/参数 app
    pal: &Palette, // 字段/参数 pal
    conn_id: &str, // 字段/参数 conn_id
    title: &str, // 字段/参数 title
) { // 执行语句
    egui::Frame::none() // 字段/参数 egui
        .fill(pal.panel) // 调用方法 fill
        .inner_margin(egui::Margin::symmetric(8.0, 5.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            ui.horizontal(|ui| { // 执行语句
                if !conn_id.is_empty() { // 条件判断
                    conn_badge(ui, app, conn_id); // 调用 conn_badge
                } // 结束代码块
                ui.label(RichText::new(title).strong().size(14.0)); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
    ui.separator(); // 执行语句
} // 结束代码块

/// 完整渲染查询结果为网格。
pub fn render_result(ui: &mut egui::Ui, pal: &Palette, r: &QueryResult) { // 定义公开函数 render_result
    let _ = render_result_limited(ui, pal, r, usize::MAX); // 绑定变量 _
} // 结束代码块

/// 渲染限定行数的查询结果，返回用户是否点击了“显示更多”。
pub fn render_result_limited( // 定义公开函数 render_result_limited
    ui: &mut egui::Ui, // 字段/参数 ui
    pal: &Palette, // 字段/参数 pal
    r: &QueryResult, // 字段/参数 r
    max_rows: usize, // 字段/参数 max_rows
) -> bool { // 执行语句
    if let Some(e) = &r.error { // 模式匹配条件分支
        ui.colored_label(pal.danger, format!("\u{2716} {}", e)); // 执行语句
        return false; // 返回结果
    } // 结束代码块
    if !r.is_select { // 条件判断
        ui.label( // 执行语句
            RichText::new(format!( // 执行语句
                "\u{2714} 执行成功，{} 行受影响，用时 {:.1} ms", // 执行语句
                r.affected, r.elapsed_ms // 执行语句
            )) // 执行语句
            .color(pal.success), // 调用方法 color
        ); // 执行语句
        return false; // 返回结果
    } // 结束代码块
    if r.truncated { // 条件判断
        ui.colored_label( // 执行语句
            pal.warn, // 执行语句
            format!( // 格式化字符串
                "结果已截断，仅显示前 {} 行；请加 LIMIT 或使用导出获取完整数据。", // 执行语句
                r.rows.len() // 执行语句
            ), // 结束代码块
        ); // 执行语句
        ui.add_space(4.0); // 执行语句
    } // 结束代码块
    let shown = max_rows.min(r.rows.len()); // 绑定变量 shown
    let mut more = false; // 声明可变变量 more
    egui::ScrollArea::both() // 字段/参数 egui
        .id_source(("res", r.statement.len())) // 调用方法 id_source
        .auto_shrink([false, false]) // 调用方法 auto_shrink
        .show(ui, |ui| { // 调用方法 show
            egui::Grid::new("resgrid") // 字段/参数 egui
                .striped(true) // 调用方法 striped
                .min_col_width(50.0) // 调用方法 min_col_width
                .spacing([1.0, 1.0]) // 调用方法 spacing
                .show(ui, |ui| { // 调用方法 show
                    for c in &r.columns { // 遍历循环
                        ui.label(RichText::new(c).size(12.0).strong().color(pal.text)); // 执行语句
                    } // 结束代码块
                    ui.end_row(); // 执行语句
                    for row in r.rows.iter().take(shown) { // 遍历循环
                        for v in row { // 遍历循环
                            match v { // 模式匹配分支
                                Some(s) => { // 构造有值选项
                                    ui.label(RichText::new(s).size(12.0)); // 执行语句
                                } // 结束代码块
                                None => { // 匹配分支处理
                                    ui.label(RichText::new("NULL").size(12.0).color(pal.text_dim)); // 执行语句
                                } // 结束代码块
                            } // 结束代码块
                        } // 结束代码块
                        ui.end_row(); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
        }); // 结束代码块
    if shown < r.rows.len() { // 条件判断
        ui.horizontal(|ui| { // 执行语句
            ui.label( // 执行语句
                RichText::new(format!("已显示 {shown} / {} 行", r.rows.len())) // 执行语句
                    .size(11.0) // 调用方法 size
                    .color(pal.text_dim), // 调用方法 color
            ); // 执行语句
            if ui // 条件判断
                .button(format!("显示更多 (+{})", QUERY_PAGE_ROWS)) // 调用方法 button
                .clicked() // 调用方法 clicked
            { // 开始代码块
                more = true; // 赋值 more
            } // 结束代码块
        }); // 结束代码块
    } // 结束代码块
    more // 执行语句
} // 结束代码块
