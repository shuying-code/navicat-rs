//! 宿主服务实现：将 `navicat-infra-db` 与 `navicat-infra-storage` 注入 UI 层的 `AppServices` 契约。

use anyhow::Result;
use navicat_domain::{AppServices, Connection, DbEngine, QueryResult, StoreData};
use navicat_infra_db::{pg_run, pg_test, SqliteEngine};
use navicat_infra_storage::{fsutil, store, Store};
use std::path::{Path, PathBuf};

/// 桌面端默认宿主服务实现。
pub struct HostServices;

impl AppServices for HostServices {
    fn open_engine(&self, conn: &Connection) -> Result<Box<dyn DbEngine>> {
        let eng = if conn.kind.is_sqlite() {
            if conn.sqlite_path.is_empty() {
                SqliteEngine::open_memory_seeded()?
            } else {
                SqliteEngine::open(&conn.sqlite_path)?
            }
        } else {
            // 非 SQLite 引擎离线演示库，保证所有页面在无服务器环境下完整可用。
            SqliteEngine::open_memory_seeded()?
        };
        Ok(Box::new(eng))
    }

    fn open_read_only_engine(&self, path: &str) -> Result<Box<dyn DbEngine>> {
        Ok(Box::new(SqliteEngine::open_read_only(path)?))
    }

    fn restore_into_memory(&self, backup_path: &str) -> Result<Box<dyn DbEngine>, String> {
        SqliteEngine::restore_from_backup_into_memory(backup_path)
            .map(|eng| Box::new(eng) as Box<dyn DbEngine>)
    }

    fn seed_sample_file(&self, path: &str) -> Result<()> {
        let eng = SqliteEngine::open(path)?;
        eng.seed_demo()?;
        Ok(())
    }

    fn pg_test(&self, conn: &Connection) -> Result<String, String> {
        pg_test(conn)
    }

    fn pg_run(&self, conn: &Connection, sql: &str) -> Vec<QueryResult> {
        pg_run(conn, sql)
    }

    fn save_store(&self, data: &StoreData) -> Result<()> {
        Store::save(data)
    }

    fn save_store_ignore_error(&self, data: &StoreData) {
        Store::save_ignore_error(data);
    }

    fn store_dir(&self) -> PathBuf {
        Store::dir()
    }

    fn store_path(&self) -> PathBuf {
        Store::path()
    }

    fn replace_file(&self, source: &Path, destination: &Path) -> Result<()> {
        fsutil::replace_file(source, destination)
    }

    fn restrict_file_permissions(&self, path: &Path) {
        fsutil::restrict_file_permissions(path);
    }

    fn create_private_dir(&self, path: &Path) -> std::io::Result<()> {
        fsutil::create_private_dir(path)
    }

    fn default_export_dir(&self) -> PathBuf {
        store::default_export_dir()
    }

    fn default_export_path(&self) -> String {
        store::default_export_path()
    }

    fn default_backup_path(&self) -> String {
        store::default_backup_path()
    }
}
