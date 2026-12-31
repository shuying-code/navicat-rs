//! 数据库驱动层：SQLite 内置引擎、PostgreSQL 网络协议驱动与无界面自检入口。

pub mod db;
pub mod realdb;
pub mod selftest;

pub use db::{build_create_table, quote_ident, split_sql, QueryResult, SqliteEngine, UI_ROW_LIMIT};
pub use realdb::{has_real_driver, pg_run, pg_test};
pub use selftest::run_selftest;
