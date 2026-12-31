//! 纯标准库路径比较辅助函数。

use std::path::{Path, PathBuf}; // 引入模块 std::path::

fn comparable_path(path: &Path) -> PathBuf { // 定义函数 comparable_path
    if let Ok(path) = std::fs::canonicalize(path) { // 模式匹配条件分支
        return path; // 返回结果
    } // 结束代码块
    if path.is_absolute() { // 条件判断
        return path.to_path_buf(); // 返回结果
    } // 结束代码块
    std::env::current_dir() // 字段/参数 std
        .map(|cwd| cwd.join(path)) // 映射转换值
        .unwrap_or_else(|_| path.to_path_buf()) // 调用方法 unwrap_or_else
} // 结束代码块

/// 判断两个路径是否指向同一位置（Windows 下不区分大小写）。
pub fn same_path(left: &Path, right: &Path) -> bool { // 定义公开函数 same_path
    let left = comparable_path(left); // 绑定变量 left
    let right = comparable_path(right); // 绑定变量 right
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        left.to_string_lossy() // 执行语句
            .eq_ignore_ascii_case(&right.to_string_lossy()) // 调用方法 eq_ignore_ascii_case
    } // 结束代码块
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        left == right // 执行语句
    } // 结束代码块
} // 结束代码块
