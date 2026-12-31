//! 监控与 BI 分析工具模块：服务器监控、数据剖析、图表仪表盘与报表生成。

use crate::{header, html_escape, tables_of}; // 引入模块 crate::
use egui::{Color32, Pos2, RichText, Stroke, Vec2}; // 引入模块 egui::
use navicat_domain::sql; // 引入模块 navicat_domain::sql
use navicat_domain::{ChartKind, DbEngine, ObjKind, QueryResult, TabKind, UiDrawCtx}; // 引入模块 navicat_domain::
use navicat_ui_kit::{card, render_result, Palette}; // 引入模块 navicat_ui_kit::

// ---------------- Monitor ----------------（中文说明）
pub(crate) fn monitor(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 monitor
    // 函数 monitor
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Monitor(m) => m.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F4C8} 服务器监控"); // 调用 header
    let need = matches!(&app.state.tabs[idx].kind, TabKind::Monitor(m) if m.stats.is_empty()); // 首次打开或刷新后
    if need { // 条件判断
        // 只在此刻执行可能很慢的 integrity_check
        let stats = app // 绑定变量 stats
            .engines // 调用方法 engines
            .get(&conn_id) // 调用方法 get
            .map(|e| monitor_stats(e.as_ref())) // 映射转换值
            .unwrap_or_else(|| vec![("状态".into(), "未连接".into())]); // 计算一次
        if let TabKind::Monitor(m) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            m.stats = stats; // 赋值 m.stats
        } // 缓存
    } // if 结束
    let stats = match &app.state.tabs[idx].kind { // 绑定变量 stats
        TabKind::Monitor(m) => m.stats.clone(), // 匹配分支处理
        _ => Vec::new(), // 匹配分支处理
    }; // 读取缓存
    let mut refresh = false; // 是否刷新
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        egui::Grid::new("mongrid") // 字段/参数 egui
            .num_columns(2) // 调用方法 num_columns
            .striped(true) // 调用方法 striped
            .spacing([16.0, 6.0]) // 调用方法 spacing
            .show(ui, |ui| { // 调用方法 show
                // 调用 new
                for (k, v) in &stats { // 遍历循环
                    ui.label(RichText::new(k).strong()); // 执行语句
                    ui.label(v); // 执行语句
                    ui.end_row(); // 执行语句
                } // 循环
            }); // 语句
        ui.add_space(8.0); // 语句
        if ui.button("\u{1F504} 刷新").clicked() { // 条件判断
            refresh = true; // 赋值 refresh
        } // 手动刷新，不再每帧做完整扫描
    }); // 语句
    if refresh { // 条件判断
        // 清空缓存，下一帧重新计算
        if let TabKind::Monitor(m) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            m.stats.clear(); // 执行语句
        } // 清空
    } // if 结束
} // 块结束

fn monitor_stats(e: &dyn DbEngine) -> Vec<(String, String)> { // 定义函数 monitor_stats
    // 计算监控指标
    vec![ // 执行语句
        // 指标列表
        ("SQLite 版本".into(), e.sqlite_version()), // 版本
        ( // 开始代码块
            "页大小".into(), // 执行语句
            format!("{} 字节", e.pragma_i64("page_size")), // 格式化字符串
        ), // 页大小
        ("页数量".into(), e.pragma_i64("page_count").to_string()), // 页数量
        ("空闲页".into(), e.pragma_i64("freelist_count").to_string()), // 空闲页
        ( // 开始代码块
            "数据库大小".into(), // 执行语句
            format!("{} KB", e.db_file_size() / 1024), // 格式化字符串
        ), // 文件大小
        ("完整性检查".into(), e.integrity_check()), // 完整性检查
        ("journal_mode".into(), e.pragma_str("journal_mode")), // 日志模式
        ( // 开始代码块
            "表数量".into(), // 执行语句
            e.objects() // 执行语句
                .iter() // 调用方法 iter
                .filter(|o| o.kind == ObjKind::Table) // 按条件过滤
                .count() // 调用方法 count
                .to_string(), // 类型/字符串转换
        ), // 表数量
        ("连接数".into(), "1 (本进程)".into()),     // 连接数
    ] // 列表结束
} // 函数结束


// ---------------- Profiling ----------------（中文说明）
pub(crate) fn profiling(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 profiling
    // 函数 profiling
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Profiling(p) => p.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F50E} 数据剖析"); // 调用 header
    let tables = tables_of(app, &conn_id); // 变量 tables
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind { // 绑定变量 d
            TabKind::Profiling(p) => p, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 d
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label("表:"); // 语句
            egui::ComboBox::from_id_source("prtable") // 字段/参数 egui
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
            if ui // 条件判断
                .button( // 调用方法 button
                    RichText::new("计算统计") // 执行语句
                        .color(pal.contrast_text(pal.accent)) // 调用方法 color
                        .background_color(pal.accent), // 调用方法 background_color
                ) // 结束代码块
                .clicked() // 调用方法 clicked
            { // 开始代码块
                go = true; // 赋值 go
            } // 条件分支
        }); // 语句
        if !d.stats.is_empty() { // 条件判断
            // 条件分支
            ui.add_space(8.0); // 语句
            egui::ScrollArea::vertical() // 字段/参数 egui
                .max_height(400.0) // 调用方法 max_height
                .show(ui, |ui| { // 调用方法 show
                    // 调用 vertical
                    egui::Grid::new("prgrid") // 字段/参数 egui
                        .num_columns(2) // 调用方法 num_columns
                        .striped(true) // 调用方法 striped
                        .spacing([16.0, 4.0]) // 调用方法 spacing
                        .show(ui, |ui| { // 调用方法 show
                            // 调用 new
                            for (k, v) in &d.stats { // 遍历循环
                                ui.label(RichText::new(k).strong().size(12.0)); // 执行语句
                                ui.label(RichText::new(v).size(12.0)); // 执行语句
                                ui.end_row(); // 执行语句
                            } // 循环
                        }); // 语句
                }); // 语句
        } // 块结束
    }); // 语句
    if go { // 条件判断
        // 条件分支
        let table = match &app.state.tabs[idx].kind { // 绑定变量 table
            TabKind::Profiling(p) => p.table.clone(), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 table
        let mut stats = Vec::new(); // 变量 stats
        if let Some(e) = app.engines.get(&conn_id) { // 模式匹配条件分支
            // 条件分支
            let total = e.count(&table); // 整表行数只统计一次
            for c in e.columns(&table) { // 遍历循环
                // 循环
                let cn = sql::quote_ident(&c.name); // 变量 cn
                let nulls: i64 = e // 绑定变量 nulls
                    .query(&format!( // 调用方法 query
                        "SELECT COUNT(*) FROM {} WHERE {} IS NULL", // 执行语句
                        sql::quote_ident(&table), // 字段/参数 sql
                        cn // 执行语句
                    )) // 执行语句
                    .rows // 调用方法 rows
                    .first() // 调用方法 first
                    .and_then(|r| r.first()) // 映射转换值
                    .and_then(|v| v.as_deref()) // 映射转换值
                    .and_then(|s| s.parse().ok()) // 映射转换值
                    .unwrap_or(0); // 变量 nulls
                let distinct: i64 = e // 绑定变量 distinct
                    .query(&format!( // 调用方法 query
                        "SELECT COUNT(DISTINCT {}) FROM {}", // 执行语句
                        cn, // 传入或列举 cn
                        sql::quote_ident(&table) // 字段/参数 sql
                    )) // 执行语句
                    .rows // 调用方法 rows
                    .first() // 调用方法 first
                    .and_then(|r| r.first()) // 映射转换值
                    .and_then(|v| v.as_deref()) // 映射转换值
                    .and_then(|s| s.parse().ok()) // 映射转换值
                    .unwrap_or(0); // 变量 distinct
                stats.push((format!("{} 行数", c.name), total.to_string())); // 语句
                stats.push(( // 执行语句
                    format!("{} 空值/唯一值", c.name), // 格式化字符串
                    format!("{} / {}", nulls, distinct), // 格式化字符串
                )); // 语句
            } // 块结束
              // sample distinct values for first text column（中文说明：列）
            let top = e.query(&format!( // 绑定变量 top
                "SELECT * FROM {} LIMIT 3", // 执行语句
                sql::quote_ident(&table) // 字段/参数 sql
            )); // 变量 top
            stats.push(("样本".into(), format!("{} 行预览", top.rows.len()))); // 语句
        } // 块结束
        if let TabKind::Profiling(p) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            p.stats = stats; // 赋值 p.stats
            p.computed = true; // 赋值 p.computed
        } // 条件分支
        app.log("数据剖析完成"); // 语句
    } // 块结束
} // 块结束


// ---------------- Chart ----------------（中文说明）
pub(crate) fn chart(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 chart
    // 函数 chart
    let mut go = false; // 变量 go
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Chart(c) => c.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F4CA} 图表 / 仪表盘"); // 调用 header
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind { // 绑定变量 d
            TabKind::Chart(c) => c, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 d
        ui.horizontal(|ui| { // 执行语句
            // 语句
            egui::ComboBox::from_id_source("chartkind") // 字段/参数 egui
                .selected_text(match d.kind { // 调用方法 selected_text
                    ChartKind::Bar => "柱状图", // 匹配分支处理
                    ChartKind::Line => "折线图", // 匹配分支处理
                    ChartKind::Pie => "饼图", // 匹配分支处理
                }) // 匹配分支
                .show_ui(ui, |ui| { // 调用方法 show_ui
                    // 语句
                    if ui // 条件判断
                        .selectable_label(matches!(d.kind, ChartKind::Bar), "柱状图") // 调用方法 selectable_label
                        .clicked() // 调用方法 clicked
                    { // 开始代码块
                        d.kind = ChartKind::Bar; // 赋值 d.kind
                    } // 条件分支
                    if ui // 条件判断
                        .selectable_label(matches!(d.kind, ChartKind::Line), "折线图") // 调用方法 selectable_label
                        .clicked() // 调用方法 clicked
                    { // 开始代码块
                        d.kind = ChartKind::Line; // 赋值 d.kind
                    } // 条件分支
                    if ui // 条件判断
                        .selectable_label(matches!(d.kind, ChartKind::Pie), "饼图") // 调用方法 selectable_label
                        .clicked() // 调用方法 clicked
                    { // 开始代码块
                        d.kind = ChartKind::Pie; // 赋值 d.kind
                    } // 条件分支
                }); // 语句
            if ui // 条件判断
                .button( // 调用方法 button
                    RichText::new("\u{25B6} 生成图表") // 执行语句
                        .color(pal.contrast_text(pal.accent)) // 调用方法 color
                        .background_color(pal.accent), // 调用方法 background_color
                ) // 结束代码块
                .clicked() // 调用方法 clicked
            { // 开始代码块
                go = true; // 赋值 go
            } // 条件分支
        }); // 语句
        ui.add( // 执行语句
            egui::TextEdit::multiline(&mut d.sql) // 字段/参数 egui
                .code_editor() // 调用方法 code_editor
                .desired_rows(2) // 调用方法 desired_rows
                .desired_width(f32::INFINITY), // 调用方法 desired_width
        ); // 语句
        if !d.status.is_empty() { // 条件判断
            ui.colored_label(pal.text_dim, &d.status); // 执行语句
        } // 条件分支
    }); // 语句
    if go { // 条件判断
        // 条件分支
        let sql = match &app.state.tabs[idx].kind { // 绑定变量 sql
            TabKind::Chart(c) => c.sql.clone(), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 sql
        let res = if let Some(e) = app.engines.get(&conn_id) { // 绑定变量 res
            e.query(&sql) // 执行语句
        } else { // 否则分支
            Default::default() // 执行语句
        }; // 变量 res
        if let TabKind::Chart(c) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            // 条件分支
            c.status = format!("{} 行", res.rows.len()); // 语句
            c.data = res; // 语句
        } // 块结束
        app.log("图表已生成"); // 语句
    } // 块结束
      // draw chart（中文说明：绘制）
    let (kind, data, lc, vc) = match &app.state.tabs[idx].kind { // 解构绑定变量
        TabKind::Chart(c) => (c.kind, &c.data, c.label_col, c.value_col), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 借用缓存，避免每帧复制
    if data.columns.is_empty() { // 条件判断
        // 条件分支
        ui.centered_and_justified(|ui| { // 执行语句
            ui.label(RichText::new("输入聚合 SQL 并点击“生成图表”").color(pal.text_dim)); // 执行语句
        }); // 语句
        return; // 返回
    } // 块结束
    let avail = ui.available_rect_before_wrap(); // 变量 avail
    let painter = ui.painter_at(avail); // 变量 painter
    painter.rect_filled(avail, 0.0, pal.panel); // 语句
    if data.rows.is_empty() { // 条件判断
        return; // 返回结果
    } // 条件分支
    const CHART_POINT_LIMIT: usize = 200; // 老设备上限制每帧绘制的数据点
    let vals: Vec<(String, f64)> = data // 绑定变量 vals
        .rows // 调用方法 rows
        .iter() // 调用方法 iter
        .take(CHART_POINT_LIMIT) // 调用方法 take
        .map(|r| { // 映射转换值
            // 变量 vals
            let label = r.get(lc).cloned().flatten().unwrap_or_default(); // 变量 label
            let v = r // 绑定变量 v
                .get(vc) // 调用方法 get
                .cloned() // 调用方法 cloned
                .flatten() // 调用方法 flatten
                .and_then(|s| s.parse::<f64>().ok()) // 映射转换值
                .unwrap_or(0.0); // 变量 v
            (label, v) // 语句
        }) // 结束代码块
        .collect(); // 语句
    let maxv = vals.iter().map(|(_, v)| *v).fold(0.0f64, f64::max).max(1.0); // 变量 maxv
    let colors = [ // 绑定变量 colors
        Color32::from_rgb(0x22, 0x74, 0xE8), // 执行语句
        Color32::from_rgb(0x1E, 0x9E, 0x5A), // 执行语句
        Color32::from_rgb(0xE0, 0x8A, 0x1E), // 执行语句
        Color32::from_rgb(0x8E, 0x44, 0xAD), // 执行语句
        Color32::from_rgb(0xC7, 0x46, 0x34), // 执行语句
        Color32::from_rgb(0x29, 0xB5, 0xE8), // 执行语句
    ]; // 变量 colors
    match kind { // 模式匹配分支
        // 分支匹配
        ChartKind::Bar => { // 匹配分支处理
            // 匹配分支
            let n = vals.len(); // 变量 n
            let bw = (avail.width() - 80.0) / n as f32 * 0.7; // 变量 bw
            let gap = (avail.width() - 80.0) / n as f32; // 变量 gap
            let base = avail.bottom() - 40.0; // 变量 base
            let hmax = avail.height() - 80.0; // 变量 hmax
            for (i, (label, v)) in vals.iter().enumerate() { // 遍历循环
                // 循环
                let x = avail.left() + 50.0 + i as f32 * gap; // 变量 x
                let h = (v / maxv) as f32 * hmax; // 变量 h
                let rect = egui::Rect::from_min_size(Pos2::new(x, base - h), Vec2::new(bw, h)); // 变量 rect
                painter.rect_filled(rect, 3.0, colors[i % colors.len()]); // 语句
                painter.text( // 执行语句
                    Pos2::new(x + bw / 2.0, base + 12.0), // 执行语句
                    egui::Align2::CENTER_CENTER, // 字段/参数 egui
                    label, // 传入或列举 label
                    egui::FontId::proportional(11.0), // 字段/参数 egui
                    pal.text_dim, // 执行语句
                ); // 语句
                painter.text( // 执行语句
                    Pos2::new(x + bw / 2.0, base - h - 10.0), // 执行语句
                    egui::Align2::CENTER_CENTER, // 字段/参数 egui
                    format!("{:.0}", v), // 格式化字符串
                    egui::FontId::proportional(10.0), // 字段/参数 egui
                    pal.text, // 执行语句
                ); // 语句
            } // 块结束
            painter.line_segment( // 执行语句
                [ // 开始代码块
                    Pos2::new(avail.left() + 45.0, base), // 执行语句
                    Pos2::new(avail.right() - 10.0, base), // 执行语句
                ], // 结束代码块
                Stroke::new(1.0_f32, pal.border), // 执行语句
            ); // 语句
        } // 块结束
        ChartKind::Line => { // 匹配分支处理
            // 匹配分支
            let n = vals.len(); // 变量 n
            let w = avail.width() - 80.0; // 变量 w
            let h = avail.height() - 80.0; // 变量 h
            let base = avail.bottom() - 40.0; // 变量 base
            let step = if n > 1 { w / (n - 1) as f32 } else { w }; // 变量 step
            let mut pts = Vec::new(); // 变量 pts
            for (i, (_, v)) in vals.iter().enumerate() { // 遍历循环
                // 循环
                let x = avail.left() + 50.0 + i as f32 * step; // 变量 x
                let y = base - (v / maxv) as f32 * h; // 变量 y
                pts.push(Pos2::new(x, y)); // 语句
            } // 块结束
            for w2 in pts.windows(2) { // 遍历循环
                painter.line_segment([w2[0], w2[1]], Stroke::new(2.0_f32, pal.accent)); // 执行语句
            } // 循环
            for (i, p) in pts.iter().enumerate() { // 遍历循环
                painter.circle_filled(*p, 3.5, colors[i % colors.len()]); // 执行语句
            } // 循环
        } // 块结束
        ChartKind::Pie => { // 匹配分支处理
            // 匹配分支
            let total: f64 = vals.iter().map(|(_, v)| *v).sum::<f64>().max(1.0); // 变量 total
            let center = avail.center(); // 变量 center
            let radius = (avail.height().min(avail.width()) * 0.4).min(200.0); // 变量 radius
            let mut start = 0.0f64; // 变量 start
            for (i, (label, v)) in vals.iter().enumerate() { // 遍历循环
                // 循环
                let frac = v / total; // 变量 frac
                let end = start + frac * std::f64::consts::TAU; // 变量 end
                draw_wedge( // 调用 draw_wedge
                    &painter, // 执行语句
                    center, // 传入或列举 center
                    radius, // 传入或列举 radius
                    start, // 传入或列举 start
                    end, // 传入或列举 end
                    colors[i % colors.len()], // 执行语句
                ); // 调用 draw_wedge
                let mid = (start + end) / 2.0; // 变量 mid
                let lp = center // 绑定变量 lp
                    + Vec2::new( // 执行语句
                        (radius * 0.65 * mid.cos() as f32), // 执行语句
                        (radius * 0.65 * mid.sin() as f32), // 执行语句
                    ); // 变量 lp
                painter.text( // 执行语句
                    lp, // 传入或列举 lp
                    egui::Align2::CENTER_CENTER, // 字段/参数 egui
                    format!("{} {:.0}%", label, frac * 100.0), // 格式化字符串
                    egui::FontId::proportional(10.0), // 字段/参数 egui
                    Color32::WHITE, // 执行语句
                ); // 语句
                start = end; // 语句
            } // 块结束
        } // 块结束
    } // 块结束
    if data.rows.len() > CHART_POINT_LIMIT { // 条件判断
        // 数据被限幅
        painter.text( // 执行语句
            avail.left_top() + Vec2::new(8.0, 8.0), // 执行语句
            egui::Align2::LEFT_TOP, // 字段/参数 egui
            format!( // 格式化字符串
                "仅显示前 {} 个数据点（共 {} 个）", // 执行语句
                CHART_POINT_LIMIT, // 构造或分支 CHART_POINT_LIMIT
                data.rows.len() // 执行语句
            ), // 结束代码块
            egui::FontId::proportional(11.0), // 字段/参数 egui
            pal.warn, // 执行语句
        ); // 提示
    } // if 结束
} // 块结束

fn draw_wedge(p: &egui::Painter, c: Pos2, r: f32, a0: f64, a1: f64, color: Color32) { // 定义函数 draw_wedge
    // 函数 draw_wedge
    let steps = 24; // 变量 steps
    let mut pts = vec![c]; // 变量 pts
    for i in 0..=steps { // 遍历循环
        // 循环
        let a = a0 + (a1 - a0) * i as f64 / steps as f64; // 变量 a
        pts.push(c + Vec2::new((r * a.cos() as f32), (r * a.sin() as f32))); // 语句
    } // 块结束
    p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE)); // 语句
} // 块结束


// ---------------- Report ----------------（中文说明：端口）
pub(crate) fn report(app: &mut UiDrawCtx<'_>, pal: &Palette, ui: &mut egui::Ui, idx: usize) { // 定义公开函数 report
    // 函数 report
    let mut go = false; // 变量 go
    let mut export = false; // 变量 export
    let conn_id = match &app.state.tabs[idx].kind { // 绑定变量 conn_id
        TabKind::Report(r) => r.conn_id.clone(), // 匹配分支处理
        _ => return, // 匹配分支处理
    }; // 变量 conn_id
    header(app, pal, ui, &conn_id, "\u{1F4CB} 报表"); // 调用 header
    card(pal).show(ui, |ui| { // 调用 card
        // 调用 card
        let d = match &mut app.state.tabs[idx].kind { // 绑定变量 d
            TabKind::Report(r) => r, // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 d
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label("标题:"); // 语句
            ui.add(egui::TextEdit::singleline(&mut d.title).desired_width(300.0)); // 语句
            if ui // 条件判断
                .button( // 调用方法 button
                    RichText::new("生成报表") // 执行语句
                        .color(pal.contrast_text(pal.accent)) // 调用方法 color
                        .background_color(pal.accent), // 调用方法 background_color
                ) // 结束代码块
                .clicked() // 调用方法 clicked
            { // 开始代码块
                go = true; // 赋值 go
            } // 条件分支
            if ui // 条件判断
                .add_enabled(d.computed, egui::Button::new("导出 HTML")) // 调用方法 add_enabled
                .clicked() // 调用方法 clicked
            { // 开始代码块
                export = true; // 赋值 export
            } // 仅导出已生成结果
        }); // 语句
        ui.add( // 执行语句
            egui::TextEdit::multiline(&mut d.sql) // 字段/参数 egui
                .code_editor() // 调用方法 code_editor
                .desired_rows(2) // 调用方法 desired_rows
                .desired_width(f32::INFINITY), // 调用方法 desired_width
        ); // 语句
        if !d.status.is_empty() { // 条件判断
            ui.colored_label(pal.text_dim, &d.status); // 执行语句
        } // 条件分支
    }); // 语句
    if go { // 条件判断
        // 条件分支
        let sql = match &app.state.tabs[idx].kind { // 绑定变量 sql
            TabKind::Report(r) => r.sql.clone(), // 匹配分支处理
            _ => return, // 匹配分支处理
        }; // 变量 sql
        let res = if let Some(e) = app.engines.get(&conn_id) { // 绑定变量 res
            e.query(&sql) // 执行语句
        } else { // 否则分支
            Default::default() // 执行语句
        }; // 只在点击时查询
        let status = match &res.error { // 绑定变量 status
            // 生成状态
            Some(e) => format!("查询失败: {e}"), // 失败信息
            None if res.truncated => format!( // 匹配分支处理
                "{} 行（已截断，仅显示前 {} 行）", // 执行语句
                res.rows.len(), // 执行语句
                res.rows.len() // 执行语句
            ), // 截断提示
            None => format!("{} 行", res.rows.len()), // 正常行数
        }; // match 结束
        if let TabKind::Report(r) = &mut app.state.tabs[idx].kind { // 模式匹配条件分支
            // 写回缓存
            r.data = res; // 保存结果
            r.computed = true; // 标记已生成
            r.status = status.clone(); // 状态
        } // if 结束
        app.log(format!("报表已生成：{status}")); // 记录日志
    } // 块结束
    let (computed, title) = match &app.state.tabs[idx].kind { // 解构绑定变量
        // 读取缓存，不再每帧查询
        TabKind::Report(r) => (r.computed, r.title.clone()), // 报表字段
        _ => return,                                         // 非报表
    }; // match 结束
    if computed { // 条件判断
        // 已生成
        if let TabKind::Report(r) = &app.state.tabs[idx].kind { // 模式匹配条件分支
            render_report(ui, &pal, &r.data); // 调用 render_report
        } // 借用缓存结果，避免复制大量行
    } else { // 否则分支
        // 未生成
        ui.centered_and_justified(|ui| { // 执行语句
            // 空态
            ui.label( // 执行语句
                RichText::new("输入 SQL 后点击“生成报表”。结果会被缓存，不会每帧重复查询。") // 执行语句
                    .color(pal.text_dim), // 调用方法 color
            ); // 提示
        }); // 居中结束
    } // if 结束
    if export { // 条件判断
        // 条件分支
        if !computed { // 条件判断
            return; // 返回结果
        } // 未生成时不导出
        let path = app.services.default_export_dir() // 绑定变量 path
            .join(format!("{}.html", sanitize(&title))); // 变量 path
        let write_result = match &app.state.tabs[idx].kind { // 绑定变量 write_result
            // 只借用缓存数据
            TabKind::Report(r) => std::fs::write(&path, report_html(&title, &r.data)), // 写入 HTML
            _ => return,                                                               // 非报表
        }; // match 结束
        match write_result { // 模式匹配分支
            // 写入
            Ok(_) => app.log(format!("报表已导出: {}", path.to_string_lossy())), // 成功
            Err(e) => app.log(format!("报表导出失败: {e}")),                     // 失败不谎报成功
        } // match 结束
    } // 块结束
} // 块结束

fn sanitize(s: &str) -> String { // 定义函数 sanitize
    s.chars() // 执行语句
        .map(|c| if c.is_alphanumeric() { c } else { '_' }) // 映射转换值
        .collect() // 收集为集合
} // 函数 sanitize

fn render_report( // 定义函数 render_report
    ui: &mut egui::Ui, // 字段/参数 ui
    pal: &Palette, // 字段/参数 pal
    res: &QueryResult, // 字段/参数 res
) { // 执行语句
    // 函数 render_report
    ui.separator(); // 语句
    egui::ScrollArea::both().max_height(420.0).show(ui, |ui| { // 字段/参数 egui
        render_result(ui, pal, res); // 调用 render_result
    }); // 调用 both
} // 块结束

fn report_html(title: &str, res: &QueryResult) -> String { // 定义函数 report_html
    // 函数 report_html
    let title = html_escape(title); // 防止标题注入 HTML/脚本
    let mut h = format!("<!doctype html><meta charset='utf-8'><title>{}</title><h2>{}</h2><table border=1 cellspacing=0 cellpadding=6><tr>", title, title); // 变量 h
    for c in &res.columns { // 遍历循环
        h.push_str(&format!("<th>{}</th>", html_escape(c))); // 执行语句
    } // 列名转义
    h.push_str("</tr>"); // 语句
    for row in &res.rows { // 遍历循环
        // 循环
        h.push_str("<tr>"); // 语句
        for v in row { // 遍历循环
            h.push_str(&format!( // 执行语句
                "<td>{}</td>", // 执行语句
                html_escape(v.as_deref().unwrap_or("")) // 调用 html_escape
            )); // 执行语句
        } // 单元格转义，防存储型 XSS
        h.push_str("</tr>"); // 语句
    } // 块结束
    h.push_str("</table>"); // 语句
    h // 语句
} // 块结束

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn html_report_escapes_title_and_cells() { // 定义函数 html_report_escapes_title_and_cells
        let result = QueryResult { // 绑定变量 result
            columns: vec!["<script>".into()], // 字段/参数 columns
            rows: vec![vec![Some("<img src=x onerror=alert(1)>".into())]], // 字段/参数 rows
            is_select: true, // 字段/参数 is_select
            ..Default::default() // 链式调用
        }; // 结束代码块
        let html = report_html("<script>alert(1)</script>", &result); // 绑定变量 html
        assert!(!html.contains("<script>")); // 断言校验结果
        assert!(!html.contains("<img src=x")); // 断言校验结果
        assert!(html.contains("&lt;script&gt;")); // 断言校验结果
        assert!(html.contains("&lt;img src=x onerror=alert(1)&gt;")); // 断言校验结果
    } // 结束代码块
} // 结束代码块
