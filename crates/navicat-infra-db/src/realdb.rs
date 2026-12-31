//! 面向 SQLite 之外引擎的真实网络协议连接。
//!
//! SQLite 由 `rusqlite` 原生处理；对于 PostgreSQL，本模块通过纯 Rust 的
//! `postgres` 驱动讲真实网络协议，使 PostgreSQL 连接配置能真正连上服务器并
//! 执行真实 SQL。没有内置驱动的引擎仍使用离线演示数据，但连接配置会完整记录，
//! 便于日后补充驱动。

use navicat_domain::model::{Connection, DbKind, QueryResult, UI_ROW_LIMIT}; // 引入模块 navicat_domain::model::
use postgres::Config; // 引入模块 postgres::Config
use std::time::Instant; // 引入模块 std::time::Instant

fn pg_config(conn: &Connection) -> Result<Config, String> { // 定义函数 pg_config
    if conn.ssl { // 条件判断
        return Err("当前构建尚未启用 PostgreSQL TLS 支持；为避免把“SSL 已启用”误当作加密连接，已拒绝连接。请关闭 SSL/TLS 或改用其他客户端。".into()); // 返回结果
    } // 结束代码块
    if conn.ssh_tunnel { // 条件判断
        return Err("当前构建尚未实现 SSH 隧道；为避免把“SSH 已启用”误当作安全连接，已拒绝连接。请关闭 SSH 隧道或改用其他客户端。".into()); // 返回结果
    } // 结束代码块
    let mut cfg = Config::new(); // 声明可变变量 cfg
    let host = conn.host.trim(); // 绑定变量 host
    cfg.host(if host.is_empty() { "localhost" } else { host }) // 执行语句
        .port(if conn.port == 0 { 5432 } else { conn.port }) // 调用方法 port
        .connect_timeout(std::time::Duration::from_secs(6)) // 调用方法 connect_timeout
        .application_name("navicat-rs"); // 调用方法 application_name
    if !conn.username.trim().is_empty() { // 条件判断
        cfg.user(conn.username.trim()); // 执行语句
    } // 结束代码块
    if !conn.database.trim().is_empty() { // 条件判断
        cfg.dbname(conn.database.trim()); // 执行语句
    } // 结束代码块
    if !conn.password.is_empty() { // 条件判断
        cfg.password(&conn.password); // 执行语句
    } // 结束代码块
    Ok(cfg) // 返回成功结果
} // 结束代码块

/// 尝试真实连接并返回服务器版本字符串。
pub fn pg_test(conn: &Connection) -> Result<String, String> { // 定义公开函数 pg_test
    use postgres::NoTls; // 引入模块 postgres::NoTls
    let cfg = pg_config(conn)?; // 绑定变量 cfg
    let mut client = cfg.connect(NoTls).map_err(|e| e.to_string())?; // 声明可变变量 client
    let row = client // 绑定变量 row
        .query_one("SELECT version()", &[]) // 调用方法 query_one
        .map_err(|e| e.to_string())?; // 错误处理与转换
    Ok(row.get::<_, String>(0)) // 返回成功结果
} // 结束代码块

/// 针对在线 PostgreSQL 服务器执行一条或多条语句，并把结果映射为统一的 `QueryResult`。
pub fn pg_run(conn: &Connection, sql: &str) -> Vec<QueryResult> { // 定义公开函数 pg_run
    use postgres::{NoTls, SimpleQueryMessage}; // 引入模块 postgres::
    let cfg = match pg_config(conn) { // 绑定变量 cfg
        Ok(c) => c, // 返回成功结果
        Err(e) => { // 返回错误结果
            return vec![QueryResult { // 返回结果
                error: Some(e), // 字段/参数 error
                statement: sql.to_string(), // 字段/参数 statement
                ..Default::default() // 链式调用
            }] // 执行语句
        } // 结束代码块
    }; // 结束代码块
    let mut client = match cfg.connect(NoTls) { // 声明可变变量 client
        Ok(c) => c, // 返回成功结果
        Err(e) => { // 返回错误结果
            return vec![QueryResult { // 返回结果
                error: Some(format!("连接失败: {e}")), // 字段/参数 error
                statement: sql.to_string(), // 字段/参数 statement
                ..Default::default() // 链式调用
            }]; // 执行语句
        } // 结束代码块
    }; // 结束代码块
    let t0 = Instant::now(); // 绑定变量 t0
    match client.simple_query(sql) { // 模式匹配分支
        Ok(msgs) => { // 返回成功结果
            let mut results: Vec<QueryResult> = Vec::new(); // 声明可变变量 results
            let mut cols: Vec<String> = Vec::new(); // 声明可变变量 cols
            let mut rows: Vec<Vec<Option<String>>> = Vec::new(); // 声明可变变量 rows
            let mut truncated = false; // 声明可变变量 truncated
            for m in msgs { // 遍历循环
                match m { // 模式匹配分支
                    SimpleQueryMessage::Row(r) => { // 匹配分支处理
                        if cols.is_empty() { // 条件判断
                            cols = r.columns().iter().map(|c| c.name().to_string()).collect(); // 赋值 cols
                        } // 结束代码块
                        let mut rec = Vec::with_capacity(cols.len()); // 声明可变变量 rec
                        for i in 0..cols.len() { // 遍历循环
                            rec.push(r.get(i).map(|s| s.to_string())); // 执行语句
                        } // 结束代码块
                        if rows.len() < UI_ROW_LIMIT { // 条件判断
                            rows.push(rec); // 执行语句
                        } else { // 否则分支
                            truncated = true; // 赋值 truncated
                        } // 结束代码块
                    } // 结束代码块
                    SimpleQueryMessage::CommandComplete(n) => { // 匹配分支处理
                        if !rows.is_empty() { // 条件判断
                            results.push(QueryResult { // 执行语句
                                columns: std::mem::take(&mut cols), // 字段/参数 columns
                                rows: std::mem::take(&mut rows), // 字段/参数 rows
                                is_select: true, // 字段/参数 is_select
                                statement: sql.to_string(), // 字段/参数 statement
                                elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0, // 字段/参数 elapsed_ms
                                truncated, // 传入或列举 truncated
                                ..Default::default() // 链式调用
                            }); // 结束代码块
                            truncated = false; // 赋值 truncated
                        } // 结束代码块
                        results.push(QueryResult { // 执行语句
                            affected: n as i64, // 字段/参数 affected
                            statement: sql.to_string(), // 字段/参数 statement
                            elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0, // 字段/参数 elapsed_ms
                            ..Default::default() // 链式调用
                        }); // 结束代码块
                    } // 结束代码块
                    _ => {} // 匹配分支处理
                } // 结束代码块
            } // 结束代码块
            if !rows.is_empty() { // 条件判断
                results.push(QueryResult { // 执行语句
                    columns: cols, // 字段/参数 columns
                    rows, // 传入或列举 rows
                    is_select: true, // 字段/参数 is_select
                    statement: sql.to_string(), // 字段/参数 statement
                    elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0, // 字段/参数 elapsed_ms
                    truncated, // 传入或列举 truncated
                    ..Default::default() // 链式调用
                }); // 结束代码块
            } // 结束代码块
            if results.is_empty() { // 条件判断
                results.push(QueryResult { // 执行语句
                    statement: sql.to_string(), // 字段/参数 statement
                    elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0, // 字段/参数 elapsed_ms
                    ..Default::default() // 链式调用
                }); // 结束代码块
            } // 结束代码块
            results // 执行语句
        } // 结束代码块
        Err(e) => vec![QueryResult { // 返回错误结果
            error: Some(e.to_string()), // 字段/参数 error
            statement: sql.to_string(), // 字段/参数 statement
            ..Default::default() // 链式调用
        }], // 执行语句
    } // 结束代码块
} // 结束代码块

/// 判断该引擎是否已实现真实网络驱动。
pub fn has_real_driver(kind: DbKind) -> bool { // 定义公开函数 has_real_driver
    matches!(kind, DbKind::PostgreSql) // 执行语句
} // 结束代码块
