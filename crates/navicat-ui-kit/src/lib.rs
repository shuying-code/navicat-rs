//! 主题、中文字体注册与通用 UI 组件库。
//! 将数 MB 的 NotoSansSC 字体常量冻结在此稳定底层 crate 中，避免高频修改业务 UI 时反复重编。

pub mod fonts; // 声明子模块 fonts
pub mod theme; // 声明子模块 theme
pub mod widgets; // 声明子模块 widgets

pub use fonts::install_fonts; // 引入模块 fonts::install_fonts
pub use theme::{apply_theme, dark, forest, graphite, is_dark, label_of, light, midnight, palette, sand, Palette, ThemeInfo, THEMES}; // 引入模块 theme::
pub use widgets::{card, conn_badge, mini_badge, render_result, render_result_limited, tool_header}; // 引入模块 widgets::
