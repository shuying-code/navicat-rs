//! 本地持久化、Windows DPAPI 密钥保护与跨平台文件原子替换层。

pub mod fsutil; // 声明子模块 fsutil
pub mod secrets; // 声明子模块 secrets
pub mod store; // 声明子模块 store

pub use store::Store; // 引入模块 store::Store
