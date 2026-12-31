//! 本地持久化、Windows DPAPI 密钥保护与跨平台文件原子替换层。

pub mod fsutil;
pub mod secrets;
pub mod store;

pub use store::Store;
