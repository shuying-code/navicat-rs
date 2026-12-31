use anyhow::{anyhow, Result}; // 引入模块 anyhow::
pub use navicat_domain::fs::same_path; // 引入模块 navicat_domain::fs::same_path
use std::path::Path; // 引入模块 std::path::Path

pub fn replace_file(source: &Path, destination: &Path) -> Result<()> { // 定义公开函数 replace_file
    if same_path(source, destination) { // 条件判断
        return Err(anyhow!("源文件和目标文件相同: {}", destination.display())); // 返回结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        use std::os::windows::ffi::OsStrExt; // 引入模块 std::os::windows::ffi::OsStrExt
        use winapi::um::errhandlingapi::GetLastError; // 引入模块 winapi::um::errhandlingapi::GetLastError
        use winapi::um::winbase::{MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH}; // 引入模块 winapi::um::winbase::

        let wide = |path: &Path| -> Vec<u16> { // 绑定变量 wide
            path.as_os_str() // 执行语句
                .encode_wide() // 调用方法 encode_wide
                .chain(std::iter::once(0)) // 调用方法 chain
                .collect() // 收集为集合
        }; // 结束代码块
        let source = wide(source); // 绑定变量 source
        let destination = wide(destination); // 绑定变量 destination
        let ok = unsafe { // 绑定变量 ok
            MoveFileExW( // 调用 MoveFileExW
                source.as_ptr(), // 执行语句
                destination.as_ptr(), // 执行语句
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH, // 执行语句
            ) // 结束代码块
        }; // 结束代码块
        if ok == 0 { // 条件判断
            let code = unsafe { GetLastError() }; // 绑定变量 code
            return Err(anyhow!("替换文件失败（Windows 错误码 {code}）")); // 返回结果
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        std::fs::rename(source, destination).map_err(|err| { // 字段/参数 std
            anyhow!( // 执行语句
                "替换文件失败: {} -> {}: {err}", // 执行语句
                source.display(), // 执行语句
                destination.display() // 执行语句
            ) // 结束代码块
        }) // 结束代码块
    } // 结束代码块
} // 结束代码块

pub fn create_private_dir(path: &Path) -> std::io::Result<()> { // 定义公开函数 create_private_dir
    std::fs::create_dir_all(path)?; // 字段/参数 std
    restrict_dir_permissions(path); // 调用 restrict_dir_permissions
    Ok(()) // 返回成功结果
} // 结束代码块

pub fn restrict_dir_permissions(path: &Path) { // 定义公开函数 restrict_dir_permissions
    #[cfg(unix)] // 条件编译属性
    { // 开始代码块
        use std::os::unix::fs::PermissionsExt; // 引入模块 std::os::unix::fs::PermissionsExt
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)); // 绑定变量 _
    } // 结束代码块
    #[cfg(not(unix))] // 条件编译属性
    { // 开始代码块
        let _ = path; // 绑定变量 _
    } // 结束代码块
} // 结束代码块

pub fn restrict_file_permissions(path: &Path) { // 定义公开函数 restrict_file_permissions
    #[cfg(unix)] // 条件编译属性
    { // 开始代码块
        use std::os::unix::fs::PermissionsExt; // 引入模块 std::os::unix::fs::PermissionsExt
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)); // 绑定变量 _
    } // 结束代码块
    #[cfg(not(unix))] // 条件编译属性
    { // 开始代码块
        let _ = path; // 绑定变量 _
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn replaces_existing_target() { // 定义函数 replaces_existing_target
        let dir = std::env::temp_dir().join(format!( // 绑定变量 dir
            "navicat-rs-fsutil-{}-{}", // 执行语句
            std::process::id(), // 字段/参数 std
            std::time::SystemTime::now() // 字段/参数 std
                .duration_since(std::time::UNIX_EPOCH) // 调用方法 duration_since
                .map(|d| d.as_nanos()) // 映射转换值
                .unwrap_or(0) // 调用方法 unwrap_or
        )); // 执行语句
        std::fs::create_dir_all(&dir).expect("create temp dir"); // 字段/参数 std
        let source = dir.join("source"); // 绑定变量 source
        let target = dir.join("target"); // 绑定变量 target
        std::fs::write(&source, b"new").expect("write source"); // 字段/参数 std
        std::fs::write(&target, b"old").expect("write target"); // 字段/参数 std
        replace_file(&source, &target).expect("replace target"); // 调用 replace_file
        assert_eq!( // 断言校验结果
            std::fs::read_to_string(&target).expect("read target"), // 字段/参数 std
            "new" // 执行语句
        ); // 执行语句
        assert!(!source.exists()); // 断言校验结果
        let _ = std::fs::remove_dir_all(dir); // 绑定变量 _
    } // 结束代码块
} // 结束代码块
