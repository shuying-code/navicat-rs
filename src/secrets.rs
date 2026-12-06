//! 连接密码的本地保护。
//!
//! Windows 使用当前用户的 DPAPI 加密；其它平台依赖配置文件权限
//! （目录 0700、文件 0600）隔离其他本机用户，密码不会伪装成“已加密”。

#[cfg(windows)]
use anyhow::{anyhow, Context, Result};

#[cfg(not(windows))]
use anyhow::Result;

#[cfg(windows)]
use base64::{engine::general_purpose::STANDARD, Engine as _};

const PROTECTED_PREFIX: &str = "dpapi:v1:";

/// 判断持久化值是否由 DPAPI 保护。
pub fn is_protected(value: &str) -> bool {
    value.starts_with(PROTECTED_PREFIX)
}

/// 在持久化前保护密码。Windows 返回可安全写入 JSON 的密文，
/// 其它平台保持明文，由文件系统权限提供隔离。
#[cfg(not(windows))]
pub fn protect(plain: &str) -> Result<String> {
    Ok(plain.to_string())
}

#[cfg(windows)]
pub fn protect(plain: &str) -> Result<String> {
    let protected = dpapi_protect(plain.as_bytes()).context("DPAPI 加密失败")?;
    Ok(format!("{PROTECTED_PREFIX}{}", STANDARD.encode(protected)))
}

/// 还原密码。无法解密时返回错误，调用方应清空内存中的密码而不是
/// 把密文当作密码继续使用。
#[cfg(not(windows))]
pub fn unprotect(_value: &str) -> Result<String> {
    Err(anyhow::anyhow!("当前平台无法解密 Windows DPAPI 密文"))
}

#[cfg(windows)]
pub fn unprotect(value: &str) -> Result<String> {
    let encoded = value
        .strip_prefix(PROTECTED_PREFIX)
        .ok_or_else(|| anyhow!("不是受支持的密码密文格式"))?;
    let ciphertext = STANDARD.decode(encoded).context("密码密文格式损坏")?;
    let plain = dpapi_unprotect(&ciphertext).context("DPAPI 解密失败")?;
    String::from_utf8(plain).context("解密后的密码不是有效 UTF-8")
}

#[cfg(windows)]
fn dpapi_protect(input: &[u8]) -> Result<Vec<u8>> {
    dpapi_call(input, true)
}

#[cfg(windows)]
fn dpapi_unprotect(input: &[u8]) -> Result<Vec<u8>> {
    dpapi_call(input, false)
}

#[cfg(windows)]
fn dpapi_call(input: &[u8], encrypt: bool) -> Result<Vec<u8>> {
    use std::ptr;
    use winapi::shared::minwindef::{DWORD, FALSE};
    use winapi::um::dpapi::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_PROMPTSTRUCT,
        CRYPTPROTECT_UI_FORBIDDEN,
    };
    use winapi::um::errhandlingapi::GetLastError;
    use winapi::um::winbase::LocalFree;
    use winapi::um::wincrypt::DATA_BLOB;

    let mut input_blob = DATA_BLOB {
        cbData: input.len() as DWORD,
        pbData: input.as_ptr() as *mut _,
    };
    let mut output_blob = DATA_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    // SAFETY: 两个 BLOB 均指向本次调用期间有效的缓冲区；输出缓冲区仅在
    // 调用成功且 cbData > 0 时读取，并由 LocalFree 释放。
    let ok = unsafe {
        if encrypt {
            CryptProtectData(
                &mut input_blob,
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut::<CRYPTPROTECT_PROMPTSTRUCT>(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output_blob,
            )
        } else {
            CryptUnprotectData(
                &mut input_blob,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut::<CRYPTPROTECT_PROMPTSTRUCT>(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output_blob,
            )
        }
    };

    if ok == FALSE || output_blob.pbData.is_null() {
        let code = unsafe { GetLastError() };
        return Err(anyhow!("Windows 错误码 {code}"));
    }

    // SAFETY: DPAPI 成功时 pbData 指向 cbData 字节的有效缓冲区。
    let bytes = unsafe {
        std::slice::from_raw_parts(output_blob.pbData as *const u8, output_blob.cbData as usize)
            .to_vec()
    };
    // SAFETY: pbData 由 DPAPI 分配，必须用 LocalFree 释放。
    unsafe {
        LocalFree(output_blob.pbData as *mut _);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protected_prefix_is_recognized() {
        assert!(is_protected("dpapi:v1:abc"));
        assert!(!is_protected("plain-password"));
    }

    #[cfg(windows)]
    #[test]
    fn dpapi_roundtrip() {
        let encrypted = protect("p@ss word=1").expect("encrypt");
        assert!(is_protected(&encrypted));
        assert_eq!(unprotect(&encrypted).expect("decrypt"), "p@ss word=1");
    }
}
