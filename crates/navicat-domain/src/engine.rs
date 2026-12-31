//! 数据库引擎与宿主服务抽象契约，解耦 UI 层与具体驱动/存储实现。

use crate::model::{Column, Connection, DbObject, QueryResult, StoreData}; // 引入模块 crate::model::
use anyhow::Result; // 引入模块 anyhow::Result
use std::path::{Path, PathBuf}; // 引入模块 std::path::

/// UI 与领域算法访问数据库引擎的统一抽象接口。
pub trait DbEngine { // 定义特征 DbEngine
    fn path(&self) -> &str; // 定义函数 path
    fn objects(&self) -> Vec<DbObject>; // 定义函数 objects
    fn columns(&self, table: &str) -> Vec<Column>; // 定义函数 columns
    fn table_has_rowid(&self, table: &str) -> bool; // 定义函数 table_has_rowid
    fn count(&self, table: &str) -> i64; // 定义函数 count
    fn fetch_table( // 定义函数 fetch_table
        &self, // 执行语句
        table: &str, // 字段/参数 table
        page: usize, // 字段/参数 page
        page_size: usize, // 字段/参数 page_size
        filter: &str, // 字段/参数 filter
        order: &Option<(String, bool)>, // 字段/参数 order
    ) -> (Vec<Column>, bool, Vec<(i64, Vec<Option<String>>)>, i64); // 执行语句
    fn query(&self, sql: &str) -> QueryResult; // 定义函数 query
    fn query_all(&self, sql: &str) -> QueryResult; // 定义函数 query_all
    fn execute(&self, sql: &str) -> QueryResult; // 定义函数 execute
    fn execute_batch(&self, sql: &str) -> Result<()>; // 定义函数 execute_batch
    fn execute_ddl(&self, sql: &str) -> Result<()>; // 定义函数 execute_ddl
    fn run_script(&self, script: &str) -> Vec<QueryResult>; // 定义函数 run_script
    fn run_script_atomic(&self, script: &str) -> Vec<QueryResult>; // 定义函数 run_script_atomic
    fn begin_immediate(&self) -> Result<()>; // 定义函数 begin_immediate
    fn commit(&self) -> Result<()>; // 定义函数 commit
    fn rollback(&self) -> Result<()>; // 定义函数 rollback
    fn foreign_keys(&self) -> Vec<(String, String, String, String)>; // 定义函数 foreign_keys
    fn update_cell(&self, table: &str, rowid: i64, col: &str, val: Option<&str>) -> Result<()>; // 定义函数 update_cell
    fn delete_row(&self, table: &str, rowid: i64) -> Result<()>; // 定义函数 delete_row
    fn insert_row(&self, table: &str, cols: &[String], vals: &[Option<String>]) -> Result<i64>; // 定义函数 insert_row
    fn insert_or_replace_row( // 定义函数 insert_or_replace_row
        &self, // 执行语句
        table: &str, // 字段/参数 table
        cols: &[String], // 字段/参数 cols
        vals: &[Option<String>], // 字段/参数 vals
    ) -> Result<()>; // 执行语句
    fn pragma_i64(&self, pragma: &str) -> i64; // 定义函数 pragma_i64
    fn pragma_str(&self, pragma: &str) -> String; // 定义函数 pragma_str
    fn integrity_check(&self) -> String; // 定义函数 integrity_check
    fn sqlite_version(&self) -> String; // 定义函数 sqlite_version
    fn db_file_size(&self) -> u64; // 定义函数 db_file_size
    fn indexes(&self, table: &str) -> Vec<(String, String)>; // 定义函数 indexes
    fn triggers_of(&self, table: &str) -> Vec<(String, String)>; // 定义函数 triggers_of
    fn triggers(&self) -> Vec<(String, String)>; // 定义函数 triggers
    fn views_list(&self) -> Vec<(String, String)>; // 定义函数 views_list
    fn object_sql(&self, kind: &str, name: &str) -> Option<String>; // 定义函数 object_sql
    fn create_index(&self, name: &str, table: &str, cols: &[String], unique: bool) -> Result<()>; // 定义函数 create_index
    fn create_view(&self, name: &str, select_sql: &str) -> Result<()>; // 定义函数 create_view
    fn drop_object(&self, kind: &str, name: &str) -> Result<()>; // 定义函数 drop_object
    fn dump_sql(&self, only_table: Option<&str>) -> String; // 定义函数 dump_sql
    fn vacuum_into(&self, path: &str) -> Result<()>; // 定义函数 vacuum_into
    fn wal_checkpoint_truncate(&self); // 定义函数 wal_checkpoint_truncate
} // 结束代码块

/// 由 `navicat-app` 实现并注入 UI 层的宿主服务接口（驱动、持久化、文件系统）。
pub trait AppServices { // 定义特征 AppServices
    fn open_engine(&self, conn: &Connection) -> Result<Box<dyn DbEngine>>; // 定义函数 open_engine
    fn open_read_only_engine(&self, path: &str) -> Result<Box<dyn DbEngine>>; // 定义函数 open_read_only_engine
    fn restore_into_memory(&self, backup_path: &str) -> Result<Box<dyn DbEngine>, String>; // 定义函数 restore_into_memory
    fn seed_sample_file(&self, path: &str) -> Result<()>; // 定义函数 seed_sample_file
    fn pg_test(&self, conn: &Connection) -> Result<String, String>; // 定义函数 pg_test
    fn pg_run(&self, conn: &Connection, sql: &str) -> Vec<QueryResult>; // 定义函数 pg_run
    fn save_store(&self, store: &StoreData) -> Result<()>; // 定义函数 save_store
    fn save_store_ignore_error(&self, store: &StoreData); // 定义函数 save_store_ignore_error
    fn store_dir(&self) -> PathBuf; // 定义函数 store_dir
    fn store_path(&self) -> PathBuf; // 定义函数 store_path
    fn replace_file(&self, source: &Path, destination: &Path) -> Result<()>; // 定义函数 replace_file
    fn restrict_file_permissions(&self, path: &Path); // 定义函数 restrict_file_permissions
    fn create_private_dir(&self, path: &Path) -> std::io::Result<()>; // 定义函数 create_private_dir
    fn default_export_dir(&self) -> PathBuf; // 定义函数 default_export_dir
    fn default_export_path(&self) -> String; // 定义函数 default_export_path
    fn default_backup_path(&self) -> String; // 定义函数 default_backup_path
} // 结束代码块
