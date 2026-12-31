//! 内置中文字体注册器（独立成包以冻结 10 MB 静态字体字节块）。

/// 将内置 NotoSansSC 字体注册到 egui 上下文的 Proportion / Monospace 字体族。
pub fn install_fonts(ctx: &egui::Context) { // 定义公开函数 install_fonts
    let mut fonts = egui::FontDefinitions::default(); // 声明可变变量 fonts
    let cjk = // 绑定变量 cjk
        egui::FontData::from_owned(include_bytes!("../../../assets/NotoSansSC-Regular.ttf").to_vec()); // 字段/参数 egui
    fonts.font_data.insert("noto_sc".to_owned(), cjk); // 执行语句
    if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) { // 模式匹配条件分支
        fam.push("noto_sc".to_owned()); // 执行语句
    } // 结束代码块
    if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Monospace) { // 模式匹配条件分支
        fam.push("noto_sc".to_owned()); // 执行语句
    } // 结束代码块
    ctx.set_fonts(fonts); // 执行语句
} // 结束代码块
