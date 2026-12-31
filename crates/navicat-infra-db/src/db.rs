use anyhow::{anyhow, Result}; // 引入模块 anyhow::
use navicat_domain::engine::DbEngine; // 引入模块 navicat_domain::engine::DbEngine
use navicat_domain::fs::same_path; // 引入模块 navicat_domain::fs::same_path
pub use navicat_domain::model::{Column, DbObject, ObjKind, QueryResult, UI_ROW_LIMIT}; // 引入模块 navicat_domain::model::
pub use navicat_domain::sql::{build_create_table, is_transaction_control, quote_ident, split_sql}; // 引入模块 navicat_domain::sql::
use rusqlite::types::ValueRef; // 引入模块 rusqlite::types::ValueRef
use rusqlite::{Connection as SqlConn, OpenFlags}; // 引入模块 rusqlite::
use std::path::Path; // 引入模块 std::path::Path
use std::time::Instant; // 引入模块 std::time::Instant

pub struct SqliteEngine { // 定义结构体 SqliteEngine
    pub conn: SqlConn, // 字段/参数 conn
    pub path: String, // 字段/参数 path
} // 结束代码块

fn val_to_opt(v: ValueRef<'_>) -> Option<String> { // 定义函数 val_to_opt
    match v { // 模式匹配分支
        ValueRef::Null => None, // 匹配分支处理
        ValueRef::Integer(i) => Some(i.to_string()), // 匹配分支处理
        ValueRef::Real(f) => { // 匹配分支处理
            if f.fract() == 0.0 && f.is_finite() { // 条件判断
                Some(format!("{}", f as i64)) // 构造有值选项
            } else { // 否则分支
                Some(format!("{}", f)) // 构造有值选项
            } // 结束代码块
        } // 结束代码块
        ValueRef::Text(t) => Some(String::from_utf8_lossy(t).to_string()), // 匹配分支处理
        ValueRef::Blob(b) => Some(format!("[BLOB {} bytes]", b.len())), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

impl SqliteEngine { // 实现方法或特征
    pub fn open(path: &str) -> Result<Self> { // 定义公开函数 open
        let conn = SqlConn::open(path)?; // 绑定变量 conn
        conn.pragma_update(None, "foreign_keys", "ON").ok(); // 执行语句
        conn.busy_timeout(std::time::Duration::from_secs(5)).ok(); // 执行语句
        Ok(SqliteEngine { // 返回成功结果
            conn, // 传入或列举 conn
            path: path.to_string(), // 字段/参数 path
        }) // 结束代码块
    } // 结束代码块

    pub fn open_read_only(path: &str) -> Result<Self> { // 定义公开函数 open_read_only
        let conn = SqlConn::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?; // 绑定变量 conn
        conn.busy_timeout(std::time::Duration::from_secs(5)).ok(); // 执行语句
        Ok(SqliteEngine { // 返回成功结果
            conn, // 传入或列举 conn
            path: path.to_string(), // 字段/参数 path
        }) // 结束代码块
    } // 结束代码块

    pub fn open_memory() -> Result<Self> { // 定义公开函数 open_memory
        let conn = SqlConn::open_in_memory()?; // 绑定变量 conn
        conn.pragma_update(None, "foreign_keys", "ON").ok(); // 执行语句
        Ok(SqliteEngine { // 返回成功结果
            conn, // 传入或列举 conn
            path: ":memory:".into(), // 字段/参数 path
        }) // 结束代码块
    } // 结束代码块

    pub fn open_memory_seeded() -> Result<Self> { // 定义公开函数 open_memory_seeded
        let eng = Self::open_memory()?; // 绑定变量 eng
        eng.seed_demo()?; // 错误向上传播
        Ok(eng) // 返回成功结果
    } // 结束代码块

    pub fn seed_demo(&self) -> Result<()> { // 定义公开函数 seed_demo
        self.conn.execute_batch( // 执行语句
            r#"
            CREATE TABLE customers(
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                email TEXT,
                country TEXT,
                created_at TEXT
            );
            CREATE TABLE products(
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                sku TEXT NOT NULL UNIQUE,
                name TEXT NOT NULL,
                price REAL,
                stock INTEGER
            );
            CREATE TABLE orders(
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                customer_id INTEGER REFERENCES customers(id),
                product_id INTEGER REFERENCES products(id),
                quantity INTEGER,
                total REAL,
                order_date TEXT
            );
            CREATE TABLE employees(
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                title TEXT,
                department TEXT,
                salary REAL,
                hiredate TEXT
            );
            CREATE VIEW v_order_summary AS
              SELECT o.id, c.name AS customer, p.name AS product, o.quantity, o.total
              FROM orders o
              JOIN customers c ON c.id = o.customer_id
              JOIN products p ON p.id = o.product_id;

            INSERT INTO customers(name,email,country,created_at) VALUES
             ('Alice Zhang','alice@example.com','China','2024-01-05'),
             ('Bob Li','bob@example.com','China','2024-02-11'),
             ('Carol Wang','carol@example.com','Singapore','2024-03-02'),
             ('David Chen','david@example.com','USA','2024-03-19'),
             ('Eve Liu','eve@example.com','UK','2024-04-01'),
             ('Frank Wu','frank@example.com','China','2024-04-22');
            INSERT INTO products(sku,name,price,stock) VALUES
             ('A-100','Wireless Mouse',19.9,120),
             ('A-101','Mechanical Keyboard',89.0,42),
             ('A-102','27in Monitor',219.0,15),
             ('A-103','USB-C Hub',35.5,88),
             ('A-104','Webcam 1080p',49.9,33);
            INSERT INTO orders(customer_id,product_id,quantity,total,order_date) VALUES
             (1,1,2,39.8,'2024-05-01'),
             (1,2,1,89.0,'2024-05-01'),
             (2,3,1,219.0,'2024-05-03'),
             (3,4,3,106.5,'2024-05-04'),
             (4,5,2,99.8,'2024-05-06'),
             (5,1,5,99.5,'2024-05-08'),
             (6,2,2,178.0,'2024-05-09'),
             (2,5,1,49.9,'2024-05-10');
            INSERT INTO employees(name,title,department,salary,hiredate) VALUES
             ('Grace Hopper','Engineer','R&D',18000,'2020-01-10'),
             ('Alan Turing','Architect','R&D',22000,'2019-06-01'),
             ('Linus T','Maintainer','R&D',20000,'2021-02-15'),
             ('Mary J','Manager','Ops',16000,'2022-08-20');
            "#, // 执行语句
        )?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 通过 SQLite 在线备份 API 将指定备份文件安全还原到新的内存库实例中。
    pub fn restore_from_backup_into_memory(path: &str) -> Result<Self, String> { // 定义公开函数 restore_from_backup_into_memory
        if !Path::new(path).is_file() { // 条件判断
            return Err(format!("备份文件不存在: {path}")); // 返回结果
        } // 结束代码块
        let src = // 绑定变量 src
            SqliteEngine::open_read_only(path).map_err(|err| format!("打开备份失败: {err}"))?; // 错误向上传播
        if !src.integrity_check().to_lowercase().contains("ok") { // 条件判断
            return Err("备份完整性检查失败，未执行还原".into()); // 返回结果
        } // 结束代码块
        let mut restored = // 声明可变变量 restored
            SqliteEngine::open_memory().map_err(|err| format!("创建还原目标失败: {err}"))?; // 错误向上传播
        let backup = rusqlite::backup::Backup::new(&src.conn, &mut restored.conn) // 绑定变量 backup
            .map_err(|err| format!("还原失败: {err}"))?; // 错误处理与转换
        let copied = backup.run_to_completion(50, std::time::Duration::from_millis(20), None); // 绑定变量 copied
        drop(backup); // 调用 drop
        if let Err(err) = copied { // 模式匹配条件分支
            return Err(format!("还原失败，原内存库未替换: {err}")); // 返回结果
        } // 结束代码块
        if !restored.integrity_check().to_lowercase().contains("ok") { // 条件判断
            return Err("还原后的内存库完整性检查失败，未替换".into()); // 返回结果
        } // 结束代码块
        let _ = restored.conn.pragma_update(None, "foreign_keys", "ON"); // 绑定变量 _
        Ok(restored) // 返回成功结果
    } // 结束代码块

    pub fn objects(&self) -> Vec<DbObject> { // 定义公开函数 objects
        let mut out = Vec::new(); // 声明可变变量 out
        let sql = "SELECT name, type FROM sqlite_master WHERE type IN ('table','view') AND name NOT LIKE 'sqlite_%' ORDER BY type DESC, name"; // 绑定变量 sql
        if let Ok(mut st) = self.conn.prepare(sql) { // 模式匹配条件分支
            if let Ok(rows) = st.query_map([], |r| { // 模式匹配条件分支
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)) // 返回成功结果
            }) { // 执行语句
                for row in rows.flatten() { // 遍历循环
                    let kind = if row.1 == "view" { // 绑定变量 kind
                        ObjKind::View // 执行语句
                    } else { // 否则分支
                        ObjKind::Table // 执行语句
                    }; // 结束代码块
                    out.push(DbObject { name: row.0, kind }); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        out // 执行语句
    } // 结束代码块

    pub fn columns(&self, table: &str) -> Vec<Column> { // 定义公开函数 columns
        let mut out = Vec::new(); // 声明可变变量 out
        let sql = format!("PRAGMA table_info({})", quote_ident(table)); // 绑定变量 sql
        if let Ok(mut st) = self.conn.prepare(&sql) { // 模式匹配条件分支
            if let Ok(rows) = st.query_map([], |r| { // 模式匹配条件分支
                Ok(Column { // 返回成功结果
                    cid: r.get::<_, i64>(0)?, // 字段/参数 cid
                    name: r.get::<_, String>(1)?, // 字段/参数 name
                    decl_type: r.get::<_, String>(2).unwrap_or_default(), // 字段/参数 decl_type
                    notnull: r.get::<_, i64>(3).unwrap_or(0) != 0, // 字段/参数 notnull
                    default: r.get::<_, Option<String>>(4).ok().flatten(), // 字段/参数 default
                    pk: r.get::<_, i64>(5).unwrap_or(0) != 0, // 字段/参数 pk
                }) // 结束代码块
            }) { // 执行语句
                for row in rows.flatten() { // 遍历循环
                    out.push(row); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        out // 执行语句
    } // 结束代码块

    pub fn table_has_rowid(&self, table: &str) -> bool { // 定义公开函数 table_has_rowid
        let sql = format!("SELECT rowid FROM {} LIMIT 1", quote_ident(table)); // 绑定变量 sql
        self.conn.prepare(&sql).is_ok() // 执行语句
    } // 结束代码块

    pub fn count(&self, table: &str) -> i64 { // 定义公开函数 count
        let sql = format!("SELECT COUNT(*) FROM {}", quote_ident(table)); // 绑定变量 sql
        self.conn // 执行语句
            .query_row(&sql, [], |r| r.get::<_, i64>(0)) // 调用方法 query_row
            .unwrap_or(0) // 调用方法 unwrap_or
    } // 结束代码块

    pub fn fetch_table( // 定义公开函数 fetch_table
        &self, // 执行语句
        table: &str, // 字段/参数 table
        page: usize, // 字段/参数 page
        page_size: usize, // 字段/参数 page_size
        filter: &str, // 字段/参数 filter
        order: &Option<(String, bool)>, // 字段/参数 order
    ) -> (Vec<Column>, bool, Vec<(i64, Vec<Option<String>>)>, i64) { // 执行语句
        let columns = self.columns(table); // 绑定变量 columns
        let has_rowid = self.table_has_rowid(table); // 绑定变量 has_rowid
        let where_clause = if filter.trim().is_empty() { // 绑定变量 where_clause
            String::new() // 执行语句
        } else { // 否则分支
            format!(" WHERE {}", filter) // 格式化字符串
        }; // 结束代码块
        let order_clause = match order { // 绑定变量 order_clause
            Some((c, asc)) => format!( // 构造有值选项
                " ORDER BY {} {}", // 执行语句
                quote_ident(c), // 调用 quote_ident
                if *asc { "ASC" } else { "DESC" } // 条件判断
            ), // 结束代码块
            None => String::new(), // 匹配分支处理
        }; // 结束代码块
        let total: i64 = self // 绑定变量 total
            .conn // 调用方法 conn
            .query_row( // 调用方法 query_row
                &format!("SELECT COUNT(*) FROM {}{}", quote_ident(table), where_clause), // 执行语句
                [], // 执行语句
                |r| r.get(0), // 执行语句
            ) // 结束代码块
            .unwrap_or(0); // 调用方法 unwrap_or
        let collist = if has_rowid { // 绑定变量 collist
            "rowid, *".to_string() // 执行语句
        } else { // 否则分支
            "*".to_string() // 执行语句
        }; // 结束代码块
        let sql = format!( // 绑定变量 sql
            "SELECT {} FROM {}{}{} LIMIT {} OFFSET {}", // 执行语句
            collist, // 传入或列举 collist
            quote_ident(table), // 调用 quote_ident
            where_clause, // 泛型约束条件
            order_clause, // 传入或列举 order_clause
            page_size, // 传入或列举 page_size
            page * page_size // 执行语句
        ); // 执行语句
        let mut rows = Vec::new(); // 声明可变变量 rows
        if let Ok(mut st) = self.conn.prepare(&sql) { // 模式匹配条件分支
            let ncol = st.column_count(); // 绑定变量 ncol
            if let Ok(mut q) = st.query([]) { // 模式匹配条件分支
                while let Ok(Some(row)) = q.next() { // 模式匹配循环
                    let offset = if has_rowid { 1 } else { 0 }; // 绑定变量 offset
                    let rowid = if has_rowid { // 绑定变量 rowid
                        row.get::<_, i64>(0).unwrap_or(-1) // 执行语句
                    } else { // 否则分支
                        -1 // 执行语句
                    }; // 结束代码块
                    let mut rec = Vec::with_capacity(ncol - offset); // 声明可变变量 rec
                    for i in offset..ncol { // 遍历循环
                        rec.push(match row.get_ref(i) { // 执行语句
                            Ok(ValueRef::Null) => None, // 返回成功结果
                            Ok(ValueRef::Integer(v)) => Some(v.to_string()), // 返回成功结果
                            Ok(ValueRef::Real(v)) => Some(format!("{}", v)), // 返回成功结果
                            Ok(ValueRef::Text(v)) => Some(String::from_utf8_lossy(v).to_string()), // 返回成功结果
                            Ok(ValueRef::Blob(v)) => Some(format!("[BLOB {} bytes]", v.len())), // 返回成功结果
                            Err(_) => None, // 返回错误结果
                        }); // 结束代码块
                    } // 结束代码块
                    rows.push((rowid, rec)); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        (columns, has_rowid, rows, total) // 执行语句
    } // 结束代码块

    pub fn query(&self, sql: &str) -> QueryResult { // 定义公开函数 query
        self.query_with_limit(sql, UI_ROW_LIMIT) // 调用 query_with_limit
    } // 结束代码块

    /// 完整读取查询结果。仅供导出/备份等明确需要全量数据的内部路径使用。
    pub fn query_all(&self, sql: &str) -> QueryResult { // 定义公开函数 query_all
        self.query_with_limit(sql, usize::MAX) // 调用 query_with_limit
    } // 结束代码块

    fn query_with_limit(&self, sql: &str, max_rows: usize) -> QueryResult { // 定义函数 query_with_limit
        let t0 = Instant::now(); // 绑定变量 t0
        let mut st = match self.conn.prepare(sql) { // 声明可变变量 st
            Ok(s) => s, // 返回成功结果
            Err(e) => return QueryResult::err(sql, e), // 返回错误结果
        }; // 结束代码块
        let col_count = st.column_count(); // 绑定变量 col_count
        if col_count == 0 { // 条件判断
            drop(st); // 调用 drop
            return self.execute(sql); // 返回结果
        } // 结束代码块
        let columns: Vec<String> = (0..col_count) // 绑定变量 columns
            .map(|i| st.column_name(i).unwrap_or("").to_string()) // 映射转换值
            .collect(); // 收集为集合
        let may_truncate = st.readonly(); // 绑定变量 may_truncate
        let mut rows_out = Vec::new(); // 声明可变变量 rows_out
        let mut truncated = false; // 声明可变变量 truncated
        let mut rows = match st.query([]) { // 声明可变变量 rows
            Ok(r) => r, // 返回成功结果
            Err(e) => return QueryResult::err(sql, e), // 返回错误结果
        }; // 结束代码块
        loop { // 持续循环
            let row = match rows.next() { // 绑定变量 row
                Ok(Some(row)) => row, // 返回成功结果
                Ok(None) => break, // 返回成功结果
                Err(e) => return QueryResult::err(sql, e), // 返回错误结果
            }; // 结束代码块
            if may_truncate && rows_out.len() >= max_rows { // 条件判断
                truncated = true; // 赋值 truncated
                break; // 跳出循环
            } // 结束代码块
            let mut rec = Vec::with_capacity(col_count); // 声明可变变量 rec
            for i in 0..col_count { // 遍历循环
                rec.push(val_to_opt(row.get_ref(i).unwrap_or(ValueRef::Null))); // 执行语句
            } // 结束代码块
            rows_out.push(rec); // 执行语句
        } // 结束代码块
        QueryResult { // 构造或分支 QueryResult
            columns, // 传入或列举 columns
            rows: rows_out, // 字段/参数 rows
            elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0, // 字段/参数 elapsed_ms
            statement: sql.to_string(), // 字段/参数 statement
            is_select: true, // 字段/参数 is_select
            truncated, // 传入或列举 truncated
            ..Default::default() // 链式调用
        } // 结束代码块
    } // 结束代码块

    pub fn execute(&self, sql: &str) -> QueryResult { // 定义公开函数 execute
        let t0 = Instant::now(); // 绑定变量 t0
        match self.conn.execute(sql, []) { // 模式匹配分支
            Ok(n) => QueryResult { // 返回成功结果
                affected: n as i64, // 字段/参数 affected
                last_insert_rowid: self.conn.last_insert_rowid(), // 字段/参数 last_insert_rowid
                elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0, // 字段/参数 elapsed_ms
                statement: sql.to_string(), // 字段/参数 statement
                ..Default::default() // 链式调用
            }, // 结束代码块
            Err(e) => QueryResult::err(sql, e), // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    pub fn execute_batch(&self, sql: &str) -> Result<()> { // 定义公开函数 execute_batch
        self.conn.execute_batch(sql)?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn run_script(&self, script: &str) -> Vec<QueryResult> { // 定义公开函数 run_script
        let stmts = split_sql(script); // 绑定变量 stmts
        let mut out = Vec::new(); // 声明可变变量 out
        for s in stmts { // 遍历循环
            if s.trim().is_empty() { // 条件判断
                continue; // 跳过本轮继续循环
            } // 结束代码块
            out.push(self.query(&s)); // 执行语句
        } // 结束代码块
        if out.is_empty() { // 条件判断
            out.push(QueryResult { // 执行语句
                statement: script.to_string(), // 字段/参数 statement
                ..Default::default() // 链式调用
            }); // 结束代码块
        } // 结束代码块
        out // 执行语句
    } // 结束代码块

    pub fn run_script_atomic(&self, script: &str) -> Vec<QueryResult> { // 定义公开函数 run_script_atomic
        let stmts = split_sql(script); // 绑定变量 stmts
        if stmts.is_empty() { // 条件判断
            return vec![QueryResult { // 返回结果
                statement: script.to_string(), // 字段/参数 statement
                ..Default::default() // 链式调用
            }]; // 执行语句
        } // 结束代码块
        let has_transaction_control = stmts.iter().any(|s| is_transaction_control(s)); // 绑定变量 has_transaction_control
        if !has_transaction_control { // 条件判断
            if let Err(e) = self.conn.execute_batch("BEGIN") { // 模式匹配条件分支
                return vec![QueryResult::err(script, e)]; // 返回结果
            } // 结束代码块
        } // 结束代码块
        let mut out = Vec::new(); // 声明可变变量 out
        let mut failed = false; // 声明可变变量 failed
        for s in stmts { // 遍历循环
            if s.trim().is_empty() { // 条件判断
                continue; // 跳过本轮继续循环
            } // 结束代码块
            let result = self.query(&s); // 绑定变量 result
            failed = result.error.is_some(); // 赋值 failed
            out.push(result); // 执行语句
            if failed { // 条件判断
                break; // 跳出循环
            } // 结束代码块
        } // 结束代码块
        if failed { // 条件判断
            if !self.conn.is_autocommit() { // 条件判断
                let _ = self.conn.execute_batch("ROLLBACK"); // 绑定变量 _
            } // 结束代码块
        } else if !has_transaction_control { // 否则若满足条件
            if let Err(e) = self.conn.execute_batch("COMMIT") { // 模式匹配条件分支
                let _ = self.conn.execute_batch("ROLLBACK"); // 绑定变量 _
                out.push(QueryResult::err("COMMIT", e)); // 执行语句
            } // 结束代码块
        } else if !self.conn.is_autocommit() { // 否则若满足条件
            if let Err(e) = self.conn.execute_batch("COMMIT") { // 模式匹配条件分支
                let _ = self.conn.execute_batch("ROLLBACK"); // 绑定变量 _
                out.push(QueryResult::err("COMMIT", e)); // 执行语句
            } // 结束代码块
        } // 结束代码块
        if out.is_empty() { // 条件判断
            out.push(QueryResult { // 执行语句
                statement: script.to_string(), // 字段/参数 statement
                ..Default::default() // 链式调用
            }); // 结束代码块
        } // 结束代码块
        out // 执行语句
    } // 结束代码块

    /// Return list of tables that reference others: (child_table, child_col, parent_table, parent_col)（中文说明：返回、列出）
    pub fn foreign_keys(&self) -> Vec<(String, String, String, String)> { // 定义公开函数 foreign_keys
        let mut out = Vec::new(); // 声明可变变量 out
        let tables: Vec<String> = self // 绑定变量 tables
            .objects() // 调用方法 objects
            .into_iter() // 调用方法 into_iter
            .filter(|o| o.kind == ObjKind::Table) // 按条件过滤
            .map(|o| o.name) // 映射转换值
            .collect(); // 收集为集合
        for t in tables { // 遍历循环
            let sql = format!("PRAGMA foreign_key_list({})", quote_ident(&t)); // 绑定变量 sql
            if let Ok(mut st) = self.conn.prepare(&sql) { // 模式匹配条件分支
                if let Ok(rows) = st.query_map([], |r| { // 模式匹配条件分支
                    Ok(( // 返回成功结果
                        r.get::<_, String>(2).unwrap_or_default(), // 执行语句
                        r.get::<_, String>(3).unwrap_or_default(), // 执行语句
                        r.get::<_, String>(4).unwrap_or_default(), // 执行语句
                    )) // 执行语句
                }) { // 执行语句
                    for row in rows.flatten() { // 遍历循环
                        out.push((t.clone(), row.1, row.0, row.2)); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        out // 执行语句
    } // 结束代码块

    pub fn update_cell(&self, table: &str, rowid: i64, col: &str, val: Option<&str>) -> Result<()> { // 定义公开函数 update_cell
        let sql = format!( // 绑定变量 sql
            "UPDATE {} SET {} = ?1 WHERE rowid = ?2", // 赋值 "UPDATE {} SET {}
            quote_ident(table), // 调用 quote_ident
            quote_ident(col) // 调用 quote_ident
        ); // 执行语句
        match val { // 模式匹配分支
            Some(v) => self.conn.execute(&sql, rusqlite::params![v, rowid])?, // 构造有值选项
            None => self // 匹配分支处理
                .conn // 调用方法 conn
                .execute(&sql, rusqlite::params![rusqlite::types::Null, rowid])?, // 调用方法 execute
        }; // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn delete_row(&self, table: &str, rowid: i64) -> Result<()> { // 定义公开函数 delete_row
        let sql = format!("DELETE FROM {} WHERE rowid = ?1", quote_ident(table)); // 绑定变量 sql
        self.conn.execute(&sql, rusqlite::params![rowid])?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn insert_row(&self, table: &str, cols: &[String], vals: &[Option<String>]) -> Result<i64> { // 定义公开函数 insert_row
        let collist: Vec<String> = cols.iter().map(|c| quote_ident(c)).collect(); // 绑定变量 collist
        let placeholders: Vec<String> = (1..=cols.len()).map(|i| format!("?{}", i)).collect(); // 绑定变量 placeholders
        let sql = format!( // 绑定变量 sql
            "INSERT INTO {} ({}) VALUES ({})", // 执行语句
            quote_ident(table), // 调用 quote_ident
            collist.join(", "), // 执行语句
            placeholders.join(", ") // 执行语句
        ); // 执行语句
        let params: Vec<rusqlite::types::Value> = vals // 绑定变量 params
            .iter() // 调用方法 iter
            .map(|v| match v { // 映射转换值
                Some(s) => rusqlite::types::Value::Text(s.clone()), // 构造有值选项
                None => rusqlite::types::Value::Null, // 匹配分支处理
            }) // 结束代码块
            .collect(); // 收集为集合
        self.conn // 执行语句
            .execute(&sql, rusqlite::params_from_iter(params))?; // 调用方法 execute
        Ok(self.conn.last_insert_rowid()) // 返回成功结果
    } // 结束代码块

    pub fn insert_or_replace_row( // 定义公开函数 insert_or_replace_row
        &self, // 执行语句
        table: &str, // 字段/参数 table
        cols: &[String], // 字段/参数 cols
        vals: &[Option<String>], // 字段/参数 vals
    ) -> Result<()> { // 执行语句
        let collist: Vec<String> = cols.iter().map(|c| quote_ident(c)).collect(); // 绑定变量 collist
        let placeholders: Vec<String> = (1..=cols.len()).map(|i| format!("?{}", i)).collect(); // 绑定变量 placeholders
        let sql = format!( // 绑定变量 sql
            "INSERT OR REPLACE INTO {} ({}) VALUES ({})", // 执行语句
            quote_ident(table), // 调用 quote_ident
            collist.join(", "), // 执行语句
            placeholders.join(", ") // 执行语句
        ); // 执行语句
        let params: Vec<rusqlite::types::Value> = vals // 绑定变量 params
            .iter() // 调用方法 iter
            .map(|v| match v { // 映射转换值
                Some(s) => rusqlite::types::Value::Text(s.clone()), // 构造有值选项
                None => rusqlite::types::Value::Null, // 匹配分支处理
            }) // 结束代码块
            .collect(); // 收集为集合
        self.conn // 执行语句
            .execute(&sql, rusqlite::params_from_iter(params))?; // 调用方法 execute
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn pragma_i64(&self, pragma: &str) -> i64 { // 定义公开函数 pragma_i64
        self.conn // 执行语句
            .query_row(&format!("PRAGMA {}", pragma), [], |r| r.get::<_, i64>(0)) // 调用方法 query_row
            .unwrap_or(0) // 调用方法 unwrap_or
    } // 结束代码块

    pub fn pragma_str(&self, pragma: &str) -> String { // 定义公开函数 pragma_str
        self.conn // 执行语句
            .query_row(&format!("PRAGMA {}", pragma), [], |r| r.get::<_, String>(0)) // 调用方法 query_row
            .unwrap_or_default() // 调用方法 unwrap_or_default
    } // 结束代码块

    pub fn integrity_check(&self) -> String { // 定义公开函数 integrity_check
        self.conn // 执行语句
            .query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0)) // 调用方法 query_row
            .unwrap_or_else(|e| e.to_string()) // 调用方法 unwrap_or_else
    } // 结束代码块

    pub fn sqlite_version(&self) -> String { // 定义公开函数 sqlite_version
        self.conn // 执行语句
            .query_row("SELECT sqlite_version()", [], |r| r.get::<_, String>(0)) // 调用方法 query_row
            .unwrap_or_default() // 调用方法 unwrap_or_default
    } // 结束代码块

    pub fn db_file_size(&self) -> u64 { // 定义公开函数 db_file_size
        std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0) // 字段/参数 std
    } // 结束代码块

    // ----- structure objects: indexes / triggers / views -----（中文说明：索引）
    pub fn indexes(&self, table: &str) -> Vec<(String, String)> { // 定义公开函数 indexes
        self.master_list("index", Some(table)) // 调用 master_list
    } // 结束代码块
    pub fn triggers_of(&self, table: &str) -> Vec<(String, String)> { // 定义公开函数 triggers_of
        self.master_list("trigger", Some(table)) // 调用 master_list
    } // 结束代码块
    pub fn triggers(&self) -> Vec<(String, String)> { // 定义公开函数 triggers
        self.master_list("trigger", None) // 调用 master_list
    } // 结束代码块
    pub fn views_list(&self) -> Vec<(String, String)> { // 定义公开函数 views_list
        self.master_list("view", None) // 调用 master_list
    } // 结束代码块
    fn master_list(&self, kind: &str, table: Option<&str>) -> Vec<(String, String)> { // 定义函数 master_list
        let mut v = Vec::new(); // 声明可变变量 v
        let sql = match table { // 绑定变量 sql
            Some(_) => "SELECT name, sql FROM sqlite_master WHERE type=?1 AND tbl_name=?2 AND sql IS NOT NULL ORDER BY name", // 构造有值选项
            None => "SELECT name, sql FROM sqlite_master WHERE type=?1 AND sql IS NOT NULL ORDER BY name", // 匹配分支处理
        }; // 结束代码块
        let mut st = match self.conn.prepare(sql) { // 声明可变变量 st
            Ok(s) => s, // 返回成功结果
            Err(_) => return v, // 返回错误结果
        }; // 结束代码块
        let mut collect = |rows: &mut rusqlite::Rows<'_>| { // 声明可变变量 collect
            while let Ok(Some(r)) = rows.next() { // 模式匹配循环
                let n: String = r.get(0).unwrap_or_default(); // 绑定变量 n
                let s: String = r.get(1).unwrap_or_default(); // 绑定变量 s
                v.push((n, s)); // 执行语句
            } // 结束代码块
        }; // 结束代码块
        if let Some(t) = table { // 模式匹配条件分支
            if let Ok(mut rows) = st.query([kind, t]) { // 模式匹配条件分支
                collect(&mut rows); // 调用 collect
            } // 结束代码块
        } else if let Ok(mut rows) = st.query([kind]) { // 否则若满足条件
            collect(&mut rows); // 调用 collect
        } // 结束代码块
        v // 执行语句
    } // 结束代码块
    pub fn object_sql(&self, kind: &str, name: &str) -> Option<String> { // 定义公开函数 object_sql
        self.conn // 执行语句
            .query_row( // 调用方法 query_row
                "SELECT sql FROM sqlite_master WHERE type=?1 AND name=?2", // 执行语句
                rusqlite::params![kind, name], // 字段/参数 rusqlite
                |r| r.get::<_, String>(0), // 执行语句
            ) // 结束代码块
            .ok() // 调用方法 ok
    } // 结束代码块
    pub fn execute_ddl(&self, sql: &str) -> Result<()> { // 定义公开函数 execute_ddl
        self.conn.execute_batch(sql)?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块
    pub fn create_index( // 定义公开函数 create_index
        &self, // 执行语句
        name: &str, // 字段/参数 name
        table: &str, // 字段/参数 table
        cols: &[String], // 字段/参数 cols
        unique: bool, // 字段/参数 unique
    ) -> Result<()> { // 执行语句
        let cl: Vec<String> = cols.iter().map(|c| quote_ident(c)).collect(); // 绑定变量 cl
        let sql = format!( // 绑定变量 sql
            "CREATE {}INDEX {} ON {} ({})", // 执行语句
            if unique { "UNIQUE " } else { "" }, // 条件判断
            quote_ident(name), // 调用 quote_ident
            quote_ident(table), // 调用 quote_ident
            cl.join(", ") // 执行语句
        ); // 执行语句
        self.conn.execute_batch(&sql)?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块
    pub fn create_view(&self, name: &str, select_sql: &str) -> Result<()> { // 定义公开函数 create_view
        let sql = format!("CREATE VIEW {} AS {}", quote_ident(name), select_sql); // 绑定变量 sql
        self.conn.execute_batch(&sql)?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块
    pub fn drop_object(&self, kind: &str, name: &str) -> Result<()> { // 定义公开函数 drop_object
        let k = match kind.to_ascii_uppercase().as_str() { // 绑定变量 k
            "INDEX" => "INDEX", // 匹配分支处理
            "TRIGGER" => "TRIGGER", // 匹配分支处理
            "VIEW" => "VIEW", // 匹配分支处理
            _ => return Err(anyhow!("unsupported object kind: {kind}")), // 匹配分支处理
        }; // 结束代码块
        self.conn // 执行语句
            .execute_batch(&format!("DROP {} IF EXISTS {}", k, quote_ident(name)))?; // 调用方法 execute_batch
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// Dump schema + data as a SQL script (optionally a single table).（中文说明：可选、表）
    pub fn dump_sql(&self, only_table: Option<&str>) -> String { // 定义公开函数 dump_sql
        let mut out = String::new(); // 声明可变变量 out
        out.push_str("-- Navicat-RS SQL dump\nPRAGMA foreign_keys=OFF;\nBEGIN TRANSACTION;\n\n"); // 执行语句
        let tables: Vec<(String, String)> = { // 绑定变量 tables
            let mut v = Vec::new(); // 声明可变变量 v
            if let Ok(mut st) = self.conn.prepare( // 模式匹配条件分支
                "SELECT name, sql FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name", // 执行语句
            ) { // 执行语句
                if let Ok(mut rows) = st.query([]) { // 模式匹配条件分支
                    while let Ok(Some(r)) = rows.next() { // 模式匹配循环
                        let n: String = r.get(0).unwrap_or_default(); // 绑定变量 n
                        let s: String = r.get(1).unwrap_or_default(); // 绑定变量 s
                        if let Some(f) = only_table { // 模式匹配条件分支
                            if f != n { // 条件判断
                                continue; // 跳过本轮继续循环
                            } // 结束代码块
                        } // 结束代码块
                        v.push((n, s)); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            v // 执行语句
        }; // 结束代码块
        for (name, create) in &tables { // 遍历循环
            if !create.is_empty() { // 条件判断
                out.push_str(&format!("{};\n", create)); // 执行语句
            } // 结束代码块
            let cols = self.columns(name); // 绑定变量 cols
            let colnames: Vec<String> = cols.iter().map(|c| quote_ident(&c.name)).collect(); // 绑定变量 colnames
            let q = self.query_all(&format!("SELECT * FROM {}", quote_ident(name))); // 绑定变量 q
            for row in &q.rows { // 遍历循环
                let vals: Vec<String> = row // 绑定变量 vals
                    .iter() // 调用方法 iter
                    .map(|v| match v { // 映射转换值
                        Some(s) => format!("'{}'", s.replace('\'', "''")), // 构造有值选项
                        None => "NULL".into(), // 匹配分支处理
                    }) // 结束代码块
                    .collect(); // 收集为集合
                out.push_str(&format!( // 执行语句
                    "INSERT INTO {} ({}) VALUES ({});\n", // 执行语句
                    quote_ident(name), // 调用 quote_ident
                    colnames.join(", "), // 执行语句
                    vals.join(", ") // 执行语句
                )); // 执行语句
            } // 结束代码块
            out.push('\n'); // 执行语句
        } // 结束代码块
        for kind in ["view", "index", "trigger"] { // 遍历循环
            let mut v = Vec::new(); // 声明可变变量 v
            let sql = if only_table.is_some() && kind != "view" { // 绑定变量 sql
                "SELECT sql FROM sqlite_master WHERE type=?1 AND tbl_name=?2 AND sql IS NOT NULL" // 执行语句
            } else { // 否则分支
                "SELECT sql FROM sqlite_master WHERE type=?1 AND sql IS NOT NULL" // 执行语句
            }; // 结束代码块
            if let Ok(mut st) = self.conn.prepare(sql) { // 模式匹配条件分支
                let txts: Vec<String> = if let Some(f) = only_table { // 绑定变量 txts
                    if kind != "view" { // 条件判断
                        st.query_map([kind, f], |r| r.get::<_, String>(0)) // 执行语句
                            .ok() // 调用方法 ok
                            .map(|it| it.filter_map(|x| x.ok()).collect()) // 映射转换值
                            .unwrap_or_default() // 调用方法 unwrap_or_default
                    } else { // 否则分支
                        st.query_map([kind], |r| r.get::<_, String>(0)) // 执行语句
                            .ok() // 调用方法 ok
                            .map(|it| it.filter_map(|x| x.ok()).collect()) // 映射转换值
                            .unwrap_or_default() // 调用方法 unwrap_or_default
                    } // 结束代码块
                } else { // 否则分支
                    st.query_map([kind], |r| r.get::<_, String>(0)) // 执行语句
                        .ok() // 调用方法 ok
                        .map(|it| it.filter_map(|x| x.ok()).collect()) // 映射转换值
                        .unwrap_or_default() // 调用方法 unwrap_or_default
                }; // 结束代码块
                v = txts; // 赋值 v
            } // 结束代码块
            for t in v { // 遍历循环
                out.push_str(&format!("{};\n", t)); // 执行语句
            } // 结束代码块
        } // 结束代码块
        out.push_str("\nCOMMIT;\n"); // 执行语句
        out // 执行语句
    } // 结束代码块

    /// Backup (works for both file and in-memory DBs) by writing a consistent（中文说明：文件）
    /// snapshot file via VACUUM INTO.（中文说明：文件）
    pub fn vacuum_into(&self, path: &str) -> Result<()> { // 定义公开函数 vacuum_into
        if path.trim().is_empty() { // 条件判断
            return Err(anyhow!("备份路径不能为空")); // 返回结果
        } // 结束代码块
        let target = Path::new(path); // 绑定变量 target
        if target.is_dir() { // 条件判断
            return Err(anyhow!("备份路径指向目录: {path}")); // 返回结果
        } // 结束代码块
        if self.path != ":memory:" // 条件判断
            && !self.path.is_empty() // 执行语句
            && same_path(Path::new(&self.path), target) // 执行语句
        { // 开始代码块
            return Err(anyhow!("备份路径不能是当前数据库文件")); // 返回结果
        } // 结束代码块
        let parent = target.parent().unwrap_or_else(|| Path::new(".")); // 绑定变量 parent
        if !parent.as_os_str().is_empty() { // 条件判断
            std::fs::create_dir_all(parent)?; // 字段/参数 std
        } // 结束代码块
        let file_name = target // 绑定变量 file_name
            .file_name() // 调用方法 file_name
            .and_then(|s| s.to_str()) // 映射转换值
            .unwrap_or("navicat-rs-backup.sqlite"); // 调用方法 unwrap_or
        let stamp = std::time::SystemTime::now() // 绑定变量 stamp
            .duration_since(std::time::UNIX_EPOCH) // 调用方法 duration_since
            .map(|d| d.as_nanos()) // 映射转换值
            .unwrap_or(0); // 调用方法 unwrap_or
        let tmp = parent.join(format!(".{file_name}.tmp-{}-{stamp}", std::process::id())); // 绑定变量 tmp
        let tmp_s = tmp.to_string_lossy().to_string(); // 绑定变量 tmp_s
        let result = (|| -> Result<()> { // 绑定变量 result
            self.conn.execute("VACUUM INTO ?1", [&tmp_s])?; // 错误向上传播
            let file = std::fs::OpenOptions::new().write(true).open(&tmp)?; // 绑定变量 file
            file.sync_all()?; // 错误向上传播
            drop(file); // 调用 drop
            if target.exists() { // 条件判断
                let backup = std::path::PathBuf::from(format!("{path}.bak")); // 绑定变量 backup
                std::fs::copy(target, &backup)?; // 字段/参数 std
            } // 结束代码块
            std::fs::rename(&tmp, target)?; // 字段/参数 std
            #[cfg(unix)] // 条件编译属性
            { // 开始代码块
                use std::os::unix::fs::PermissionsExt; // 引入模块 std::os::unix::fs::PermissionsExt
                let _ = std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o600)); // 绑定变量 _
            } // 结束代码块
            Ok(()) // 返回成功结果
        })(); // 执行语句
        if result.is_err() { // 条件判断
            let _ = std::fs::remove_file(&tmp); // 绑定变量 _
        } // 结束代码块
        result?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块

impl DbEngine for SqliteEngine { // 实现方法或特征
    fn path(&self) -> &str { // 定义函数 path
        &self.path // 执行语句
    } // 结束代码块
    fn objects(&self) -> Vec<DbObject> { // 定义函数 objects
        self.objects() // 调用 objects
    } // 结束代码块
    fn columns(&self, table: &str) -> Vec<Column> { // 定义函数 columns
        self.columns(table) // 调用 columns
    } // 结束代码块
    fn table_has_rowid(&self, table: &str) -> bool { // 定义函数 table_has_rowid
        self.table_has_rowid(table) // 调用 table_has_rowid
    } // 结束代码块
    fn count(&self, table: &str) -> i64 { // 定义函数 count
        self.count(table) // 调用 count
    } // 结束代码块
    fn fetch_table( // 定义函数 fetch_table
        &self, // 执行语句
        table: &str, // 字段/参数 table
        page: usize, // 字段/参数 page
        page_size: usize, // 字段/参数 page_size
        filter: &str, // 字段/参数 filter
        order: &Option<(String, bool)>, // 字段/参数 order
    ) -> (Vec<Column>, bool, Vec<(i64, Vec<Option<String>>)>, i64) { // 执行语句
        self.fetch_table(table, page, page_size, filter, order) // 调用 fetch_table
    } // 结束代码块
    fn query(&self, sql: &str) -> QueryResult { // 定义函数 query
        self.query(sql) // 调用 query
    } // 结束代码块
    fn query_all(&self, sql: &str) -> QueryResult { // 定义函数 query_all
        self.query_all(sql) // 调用 query_all
    } // 结束代码块
    fn execute(&self, sql: &str) -> QueryResult { // 定义函数 execute
        self.execute(sql) // 调用 execute
    } // 结束代码块
    fn execute_batch(&self, sql: &str) -> Result<()> { // 定义函数 execute_batch
        self.execute_batch(sql) // 调用 execute_batch
    } // 结束代码块
    fn execute_ddl(&self, sql: &str) -> Result<()> { // 定义函数 execute_ddl
        self.execute_ddl(sql) // 调用 execute_ddl
    } // 结束代码块
    fn run_script(&self, script: &str) -> Vec<QueryResult> { // 定义函数 run_script
        self.run_script(script) // 调用 run_script
    } // 结束代码块
    fn run_script_atomic(&self, script: &str) -> Vec<QueryResult> { // 定义函数 run_script_atomic
        self.run_script_atomic(script) // 调用 run_script_atomic
    } // 结束代码块
    fn begin_immediate(&self) -> Result<()> { // 定义函数 begin_immediate
        self.conn.execute_batch("BEGIN IMMEDIATE")?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块
    fn commit(&self) -> Result<()> { // 定义函数 commit
        self.conn.execute_batch("COMMIT")?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块
    fn rollback(&self) -> Result<()> { // 定义函数 rollback
        self.conn.execute_batch("ROLLBACK")?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块
    fn foreign_keys(&self) -> Vec<(String, String, String, String)> { // 定义函数 foreign_keys
        self.foreign_keys() // 调用 foreign_keys
    } // 结束代码块
    fn update_cell(&self, table: &str, rowid: i64, col: &str, val: Option<&str>) -> Result<()> { // 定义函数 update_cell
        self.update_cell(table, rowid, col, val) // 调用 update_cell
    } // 结束代码块
    fn delete_row(&self, table: &str, rowid: i64) -> Result<()> { // 定义函数 delete_row
        self.delete_row(table, rowid) // 调用 delete_row
    } // 结束代码块
    fn insert_row(&self, table: &str, cols: &[String], vals: &[Option<String>]) -> Result<i64> { // 定义函数 insert_row
        self.insert_row(table, cols, vals) // 调用 insert_row
    } // 结束代码块
    fn insert_or_replace_row( // 定义函数 insert_or_replace_row
        &self, // 执行语句
        table: &str, // 字段/参数 table
        cols: &[String], // 字段/参数 cols
        vals: &[Option<String>], // 字段/参数 vals
    ) -> Result<()> { // 执行语句
        self.insert_or_replace_row(table, cols, vals) // 调用 insert_or_replace_row
    } // 结束代码块
    fn pragma_i64(&self, pragma: &str) -> i64 { // 定义函数 pragma_i64
        self.pragma_i64(pragma) // 调用 pragma_i64
    } // 结束代码块
    fn pragma_str(&self, pragma: &str) -> String { // 定义函数 pragma_str
        self.pragma_str(pragma) // 调用 pragma_str
    } // 结束代码块
    fn integrity_check(&self) -> String { // 定义函数 integrity_check
        self.integrity_check() // 调用 integrity_check
    } // 结束代码块
    fn sqlite_version(&self) -> String { // 定义函数 sqlite_version
        self.sqlite_version() // 调用 sqlite_version
    } // 结束代码块
    fn db_file_size(&self) -> u64 { // 定义函数 db_file_size
        self.db_file_size() // 调用 db_file_size
    } // 结束代码块
    fn indexes(&self, table: &str) -> Vec<(String, String)> { // 定义函数 indexes
        self.indexes(table) // 调用 indexes
    } // 结束代码块
    fn triggers_of(&self, table: &str) -> Vec<(String, String)> { // 定义函数 triggers_of
        self.triggers_of(table) // 调用 triggers_of
    } // 结束代码块
    fn triggers(&self) -> Vec<(String, String)> { // 定义函数 triggers
        self.triggers() // 调用 triggers
    } // 结束代码块
    fn views_list(&self) -> Vec<(String, String)> { // 定义函数 views_list
        self.views_list() // 调用 views_list
    } // 结束代码块
    fn object_sql(&self, kind: &str, name: &str) -> Option<String> { // 定义函数 object_sql
        self.object_sql(kind, name) // 调用 object_sql
    } // 结束代码块
    fn create_index(&self, name: &str, table: &str, cols: &[String], unique: bool) -> Result<()> { // 定义函数 create_index
        self.create_index(name, table, cols, unique) // 调用 create_index
    } // 结束代码块
    fn create_view(&self, name: &str, select_sql: &str) -> Result<()> { // 定义函数 create_view
        self.create_view(name, select_sql) // 调用 create_view
    } // 结束代码块
    fn drop_object(&self, kind: &str, name: &str) -> Result<()> { // 定义函数 drop_object
        self.drop_object(kind, name) // 调用 drop_object
    } // 结束代码块
    fn dump_sql(&self, only_table: Option<&str>) -> String { // 定义函数 dump_sql
        self.dump_sql(only_table) // 调用 dump_sql
    } // 结束代码块
    fn vacuum_into(&self, path: &str) -> Result<()> { // 定义函数 vacuum_into
        self.vacuum_into(path) // 调用 vacuum_into
    } // 结束代码块
    fn wal_checkpoint_truncate(&self) { // 定义函数 wal_checkpoint_truncate
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)"); // 绑定变量 _
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn query_limit_does_not_report_exact_limit_as_truncated() { // 定义函数 query_limit_does_not_report_exact_limit_as_truncated
        let engine = SqliteEngine::open_memory_seeded().expect("open seeded database"); // 绑定变量 engine
        let exact = engine.query_with_limit("SELECT id FROM customers ORDER BY id", 6); // 绑定变量 exact
        assert_eq!(exact.rows.len(), 6); // 断言校验结果
        assert!(!exact.truncated); // 断言校验结果

        let truncated = engine.query_with_limit("SELECT id FROM customers ORDER BY id", 5); // 绑定变量 truncated
        assert_eq!(truncated.rows.len(), 5); // 断言校验结果
        assert!(truncated.truncated); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn backup_refuses_to_overwrite_open_database() { // 定义函数 backup_refuses_to_overwrite_open_database
        let dir = std::env::temp_dir().join(format!( // 绑定变量 dir
            "navicat-rs-backup-{}-{}", // 执行语句
            std::process::id(), // 字段/参数 std
            std::time::SystemTime::now() // 字段/参数 std
                .duration_since(std::time::UNIX_EPOCH) // 调用方法 duration_since
                .map(|d| d.as_nanos()) // 映射转换值
                .unwrap_or(0) // 调用方法 unwrap_or
        )); // 执行语句
        std::fs::create_dir_all(&dir).expect("create temp dir"); // 字段/参数 std
        let path = dir.join("live.sqlite"); // 绑定变量 path
        let path_text = path.to_string_lossy().to_string(); // 绑定变量 path_text
        let engine = SqliteEngine::open(&path_text).expect("open database"); // 绑定变量 engine
        engine // 执行语句
            .conn // 调用方法 conn
            .execute_batch("CREATE TABLE t(id INTEGER); INSERT INTO t VALUES(1);") // 调用方法 execute_batch
            .expect("seed database"); // 提取结果值
        assert!(engine.vacuum_into(&path_text).is_err()); // 断言校验结果
        assert!(engine.query("SELECT COUNT(*) FROM t").error.is_none()); // 断言校验结果
        drop(engine); // 调用 drop
        let _ = std::fs::remove_dir_all(dir); // 绑定变量 _
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn quote_ident_escapes_double_quotes() { // 定义函数 quote_ident_escapes_double_quotes
        assert_eq!(quote_ident("a\"b"), "\"a\"\"b\""); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn atomic_script_rolls_back_after_first_error() { // 定义函数 atomic_script_rolls_back_after_first_error
        let engine = SqliteEngine::open_memory().expect("open memory database"); // 绑定变量 engine
        engine // 执行语句
            .execute_batch("CREATE TABLE t(id INTEGER PRIMARY KEY)") // 调用方法 execute_batch
            .expect("create table"); // 提取结果值
        let results = engine.run_script_atomic( // 绑定变量 results
            "INSERT INTO t VALUES(1); INSERT INTO missing VALUES(2); INSERT INTO t VALUES(3);", // 执行语句
        ); // 执行语句
        assert!(results.iter().any(|result| result.error.is_some())); // 断言校验结果
        assert_eq!(engine.count("t"), 0); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn json_import_rolls_back_whole_batch() { // 定义函数 json_import_rolls_back_whole_batch
        let engine = SqliteEngine::open_memory().expect("open memory database"); // 绑定变量 engine
        engine // 执行语句
            .execute_batch("CREATE TABLE t(id INTEGER PRIMARY KEY)") // 调用方法 execute_batch
            .expect("create table"); // 提取结果值
        let result = // 绑定变量 result
            navicat_domain::sql::import_json_text(&engine, "t", r#"[{"id":1},{"id":1}]"#); // 字段/参数 navicat_domain
        assert!(result.is_err()); // 断言校验结果
        assert_eq!(engine.count("t"), 0); // 断言校验结果
    } // 结束代码块
} // 结束代码块
