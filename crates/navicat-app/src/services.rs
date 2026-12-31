//! 宿主服务实现：将 `navicat-infra-db` 与 `navicat-infra-storage` 注入 UI 层的 `AppServices` 契约。

use anyhow::Result; // 引入模块 anyhow::Result
use navicat_domain::{AppServices, Connection, DbEngine, QueryResult, StoreData}; // 引入模块 navicat_domain::
use navicat_infra_db::{pg_run, pg_test, SqliteEngine}; // 引入模块 navicat_infra_db::
use navicat_infra_storage::{fsutil, store, Store}; // 引入模块 navicat_infra_storage::
use std::path::{Path, PathBuf}; // 引入模块 std::path::

/// 桌面端默认宿主服务实现。
pub struct HostServices; // 定义结构体 HostServices

impl AppServices for HostServices { // 实现方法或特征
    fn open_engine(&self, conn: &Connection) -> Result<Box<dyn DbEngine>> { // 定义函数 open_engine
        let eng = if conn.kind.is_sqlite() { // 绑定变量 eng
            if conn.sqlite_path.is_empty() { // 条件判断
                SqliteEngine::open_memory_seeded()? // 错误向上传播
            } else { // 否则分支
                SqliteEngine::open(&conn.sqlite_path)? // 错误向上传播
            } // 结束代码块
        } else { // 否则分支
            // 非 SQLite 引擎离线演示库，保证所有页面在无服务器环境下完整可用。
            SqliteEngine::open_memory_seeded()? // 错误向上传播
        }; // 结束代码块
        Ok(Box::new(eng)) // 返回成功结果
    } // 结束代码块

    fn open_read_only_engine(&self, path: &str) -> Result<Box<dyn DbEngine>> { // 定义函数 open_read_only_engine
        Ok(Box::new(SqliteEngine::open_read_only(path)?)) // 返回成功结果
    } // 结束代码块

    fn restore_into_memory(&self, backup_path: &str) -> Result<Box<dyn DbEngine>, String> { // 定义函数 restore_into_memory
        SqliteEngine::restore_from_backup_into_memory(backup_path) // 执行语句
            .map(|eng| Box::new(eng) as Box<dyn DbEngine>) // 映射转换值
    } // 结束代码块

    fn seed_sample_file(&self, path: &str) -> Result<()> { // 定义函数 seed_sample_file
        let eng = SqliteEngine::open(path)?; // 绑定变量 eng
        eng.seed_demo()?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块

    fn pg_test(&self, conn: &Connection) -> Result<String, String> { // 定义函数 pg_test
        pg_test(conn) // 调用 pg_test
    } // 结束代码块

    fn pg_run(&self, conn: &Connection, sql: &str) -> Vec<QueryResult> { // 定义函数 pg_run
        pg_run(conn, sql) // 调用 pg_run
    } // 结束代码块

    fn save_store(&self, data: &StoreData) -> Result<()> { // 定义函数 save_store
        Store::save(data) // 执行语句
    } // 结束代码块

    fn save_store_ignore_error(&self, data: &StoreData) { // 定义函数 save_store_ignore_error
        Store::save_ignore_error(data); // 执行语句
    } // 结束代码块

    fn store_dir(&self) -> PathBuf { // 定义函数 store_dir
        Store::dir() // 执行语句
    } // 结束代码块

    fn store_path(&self) -> PathBuf { // 定义函数 store_path
        Store::path() // 执行语句
    } // 结束代码块

    fn replace_file(&self, source: &Path, destination: &Path) -> Result<()> { // 定义函数 replace_file
        fsutil::replace_file(source, destination) // 字段/参数 fsutil
    } // 结束代码块

    fn restrict_file_permissions(&self, path: &Path) { // 定义函数 restrict_file_permissions
        fsutil::restrict_file_permissions(path); // 字段/参数 fsutil
    } // 结束代码块

    fn create_private_dir(&self, path: &Path) -> std::io::Result<()> { // 定义函数 create_private_dir
        fsutil::create_private_dir(path) // 字段/参数 fsutil
    } // 结束代码块

    fn default_export_dir(&self) -> PathBuf { // 定义函数 default_export_dir
        store::default_export_dir() // 字段/参数 store
    } // 结束代码块

    fn default_export_path(&self) -> String { // 定义函数 default_export_path
        store::default_export_path() // 字段/参数 store
    } // 结束代码块

    fn default_backup_path(&self) -> String { // 定义函数 default_backup_path
        store::default_backup_path() // 字段/参数 store
    } // 结束代码块
} // 结束代码块
