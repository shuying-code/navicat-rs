//! 跨视图复用的通用 UI 组件（卡片、徽标、工具栏页眉与查询结果表）。

use crate::theme::Palette;
use egui::{Color32, RichText, Stroke};
use navicat_domain::{short_id, QueryResult, UiDrawCtx, QUERY_PAGE_ROWS};

/// 统一卡片容器样式。
pub fn card(pal: &Palette) -> egui::Frame {
    egui::Frame::none()
        .fill(pal.panel)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(egui::Rounding::same(8.0))
        .inner_margin(egui::Margin::same(14.0))
}

/// 小徽标（带半透明底色的小标签）。
pub fn mini_badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::none()
        .fill(color.gamma_multiply(0.15))
        .rounding(egui::Rounding::same(6.0))
        .inner_margin(egui::Margin::symmetric(6.0, 2.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).color(color));
        });
}

/// 连接徽标（引擎简写 + 短 id）。
pub fn conn_badge(ui: &mut egui::Ui, app: &UiDrawCtx<'_>, conn_id: &str) {
    if let Some(c) = app.conn(conn_id) {
        egui::Frame::none()
            .fill(c.color32().gamma_multiply(0.15))
            .rounding(egui::Rounding::same(5.0))
            .inner_margin(egui::Margin::symmetric(6.0, 2.0))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!("{} {}", c.kind.short(), short_id(&c.id)))
                        .size(11.0)
                        .color(c.color32()),
                );
            });
    }
}

/// 工具页顶部统一页眉条。
pub fn tool_header(
    ui: &mut egui::Ui,
    app: &UiDrawCtx<'_>,
    pal: &Palette,
    conn_id: &str,
    title: &str,
) {
    egui::Frame::none()
        .fill(pal.panel)
        .inner_margin(egui::Margin::symmetric(8.0, 5.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if !conn_id.is_empty() {
                    conn_badge(ui, app, conn_id);
                }
                ui.label(RichText::new(title).strong().size(14.0));
            });
        });
    ui.separator();
}

/// 完整渲染查询结果为网格。
pub fn render_result(ui: &mut egui::Ui, pal: &Palette, r: &QueryResult) {
    let _ = render_result_limited(ui, pal, r, usize::MAX);
}

/// 渲染限定行数的查询结果，返回用户是否点击了“显示更多”。
pub fn render_result_limited(
    ui: &mut egui::Ui,
    pal: &Palette,
    r: &QueryResult,
    max_rows: usize,
) -> bool {
    if let Some(e) = &r.error {
        ui.colored_label(pal.danger, format!("\u{2716} {}", e));
        return false;
    }
    if !r.is_select {
        ui.label(
            RichText::new(format!(
                "\u{2714} 执行成功，{} 行受影响，用时 {:.1} ms",
                r.affected, r.elapsed_ms
            ))
            .color(pal.success),
        );
        return false;
    }
    if r.truncated {
        ui.colored_label(
            pal.warn,
            format!(
                "结果已截断，仅显示前 {} 行；请加 LIMIT 或使用导出获取完整数据。",
                r.rows.len()
            ),
        );
        ui.add_space(4.0);
    }
    let shown = max_rows.min(r.rows.len());
    let mut more = false;
    egui::ScrollArea::both()
        .id_source(("res", r.statement.len()))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Grid::new("resgrid")
                .striped(true)
                .min_col_width(50.0)
                .spacing([1.0, 1.0])
                .show(ui, |ui| {
                    for c in &r.columns {
                        ui.label(RichText::new(c).size(12.0).strong().color(pal.text));
                    }
                    ui.end_row();
                    for row in r.rows.iter().take(shown) {
                        for v in row {
                            match v {
                                Some(s) => {
                                    ui.label(RichText::new(s).size(12.0));
                                }
                                None => {
                                    ui.label(RichText::new("NULL").size(12.0).color(pal.text_dim));
                                }
                            }
                        }
                        ui.end_row();
                    }
                });
        });
    if shown < r.rows.len() {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("已显示 {shown} / {} 行", r.rows.len()))
                    .size(11.0)
                    .color(pal.text_dim),
            );
            if ui
                .button(format!("显示更多 (+{})", QUERY_PAGE_ROWS))
                .clicked()
            {
                more = true;
            }
        });
    }
    more
}
