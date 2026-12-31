//! 数据库引擎与宿主服务抽象契约，解耦 UI 层与具体驱动/存储实现。

use crate::model::{Column, Connection, DbObject, QueryResult, StoreData};
use anyhow::Result;
use std::path::{Path, PathBuf};

/// UI 与领域算法访问数据库引擎的统一抽象接口。
pub trait DbEngine {
    fn path(&self) -> &str;
    fn objects(&self) -> Vec<DbObject>;
    fn columns(&self, table: &str) -> Vec<Column>;
    fn table_has_rowid(&self, table: &str) -> bool;
    fn count(&self, table: &str) -> i64;
    fn fetch_table(
        &self,
        table: &str,
        page: usize,
        page_size: usize,
        filter: &str,
        order: &Option<(String, bool)>,
    ) -> (Vec<Column>, bool, Vec<(i64, Vec<Option<String>>)>, i64);
    fn query(&self, sql: &str) -> QueryResult;
    fn query_all(&self, sql: &str) -> QueryResult;
    fn execute(&self, sql: &str) -> QueryResult;
    fn execute_batch(&self, sql: &str) -> Result<()>;
    fn execute_ddl(&self, sql: &str) -> Result<()>;
    fn run_script(&self, script: &str) -> Vec<QueryResult>;
    fn run_script_atomic(&self, script: &str) -> Vec<QueryResult>;
    fn begin_immediate(&self) -> Result<()>;
    fn commit(&self) -> Result<()>;
    fn rollback(&self) -> Result<()>;
    fn foreign_keys(&self) -> Vec<(String, String, String, String)>;
    fn update_cell(&self, table: &str, rowid: i64, col: &str, val: Option<&str>) -> Result<()>;
    fn delete_row(&self, table: &str, rowid: i64) -> Result<()>;
    fn insert_row(&self, table: &str, cols: &[String], vals: &[Option<String>]) -> Result<i64>;
    fn insert_or_replace_row(
        &self,
        table: &str,
        cols: &[String],
        vals: &[Option<String>],
    ) -> Result<()>;
    fn pragma_i64(&self, pragma: &str) -> i64;
    fn pragma_str(&self, pragma: &str) -> String;
    fn integrity_check(&self) -> String;
    fn sqlite_version(&self) -> String;
    fn db_file_size(&self) -> u64;
    fn indexes(&self, table: &str) -> Vec<(String, String)>;
    fn triggers_of(&self, table: &str) -> Vec<(String, String)>;
    fn triggers(&self) -> Vec<(String, String)>;
    fn views_list(&self) -> Vec<(String, String)>;
    fn object_sql(&self, kind: &str, name: &str) -> Option<String>;
    fn create_index(&self, name: &str, table: &str, cols: &[String], unique: bool) -> Result<()>;
    fn create_view(&self, name: &str, select_sql: &str) -> Result<()>;
    fn drop_object(&self, kind: &str, name: &str) -> Result<()>;
    fn dump_sql(&self, only_table: Option<&str>) -> String;
    fn vacuum_into(&self, path: &str) -> Result<()>;
    fn wal_checkpoint_truncate(&self);
}

/// 由 `navicat-app` 实现并注入 UI 层的宿主服务接口（驱动、持久化、文件系统）。
pub trait AppServices {
    fn open_engine(&self, conn: &Connection) -> Result<Box<dyn DbEngine>>;
    fn open_read_only_engine(&self, path: &str) -> Result<Box<dyn DbEngine>>;
    fn restore_into_memory(&self, backup_path: &str) -> Result<Box<dyn DbEngine>, String>;
    fn seed_sample_file(&self, path: &str) -> Result<()>;
    fn pg_test(&self, conn: &Connection) -> Result<String, String>;
    fn pg_run(&self, conn: &Connection, sql: &str) -> Vec<QueryResult>;
    fn save_store(&self, store: &StoreData) -> Result<()>;
    fn save_store_ignore_error(&self, store: &StoreData);
    fn store_dir(&self) -> PathBuf;
    fn store_path(&self) -> PathBuf;
    fn replace_file(&self, source: &Path, destination: &Path) -> Result<()>;
    fn restrict_file_permissions(&self, path: &Path);
    fn create_private_dir(&self, path: &Path) -> std::io::Result<()>;
    fn default_export_dir(&self) -> PathBuf;
    fn default_export_path(&self) -> String;
    fn default_backup_path(&self) -> String;
}
