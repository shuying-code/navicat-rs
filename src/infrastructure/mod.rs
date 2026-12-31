//! 基础设施层：SQLite 引擎、真实数据库驱动、配置持久化、凭据保护与跨平台文件安全工具。

pub mod db;
pub mod fsutil;
pub mod realdb;
pub mod secrets;
pub mod store;
