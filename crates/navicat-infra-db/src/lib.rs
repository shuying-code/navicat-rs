//! 数据库驱动层：SQLite 内置引擎、PostgreSQL 网络协议驱动与无界面自检入口。

pub mod db; // 声明子模块 db
pub mod realdb; // 声明子模块 realdb
pub mod selftest; // 声明子模块 selftest

pub use db::{build_create_table, quote_ident, split_sql, QueryResult, SqliteEngine, UI_ROW_LIMIT}; // 引入模块 db::
pub use realdb::{has_real_driver, pg_run, pg_test}; // 引入模块 realdb::
pub use selftest::run_selftest; // 引入模块 selftest::run_selftest
