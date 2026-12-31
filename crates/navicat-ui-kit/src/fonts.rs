//! 内置中文字体注册器（独立成包以冻结 10 MB 静态字体字节块）。

/// 将内置 NotoSansSC 字体注册到 egui 上下文的 Proportion / Monospace 字体族。
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let cjk =
        egui::FontData::from_owned(include_bytes!("../../../assets/NotoSansSC-Regular.ttf").to_vec());
    fonts.font_data.insert("noto_sc".to_owned(), cjk);
    if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        fam.push("noto_sc".to_owned());
    }
    if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        fam.push("noto_sc".to_owned());
    }
    ctx.set_fonts(fonts);
}
