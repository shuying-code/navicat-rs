//! 面向 SQLite 之外引擎的真实网络协议连接。
//!
//! SQLite 由 `rusqlite` 原生处理；对于 PostgreSQL，本模块通过纯 Rust 的
//! `postgres` 驱动讲真实网络协议，使 PostgreSQL 连接配置能真正连上服务器并
//! 执行真实 SQL。没有内置驱动的引擎仍使用离线演示数据，但连接配置会完整记录，
//! 便于日后补充驱动。

use navicat_domain::model::{Connection, DbKind, QueryResult, UI_ROW_LIMIT};
use postgres::Config;
use std::time::Instant;

fn pg_config(conn: &Connection) -> Result<Config, String> {
    if conn.ssl {
        return Err("当前构建尚未启用 PostgreSQL TLS 支持；为避免把“SSL 已启用”误当作加密连接，已拒绝连接。请关闭 SSL/TLS 或改用其他客户端。".into());
    }
    if conn.ssh_tunnel {
        return Err("当前构建尚未实现 SSH 隧道；为避免把“SSH 已启用”误当作安全连接，已拒绝连接。请关闭 SSH 隧道或改用其他客户端。".into());
    }
    let mut cfg = Config::new();
    let host = conn.host.trim();
    cfg.host(if host.is_empty() { "localhost" } else { host })
        .port(if conn.port == 0 { 5432 } else { conn.port })
        .connect_timeout(std::time::Duration::from_secs(6))
        .application_name("navicat-rs");
    if !conn.username.trim().is_empty() {
        cfg.user(conn.username.trim());
    }
    if !conn.database.trim().is_empty() {
        cfg.dbname(conn.database.trim());
    }
    if !conn.password.is_empty() {
        cfg.password(&conn.password);
    }
    Ok(cfg)
}

/// 尝试真实连接并返回服务器版本字符串。
pub fn pg_test(conn: &Connection) -> Result<String, String> {
    use postgres::NoTls;
    let cfg = pg_config(conn)?;
    let mut client = cfg.connect(NoTls).map_err(|e| e.to_string())?;
    let row = client
        .query_one("SELECT version()", &[])
        .map_err(|e| e.to_string())?;
    Ok(row.get::<_, String>(0))
}

/// 针对在线 PostgreSQL 服务器执行一条或多条语句，并把结果映射为统一的 `QueryResult`。
pub fn pg_run(conn: &Connection, sql: &str) -> Vec<QueryResult> {
    use postgres::{NoTls, SimpleQueryMessage};
    let cfg = match pg_config(conn) {
        Ok(c) => c,
        Err(e) => {
            return vec![QueryResult {
                error: Some(e),
                statement: sql.to_string(),
                ..Default::default()
            }]
        }
    };
    let mut client = match cfg.connect(NoTls) {
        Ok(c) => c,
        Err(e) => {
            return vec![QueryResult {
                error: Some(format!("连接失败: {e}")),
                statement: sql.to_string(),
                ..Default::default()
            }];
        }
    };
    let t0 = Instant::now();
    match client.simple_query(sql) {
        Ok(msgs) => {
            let mut results: Vec<QueryResult> = Vec::new();
            let mut cols: Vec<String> = Vec::new();
            let mut rows: Vec<Vec<Option<String>>> = Vec::new();
            let mut truncated = false;
            for m in msgs {
                match m {
                    SimpleQueryMessage::Row(r) => {
                        if cols.is_empty() {
                            cols = r.columns().iter().map(|c| c.name().to_string()).collect();
                        }
                        let mut rec = Vec::with_capacity(cols.len());
                        for i in 0..cols.len() {
                            rec.push(r.get(i).map(|s| s.to_string()));
                        }
                        if rows.len() < UI_ROW_LIMIT {
                            rows.push(rec);
                        } else {
                            truncated = true;
                        }
                    }
                    SimpleQueryMessage::CommandComplete(n) => {
                        if !rows.is_empty() {
                            results.push(QueryResult {
                                columns: std::mem::take(&mut cols),
                                rows: std::mem::take(&mut rows),
                                is_select: true,
                                statement: sql.to_string(),
                                elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
                                truncated,
                                ..Default::default()
                            });
                            truncated = false;
                        }
                        results.push(QueryResult {
                            affected: n as i64,
                            statement: sql.to_string(),
                            elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
                            ..Default::default()
                        });
                    }
                    _ => {}
                }
            }
            if !rows.is_empty() {
                results.push(QueryResult {
                    columns: cols,
                    rows,
                    is_select: true,
                    statement: sql.to_string(),
                    elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
                    truncated,
                    ..Default::default()
                });
            }
            if results.is_empty() {
                results.push(QueryResult {
                    statement: sql.to_string(),
                    elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
                    ..Default::default()
                });
            }
            results
        }
        Err(e) => vec![QueryResult {
            error: Some(e.to_string()),
            statement: sql.to_string(),
            ..Default::default()
        }],
    }
}

/// 判断该引擎是否已实现真实网络驱动。
pub fn has_real_driver(kind: DbKind) -> bool {
    matches!(kind, DbKind::PostgreSql)
}
