//! 连接密码的本地保护。
//!
//! Windows 使用当前用户的 DPAPI 加密；其它平台依赖配置文件权限
//! （目录 0700、文件 0600）隔离其他本机用户，密码不会伪装成“已加密”。

#[cfg(windows)] // 条件编译属性
use anyhow::{anyhow, Context, Result}; // 引入模块 anyhow::

#[cfg(not(windows))] // 条件编译属性
use anyhow::Result; // 引入模块 anyhow::Result

#[cfg(windows)] // 条件编译属性
use base64::{engine::general_purpose::STANDARD, Engine as _}; // 引入模块 base64::

const PROTECTED_PREFIX: &str = "dpapi:v1:"; // 定义常量 PROTECTED_PREFIX

/// 判断持久化值是否由 DPAPI 保护。
pub fn is_protected(value: &str) -> bool { // 定义公开函数 is_protected
    value.starts_with(PROTECTED_PREFIX) // 执行语句
} // 结束代码块

/// 在持久化前保护密码。Windows 返回可安全写入 JSON 的密文，
/// 其它平台保持明文，由文件系统权限提供隔离。
#[cfg(not(windows))] // 条件编译属性
pub fn protect(plain: &str) -> Result<String> { // 定义公开函数 protect
    Ok(plain.to_string()) // 返回成功结果
} // 结束代码块

#[cfg(windows)] // 条件编译属性
pub fn protect(plain: &str) -> Result<String> { // 定义公开函数 protect
    let protected = dpapi_protect(plain.as_bytes()).context("DPAPI 加密失败")?; // 绑定变量 protected
    Ok(format!("{PROTECTED_PREFIX}{}", STANDARD.encode(protected))) // 返回成功结果
} // 结束代码块

/// 还原密码。无法解密时返回错误，调用方应清空内存中的密码而不是
/// 把密文当作密码继续使用。
#[cfg(not(windows))] // 条件编译属性
pub fn unprotect(_value: &str) -> Result<String> { // 定义公开函数 unprotect
    Err(anyhow::anyhow!("当前平台无法解密 Windows DPAPI 密文")) // 返回错误结果
} // 结束代码块

#[cfg(windows)] // 条件编译属性
pub fn unprotect(value: &str) -> Result<String> { // 定义公开函数 unprotect
    let encoded = value // 绑定变量 encoded
        .strip_prefix(PROTECTED_PREFIX) // 调用方法 strip_prefix
        .ok_or_else(|| anyhow!("不是受支持的密码密文格式"))?; // 错误处理与转换
    let ciphertext = STANDARD.decode(encoded).context("密码密文格式损坏")?; // 绑定变量 ciphertext
    let plain = dpapi_unprotect(&ciphertext).context("DPAPI 解密失败")?; // 绑定变量 plain
    String::from_utf8(plain).context("解密后的密码不是有效 UTF-8") // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn dpapi_protect(input: &[u8]) -> Result<Vec<u8>> { // 定义函数 dpapi_protect
    dpapi_call(input, true) // 调用 dpapi_call
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn dpapi_unprotect(input: &[u8]) -> Result<Vec<u8>> { // 定义函数 dpapi_unprotect
    dpapi_call(input, false) // 调用 dpapi_call
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn dpapi_call(input: &[u8], encrypt: bool) -> Result<Vec<u8>> { // 定义函数 dpapi_call
    use std::ptr; // 引入模块 std::ptr
    use winapi::shared::minwindef::{DWORD, FALSE}; // 引入模块 winapi::shared::minwindef::
    use winapi::um::dpapi::{ // 引入模块 winapi::um::dpapi::
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_PROMPTSTRUCT, CRYPTPROTECT_UI_FORBIDDEN, // 构造或分支 CryptProtectData
    }; // 结束代码块
    use winapi::um::errhandlingapi::GetLastError; // 引入模块 winapi::um::errhandlingapi::GetLastError
    use winapi::um::winbase::LocalFree; // 引入模块 winapi::um::winbase::LocalFree
    use winapi::um::wincrypt::DATA_BLOB; // 引入模块 winapi::um::wincrypt::DATA_BLOB

    let mut input_blob = DATA_BLOB { // 声明可变变量 input_blob
        cbData: input.len() as DWORD, // 执行语句
        pbData: input.as_ptr() as *mut _, // 执行语句
    }; // 结束代码块
    let mut output_blob = DATA_BLOB { // 声明可变变量 output_blob
        cbData: 0, // 执行语句
        pbData: ptr::null_mut(), // 执行语句
    }; // 结束代码块

    // SAFETY: 两个 BLOB 均指向本次调用期间有效的缓冲区；输出缓冲区仅在
    // 调用成功且 cbData > 0 时读取，并由 LocalFree 释放。
    let ok = unsafe { // 绑定变量 ok
        if encrypt { // 条件判断
            CryptProtectData( // 调用 CryptProtectData
                &mut input_blob, // 执行语句
                ptr::null(), // 字段/参数 ptr
                ptr::null_mut(), // 字段/参数 ptr
                ptr::null_mut(), // 字段/参数 ptr
                ptr::null_mut::<CRYPTPROTECT_PROMPTSTRUCT>(), // 字段/参数 ptr
                CRYPTPROTECT_UI_FORBIDDEN, // 构造或分支 CRYPTPROTECT_UI_FORBIDDEN
                &mut output_blob, // 执行语句
            ) // 结束代码块
        } else { // 否则分支
            CryptUnprotectData( // 调用 CryptUnprotectData
                &mut input_blob, // 执行语句
                ptr::null_mut(), // 字段/参数 ptr
                ptr::null_mut(), // 字段/参数 ptr
                ptr::null_mut(), // 字段/参数 ptr
                ptr::null_mut::<CRYPTPROTECT_PROMPTSTRUCT>(), // 字段/参数 ptr
                CRYPTPROTECT_UI_FORBIDDEN, // 构造或分支 CRYPTPROTECT_UI_FORBIDDEN
                &mut output_blob, // 执行语句
            ) // 结束代码块
        } // 结束代码块
    }; // 结束代码块

    if ok == FALSE || output_blob.pbData.is_null() { // 条件判断
        let code = unsafe { GetLastError() }; // 绑定变量 code
        return Err(anyhow!("Windows 错误码 {code}")); // 返回结果
    } // 结束代码块

    // SAFETY: DPAPI 成功时 pbData 指向 cbData 字节的有效缓冲区。
    let bytes = unsafe { // 绑定变量 bytes
        std::slice::from_raw_parts(output_blob.pbData as *const u8, output_blob.cbData as usize) // 字段/参数 std
            .to_vec() // 调用方法 to_vec
    }; // 结束代码块
    // SAFETY: pbData 由 DPAPI 分配，必须用 LocalFree 释放。
    unsafe { // 不安全代码块
        LocalFree(output_blob.pbData as *mut _); // 调用 LocalFree
    } // 结束代码块
    Ok(bytes) // 返回成功结果
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn protected_prefix_is_recognized() { // 定义函数 protected_prefix_is_recognized
        assert!(is_protected("dpapi:v1:abc")); // 断言校验结果
        assert!(!is_protected("plain-password")); // 断言校验结果
    } // 结束代码块

    #[cfg(windows)] // 条件编译属性
    #[test] // 单元测试用例标记
    fn dpapi_roundtrip() { // 定义函数 dpapi_roundtrip
        let encrypted = protect("p@ss word=1").expect("encrypt"); // 绑定变量 encrypted
        assert!(is_protected(&encrypted)); // 断言校验结果
        assert_eq!(unprotect(&encrypted).expect("decrypt"), "p@ss word=1"); // 断言校验结果
    } // 结束代码块
} // 结束代码块
