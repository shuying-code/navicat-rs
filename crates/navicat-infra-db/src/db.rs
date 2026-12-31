use anyhow::{anyhow, Result};
use navicat_domain::engine::DbEngine;
use navicat_domain::fs::same_path;
pub use navicat_domain::model::{Column, DbObject, ObjKind, QueryResult, UI_ROW_LIMIT};
pub use navicat_domain::sql::{build_create_table, is_transaction_control, quote_ident, split_sql};
use rusqlite::types::ValueRef;
use rusqlite::{Connection as SqlConn, OpenFlags};
use std::path::Path;
use std::time::Instant;

pub struct SqliteEngine {
    pub conn: SqlConn,
    pub path: String,
}

fn val_to_opt(v: ValueRef<'_>) -> Option<String> {
    match v {
        ValueRef::Null => None,
        ValueRef::Integer(i) => Some(i.to_string()),
        ValueRef::Real(f) => {
            if f.fract() == 0.0 && f.is_finite() {
                Some(format!("{}", f as i64))
            } else {
                Some(format!("{}", f))
            }
        }
        ValueRef::Text(t) => Some(String::from_utf8_lossy(t).to_string()),
        ValueRef::Blob(b) => Some(format!("[BLOB {} bytes]", b.len())),
    }
}

impl SqliteEngine {
    pub fn open(path: &str) -> Result<Self> {
        let conn = SqlConn::open(path)?;
        conn.pragma_update(None, "foreign_keys", "ON").ok();
        conn.busy_timeout(std::time::Duration::from_secs(5)).ok();
        Ok(SqliteEngine {
            conn,
            path: path.to_string(),
        })
    }

    pub fn open_read_only(path: &str) -> Result<Self> {
        let conn = SqlConn::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        conn.busy_timeout(std::time::Duration::from_secs(5)).ok();
        Ok(SqliteEngine {
            conn,
            path: path.to_string(),
        })
    }

    pub fn open_memory() -> Result<Self> {
        let conn = SqlConn::open_in_memory()?;
        conn.pragma_update(None, "foreign_keys", "ON").ok();
        Ok(SqliteEngine {
            conn,
            path: ":memory:".into(),
        })
    }

    pub fn open_memory_seeded() -> Result<Self> {
        let eng = Self::open_memory()?;
        eng.seed_demo()?;
        Ok(eng)
    }

    pub fn seed_demo(&self) -> Result<()> {
        self.conn.execute_batch(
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
            "#,
        )?;
        Ok(())
    }

    /// 通过 SQLite 在线备份 API 将指定备份文件安全还原到新的内存库实例中。
    pub fn restore_from_backup_into_memory(path: &str) -> Result<Self, String> {
        if !Path::new(path).is_file() {
            return Err(format!("备份文件不存在: {path}"));
        }
        let src =
            SqliteEngine::open_read_only(path).map_err(|err| format!("打开备份失败: {err}"))?;
        if !src.integrity_check().to_lowercase().contains("ok") {
            return Err("备份完整性检查失败，未执行还原".into());
        }
        let mut restored =
            SqliteEngine::open_memory().map_err(|err| format!("创建还原目标失败: {err}"))?;
        let backup = rusqlite::backup::Backup::new(&src.conn, &mut restored.conn)
            .map_err(|err| format!("还原失败: {err}"))?;
        let copied = backup.run_to_completion(50, std::time::Duration::from_millis(20), None);
        drop(backup);
        if let Err(err) = copied {
            return Err(format!("还原失败，原内存库未替换: {err}"));
        }
        if !restored.integrity_check().to_lowercase().contains("ok") {
            return Err("还原后的内存库完整性检查失败，未替换".into());
        }
        let _ = restored.conn.pragma_update(None, "foreign_keys", "ON");
        Ok(restored)
    }

    pub fn objects(&self) -> Vec<DbObject> {
        let mut out = Vec::new();
        let sql = "SELECT name, type FROM sqlite_master WHERE type IN ('table','view') AND name NOT LIKE 'sqlite_%' ORDER BY type DESC, name";
        if let Ok(mut st) = self.conn.prepare(sql) {
            if let Ok(rows) = st.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            }) {
                for row in rows.flatten() {
                    let kind = if row.1 == "view" {
                        ObjKind::View
                    } else {
                        ObjKind::Table
                    };
                    out.push(DbObject { name: row.0, kind });
                }
            }
        }
        out
    }

    pub fn columns(&self, table: &str) -> Vec<Column> {
        let mut out = Vec::new();
        let sql = format!("PRAGMA table_info({})", quote_ident(table));
        if let Ok(mut st) = self.conn.prepare(&sql) {
            if let Ok(rows) = st.query_map([], |r| {
                Ok(Column {
                    cid: r.get::<_, i64>(0)?,
                    name: r.get::<_, String>(1)?,
                    decl_type: r.get::<_, String>(2).unwrap_or_default(),
                    notnull: r.get::<_, i64>(3).unwrap_or(0) != 0,
                    default: r.get::<_, Option<String>>(4).ok().flatten(),
                    pk: r.get::<_, i64>(5).unwrap_or(0) != 0,
                })
            }) {
                for row in rows.flatten() {
                    out.push(row);
                }
            }
        }
        out
    }

    pub fn table_has_rowid(&self, table: &str) -> bool {
        let sql = format!("SELECT rowid FROM {} LIMIT 1", quote_ident(table));
        self.conn.prepare(&sql).is_ok()
    }

    pub fn count(&self, table: &str) -> i64 {
        let sql = format!("SELECT COUNT(*) FROM {}", quote_ident(table));
        self.conn
            .query_row(&sql, [], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
    }

    pub fn fetch_table(
        &self,
        table: &str,
        page: usize,
        page_size: usize,
        filter: &str,
        order: &Option<(String, bool)>,
    ) -> (Vec<Column>, bool, Vec<(i64, Vec<Option<String>>)>, i64) {
        let columns = self.columns(table);
        let has_rowid = self.table_has_rowid(table);
        let where_clause = if filter.trim().is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", filter)
        };
        let order_clause = match order {
            Some((c, asc)) => format!(
                " ORDER BY {} {}",
                quote_ident(c),
                if *asc { "ASC" } else { "DESC" }
            ),
            None => String::new(),
        };
        let total: i64 = self
            .conn
            .query_row(
                &format!("SELECT COUNT(*) FROM {}{}", quote_ident(table), where_clause),
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let collist = if has_rowid {
            "rowid, *".to_string()
        } else {
            "*".to_string()
        };
        let sql = format!(
            "SELECT {} FROM {}{}{} LIMIT {} OFFSET {}",
            collist,
            quote_ident(table),
            where_clause,
            order_clause,
            page_size,
            page * page_size
        );
        let mut rows = Vec::new();
        if let Ok(mut st) = self.conn.prepare(&sql) {
            let ncol = st.column_count();
            if let Ok(mut q) = st.query([]) {
                while let Ok(Some(row)) = q.next() {
                    let offset = if has_rowid { 1 } else { 0 };
                    let rowid = if has_rowid {
                        row.get::<_, i64>(0).unwrap_or(-1)
                    } else {
                        -1
                    };
                    let mut rec = Vec::with_capacity(ncol - offset);
                    for i in offset..ncol {
                        rec.push(match row.get_ref(i) {
                            Ok(ValueRef::Null) => None,
                            Ok(ValueRef::Integer(v)) => Some(v.to_string()),
                            Ok(ValueRef::Real(v)) => Some(format!("{}", v)),
                            Ok(ValueRef::Text(v)) => Some(String::from_utf8_lossy(v).to_string()),
                            Ok(ValueRef::Blob(v)) => Some(format!("[BLOB {} bytes]", v.len())),
                            Err(_) => None,
                        });
                    }
                    rows.push((rowid, rec));
                }
            }
        }
        (columns, has_rowid, rows, total)
    }

    pub fn query(&self, sql: &str) -> QueryResult {
        self.query_with_limit(sql, UI_ROW_LIMIT)
    }

    /// 完整读取查询结果。仅供导出/备份等明确需要全量数据的内部路径使用。
    pub fn query_all(&self, sql: &str) -> QueryResult {
        self.query_with_limit(sql, usize::MAX)
    }

    fn query_with_limit(&self, sql: &str, max_rows: usize) -> QueryResult {
        let t0 = Instant::now();
        let mut st = match self.conn.prepare(sql) {
            Ok(s) => s,
            Err(e) => return QueryResult::err(sql, e),
        };
        let col_count = st.column_count();
        if col_count == 0 {
            drop(st);
            return self.execute(sql);
        }
        let columns: Vec<String> = (0..col_count)
            .map(|i| st.column_name(i).unwrap_or("").to_string())
            .collect();
        let may_truncate = st.readonly();
        let mut rows_out = Vec::new();
        let mut truncated = false;
        let mut rows = match st.query([]) {
            Ok(r) => r,
            Err(e) => return QueryResult::err(sql, e),
        };
        loop {
            let row = match rows.next() {
                Ok(Some(row)) => row,
                Ok(None) => break,
                Err(e) => return QueryResult::err(sql, e),
            };
            if may_truncate && rows_out.len() >= max_rows {
                truncated = true;
                break;
            }
            let mut rec = Vec::with_capacity(col_count);
            for i in 0..col_count {
                rec.push(val_to_opt(row.get_ref(i).unwrap_or(ValueRef::Null)));
            }
            rows_out.push(rec);
        }
        QueryResult {
            columns,
            rows: rows_out,
            elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
            statement: sql.to_string(),
            is_select: true,
            truncated,
            ..Default::default()
        }
    }

    pub fn execute(&self, sql: &str) -> QueryResult {
        let t0 = Instant::now();
        match self.conn.execute(sql, []) {
            Ok(n) => QueryResult {
                affected: n as i64,
                last_insert_rowid: self.conn.last_insert_rowid(),
                elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
                statement: sql.to_string(),
                ..Default::default()
            },
            Err(e) => QueryResult::err(sql, e),
        }
    }

    pub fn execute_batch(&self, sql: &str) -> Result<()> {
        self.conn.execute_batch(sql)?;
        Ok(())
    }

    pub fn run_script(&self, script: &str) -> Vec<QueryResult> {
        let stmts = split_sql(script);
        let mut out = Vec::new();
        for s in stmts {
            if s.trim().is_empty() {
                continue;
            }
            out.push(self.query(&s));
        }
        if out.is_empty() {
            out.push(QueryResult {
                statement: script.to_string(),
                ..Default::default()
            });
        }
        out
    }

    pub fn run_script_atomic(&self, script: &str) -> Vec<QueryResult> {
        let stmts = split_sql(script);
        if stmts.is_empty() {
            return vec![QueryResult {
                statement: script.to_string(),
                ..Default::default()
            }];
        }
        let has_transaction_control = stmts.iter().any(|s| is_transaction_control(s));
        if !has_transaction_control {
            if let Err(e) = self.conn.execute_batch("BEGIN") {
                return vec![QueryResult::err(script, e)];
            }
        }
        let mut out = Vec::new();
        let mut failed = false;
        for s in stmts {
            if s.trim().is_empty() {
                continue;
            }
            let result = self.query(&s);
            failed = result.error.is_some();
            out.push(result);
            if failed {
                break;
            }
        }
        if failed {
            if !self.conn.is_autocommit() {
                let _ = self.conn.execute_batch("ROLLBACK");
            }
        } else if !has_transaction_control {
            if let Err(e) = self.conn.execute_batch("COMMIT") {
                let _ = self.conn.execute_batch("ROLLBACK");
                out.push(QueryResult::err("COMMIT", e));
            }
        } else if !self.conn.is_autocommit() {
            if let Err(e) = self.conn.execute_batch("COMMIT") {
                let _ = self.conn.execute_batch("ROLLBACK");
                out.push(QueryResult::err("COMMIT", e));
            }
        }
        if out.is_empty() {
            out.push(QueryResult {
                statement: script.to_string(),
                ..Default::default()
            });
        }
        out
    }

    /// Return list of tables that reference others: (child_table, child_col, parent_table, parent_col)
    pub fn foreign_keys(&self) -> Vec<(String, String, String, String)> {
        let mut out = Vec::new();
        let tables: Vec<String> = self
            .objects()
            .into_iter()
            .filter(|o| o.kind == ObjKind::Table)
            .map(|o| o.name)
            .collect();
        for t in tables {
            let sql = format!("PRAGMA foreign_key_list({})", quote_ident(&t));
            if let Ok(mut st) = self.conn.prepare(&sql) {
                if let Ok(rows) = st.query_map([], |r| {
                    Ok((
                        r.get::<_, String>(2).unwrap_or_default(),
                        r.get::<_, String>(3).unwrap_or_default(),
                        r.get::<_, String>(4).unwrap_or_default(),
                    ))
                }) {
                    for row in rows.flatten() {
                        out.push((t.clone(), row.1, row.0, row.2));
                    }
                }
            }
        }
        out
    }

    pub fn update_cell(&self, table: &str, rowid: i64, col: &str, val: Option<&str>) -> Result<()> {
        let sql = format!(
            "UPDATE {} SET {} = ?1 WHERE rowid = ?2",
            quote_ident(table),
            quote_ident(col)
        );
        match val {
            Some(v) => self.conn.execute(&sql, rusqlite::params![v, rowid])?,
            None => self
                .conn
                .execute(&sql, rusqlite::params![rusqlite::types::Null, rowid])?,
        };
        Ok(())
    }

    pub fn delete_row(&self, table: &str, rowid: i64) -> Result<()> {
        let sql = format!("DELETE FROM {} WHERE rowid = ?1", quote_ident(table));
        self.conn.execute(&sql, rusqlite::params![rowid])?;
        Ok(())
    }

    pub fn insert_row(&self, table: &str, cols: &[String], vals: &[Option<String>]) -> Result<i64> {
        let collist: Vec<String> = cols.iter().map(|c| quote_ident(c)).collect();
        let placeholders: Vec<String> = (1..=cols.len()).map(|i| format!("?{}", i)).collect();
        let sql = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            quote_ident(table),
            collist.join(", "),
            placeholders.join(", ")
        );
        let params: Vec<rusqlite::types::Value> = vals
            .iter()
            .map(|v| match v {
                Some(s) => rusqlite::types::Value::Text(s.clone()),
                None => rusqlite::types::Value::Null,
            })
            .collect();
        self.conn
            .execute(&sql, rusqlite::params_from_iter(params))?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn insert_or_replace_row(
        &self,
        table: &str,
        cols: &[String],
        vals: &[Option<String>],
    ) -> Result<()> {
        let collist: Vec<String> = cols.iter().map(|c| quote_ident(c)).collect();
        let placeholders: Vec<String> = (1..=cols.len()).map(|i| format!("?{}", i)).collect();
        let sql = format!(
            "INSERT OR REPLACE INTO {} ({}) VALUES ({})",
            quote_ident(table),
            collist.join(", "),
            placeholders.join(", ")
        );
        let params: Vec<rusqlite::types::Value> = vals
            .iter()
            .map(|v| match v {
                Some(s) => rusqlite::types::Value::Text(s.clone()),
                None => rusqlite::types::Value::Null,
            })
            .collect();
        self.conn
            .execute(&sql, rusqlite::params_from_iter(params))?;
        Ok(())
    }

    pub fn pragma_i64(&self, pragma: &str) -> i64 {
        self.conn
            .query_row(&format!("PRAGMA {}", pragma), [], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
    }

    pub fn pragma_str(&self, pragma: &str) -> String {
        self.conn
            .query_row(&format!("PRAGMA {}", pragma), [], |r| r.get::<_, String>(0))
            .unwrap_or_default()
    }

    pub fn integrity_check(&self) -> String {
        self.conn
            .query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap_or_else(|e| e.to_string())
    }

    pub fn sqlite_version(&self) -> String {
        self.conn
            .query_row("SELECT sqlite_version()", [], |r| r.get::<_, String>(0))
            .unwrap_or_default()
    }

    pub fn db_file_size(&self) -> u64 {
        std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0)
    }

    // ----- structure objects: indexes / triggers / views -----
    pub fn indexes(&self, table: &str) -> Vec<(String, String)> {
        self.master_list("index", Some(table))
    }
    pub fn triggers_of(&self, table: &str) -> Vec<(String, String)> {
        self.master_list("trigger", Some(table))
    }
    pub fn triggers(&self) -> Vec<(String, String)> {
        self.master_list("trigger", None)
    }
    pub fn views_list(&self) -> Vec<(String, String)> {
        self.master_list("view", None)
    }
    fn master_list(&self, kind: &str, table: Option<&str>) -> Vec<(String, String)> {
        let mut v = Vec::new();
        let sql = match table {
            Some(_) => "SELECT name, sql FROM sqlite_master WHERE type=?1 AND tbl_name=?2 AND sql IS NOT NULL ORDER BY name",
            None => "SELECT name, sql FROM sqlite_master WHERE type=?1 AND sql IS NOT NULL ORDER BY name",
        };
        let mut st = match self.conn.prepare(sql) {
            Ok(s) => s,
            Err(_) => return v,
        };
        let mut collect = |rows: &mut rusqlite::Rows<'_>| {
            while let Ok(Some(r)) = rows.next() {
                let n: String = r.get(0).unwrap_or_default();
                let s: String = r.get(1).unwrap_or_default();
                v.push((n, s));
            }
        };
        if let Some(t) = table {
            if let Ok(mut rows) = st.query([kind, t]) {
                collect(&mut rows);
            }
        } else if let Ok(mut rows) = st.query([kind]) {
            collect(&mut rows);
        }
        v
    }
    pub fn object_sql(&self, kind: &str, name: &str) -> Option<String> {
        self.conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type=?1 AND name=?2",
                rusqlite::params![kind, name],
                |r| r.get::<_, String>(0),
            )
            .ok()
    }
    pub fn execute_ddl(&self, sql: &str) -> Result<()> {
        self.conn.execute_batch(sql)?;
        Ok(())
    }
    pub fn create_index(
        &self,
        name: &str,
        table: &str,
        cols: &[String],
        unique: bool,
    ) -> Result<()> {
        let cl: Vec<String> = cols.iter().map(|c| quote_ident(c)).collect();
        let sql = format!(
            "CREATE {}INDEX {} ON {} ({})",
            if unique { "UNIQUE " } else { "" },
            quote_ident(name),
            quote_ident(table),
            cl.join(", ")
        );
        self.conn.execute_batch(&sql)?;
        Ok(())
    }
    pub fn create_view(&self, name: &str, select_sql: &str) -> Result<()> {
        let sql = format!("CREATE VIEW {} AS {}", quote_ident(name), select_sql);
        self.conn.execute_batch(&sql)?;
        Ok(())
    }
    pub fn drop_object(&self, kind: &str, name: &str) -> Result<()> {
        let k = match kind.to_ascii_uppercase().as_str() {
            "INDEX" => "INDEX",
            "TRIGGER" => "TRIGGER",
            "VIEW" => "VIEW",
            _ => return Err(anyhow!("unsupported object kind: {kind}")),
        };
        self.conn
            .execute_batch(&format!("DROP {} IF EXISTS {}", k, quote_ident(name)))?;
        Ok(())
    }

    /// Dump schema + data as a SQL script (optionally a single table).
    pub fn dump_sql(&self, only_table: Option<&str>) -> String {
        let mut out = String::new();
        out.push_str("-- Navicat-RS SQL dump\nPRAGMA foreign_keys=OFF;\nBEGIN TRANSACTION;\n\n");
        let tables: Vec<(String, String)> = {
            let mut v = Vec::new();
            if let Ok(mut st) = self.conn.prepare(
                "SELECT name, sql FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
            ) {
                if let Ok(mut rows) = st.query([]) {
                    while let Ok(Some(r)) = rows.next() {
                        let n: String = r.get(0).unwrap_or_default();
                        let s: String = r.get(1).unwrap_or_default();
                        if let Some(f) = only_table {
                            if f != n {
                                continue;
                            }
                        }
                        v.push((n, s));
                    }
                }
            }
            v
        };
        for (name, create) in &tables {
            if !create.is_empty() {
                out.push_str(&format!("{};\n", create));
            }
            let cols = self.columns(name);
            let colnames: Vec<String> = cols.iter().map(|c| quote_ident(&c.name)).collect();
            let q = self.query_all(&format!("SELECT * FROM {}", quote_ident(name)));
            for row in &q.rows {
                let vals: Vec<String> = row
                    .iter()
                    .map(|v| match v {
                        Some(s) => format!("'{}'", s.replace('\'', "''")),
                        None => "NULL".into(),
                    })
                    .collect();
                out.push_str(&format!(
                    "INSERT INTO {} ({}) VALUES ({});\n",
                    quote_ident(name),
                    colnames.join(", "),
                    vals.join(", ")
                ));
            }
            out.push('\n');
        }
        for kind in ["view", "index", "trigger"] {
            let mut v = Vec::new();
            let sql = if only_table.is_some() && kind != "view" {
                "SELECT sql FROM sqlite_master WHERE type=?1 AND tbl_name=?2 AND sql IS NOT NULL"
            } else {
                "SELECT sql FROM sqlite_master WHERE type=?1 AND sql IS NOT NULL"
            };
            if let Ok(mut st) = self.conn.prepare(sql) {
                let txts: Vec<String> = if let Some(f) = only_table {
                    if kind != "view" {
                        st.query_map([kind, f], |r| r.get::<_, String>(0))
                            .ok()
                            .map(|it| it.filter_map(|x| x.ok()).collect())
                            .unwrap_or_default()
                    } else {
                        st.query_map([kind], |r| r.get::<_, String>(0))
                            .ok()
                            .map(|it| it.filter_map(|x| x.ok()).collect())
                            .unwrap_or_default()
                    }
                } else {
                    st.query_map([kind], |r| r.get::<_, String>(0))
                        .ok()
                        .map(|it| it.filter_map(|x| x.ok()).collect())
                        .unwrap_or_default()
                };
                v = txts;
            }
            for t in v {
                out.push_str(&format!("{};\n", t));
            }
        }
        out.push_str("\nCOMMIT;\n");
        out
    }

    /// Backup (works for both file and in-memory DBs) by writing a consistent
    /// snapshot file via VACUUM INTO.
    pub fn vacuum_into(&self, path: &str) -> Result<()> {
        if path.trim().is_empty() {
            return Err(anyhow!("备份路径不能为空"));
        }
        let target = Path::new(path);
        if target.is_dir() {
            return Err(anyhow!("备份路径指向目录: {path}"));
        }
        if self.path != ":memory:"
            && !self.path.is_empty()
            && same_path(Path::new(&self.path), target)
        {
            return Err(anyhow!("备份路径不能是当前数据库文件"));
        }
        let parent = target.parent().unwrap_or_else(|| Path::new("."));
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
        let file_name = target
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("navicat-rs-backup.sqlite");
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp = parent.join(format!(".{file_name}.tmp-{}-{stamp}", std::process::id()));
        let tmp_s = tmp.to_string_lossy().to_string();
        let result = (|| -> Result<()> {
            self.conn.execute("VACUUM INTO ?1", [&tmp_s])?;
            let file = std::fs::OpenOptions::new().write(true).open(&tmp)?;
            file.sync_all()?;
            drop(file);
            if target.exists() {
                let backup = std::path::PathBuf::from(format!("{path}.bak"));
                std::fs::copy(target, &backup)?;
            }
            std::fs::rename(&tmp, target)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o600));
            }
            Ok(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        result?;
        Ok(())
    }
}

impl DbEngine for SqliteEngine {
    fn path(&self) -> &str {
        &self.path
    }
    fn objects(&self) -> Vec<DbObject> {
        self.objects()
    }
    fn columns(&self, table: &str) -> Vec<Column> {
        self.columns(table)
    }
    fn table_has_rowid(&self, table: &str) -> bool {
        self.table_has_rowid(table)
    }
    fn count(&self, table: &str) -> i64 {
        self.count(table)
    }
    fn fetch_table(
        &self,
        table: &str,
        page: usize,
        page_size: usize,
        filter: &str,
        order: &Option<(String, bool)>,
    ) -> (Vec<Column>, bool, Vec<(i64, Vec<Option<String>>)>, i64) {
        self.fetch_table(table, page, page_size, filter, order)
    }
    fn query(&self, sql: &str) -> QueryResult {
        self.query(sql)
    }
    fn query_all(&self, sql: &str) -> QueryResult {
        self.query_all(sql)
    }
    fn execute(&self, sql: &str) -> QueryResult {
        self.execute(sql)
    }
    fn execute_batch(&self, sql: &str) -> Result<()> {
        self.execute_batch(sql)
    }
    fn execute_ddl(&self, sql: &str) -> Result<()> {
        self.execute_ddl(sql)
    }
    fn run_script(&self, script: &str) -> Vec<QueryResult> {
        self.run_script(script)
    }
    fn run_script_atomic(&self, script: &str) -> Vec<QueryResult> {
        self.run_script_atomic(script)
    }
    fn begin_immediate(&self) -> Result<()> {
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        Ok(())
    }
    fn commit(&self) -> Result<()> {
        self.conn.execute_batch("COMMIT")?;
        Ok(())
    }
    fn rollback(&self) -> Result<()> {
        self.conn.execute_batch("ROLLBACK")?;
        Ok(())
    }
    fn foreign_keys(&self) -> Vec<(String, String, String, String)> {
        self.foreign_keys()
    }
    fn update_cell(&self, table: &str, rowid: i64, col: &str, val: Option<&str>) -> Result<()> {
        self.update_cell(table, rowid, col, val)
    }
    fn delete_row(&self, table: &str, rowid: i64) -> Result<()> {
        self.delete_row(table, rowid)
    }
    fn insert_row(&self, table: &str, cols: &[String], vals: &[Option<String>]) -> Result<i64> {
        self.insert_row(table, cols, vals)
    }
    fn insert_or_replace_row(
        &self,
        table: &str,
        cols: &[String],
        vals: &[Option<String>],
    ) -> Result<()> {
        self.insert_or_replace_row(table, cols, vals)
    }
    fn pragma_i64(&self, pragma: &str) -> i64 {
        self.pragma_i64(pragma)
    }
    fn pragma_str(&self, pragma: &str) -> String {
        self.pragma_str(pragma)
    }
    fn integrity_check(&self) -> String {
        self.integrity_check()
    }
    fn sqlite_version(&self) -> String {
        self.sqlite_version()
    }
    fn db_file_size(&self) -> u64 {
        self.db_file_size()
    }
    fn indexes(&self, table: &str) -> Vec<(String, String)> {
        self.indexes(table)
    }
    fn triggers_of(&self, table: &str) -> Vec<(String, String)> {
        self.triggers_of(table)
    }
    fn triggers(&self) -> Vec<(String, String)> {
        self.triggers()
    }
    fn views_list(&self) -> Vec<(String, String)> {
        self.views_list()
    }
    fn object_sql(&self, kind: &str, name: &str) -> Option<String> {
        self.object_sql(kind, name)
    }
    fn create_index(&self, name: &str, table: &str, cols: &[String], unique: bool) -> Result<()> {
        self.create_index(name, table, cols, unique)
    }
    fn create_view(&self, name: &str, select_sql: &str) -> Result<()> {
        self.create_view(name, select_sql)
    }
    fn drop_object(&self, kind: &str, name: &str) -> Result<()> {
        self.drop_object(kind, name)
    }
    fn dump_sql(&self, only_table: Option<&str>) -> String {
        self.dump_sql(only_table)
    }
    fn vacuum_into(&self, path: &str) -> Result<()> {
        self.vacuum_into(path)
    }
    fn wal_checkpoint_truncate(&self) {
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_limit_does_not_report_exact_limit_as_truncated() {
        let engine = SqliteEngine::open_memory_seeded().expect("open seeded database");
        let exact = engine.query_with_limit("SELECT id FROM customers ORDER BY id", 6);
        assert_eq!(exact.rows.len(), 6);
        assert!(!exact.truncated);

        let truncated = engine.query_with_limit("SELECT id FROM customers ORDER BY id", 5);
        assert_eq!(truncated.rows.len(), 5);
        assert!(truncated.truncated);
    }

    #[test]
    fn backup_refuses_to_overwrite_open_database() {
        let dir = std::env::temp_dir().join(format!(
            "navicat-rs-backup-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("create temp dir");
        let path = dir.join("live.sqlite");
        let path_text = path.to_string_lossy().to_string();
        let engine = SqliteEngine::open(&path_text).expect("open database");
        engine
            .conn
            .execute_batch("CREATE TABLE t(id INTEGER); INSERT INTO t VALUES(1);")
            .expect("seed database");
        assert!(engine.vacuum_into(&path_text).is_err());
        assert!(engine.query("SELECT COUNT(*) FROM t").error.is_none());
        drop(engine);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn quote_ident_escapes_double_quotes() {
        assert_eq!(quote_ident("a\"b"), "\"a\"\"b\"");
    }

    #[test]
    fn atomic_script_rolls_back_after_first_error() {
        let engine = SqliteEngine::open_memory().expect("open memory database");
        engine
            .execute_batch("CREATE TABLE t(id INTEGER PRIMARY KEY)")
            .expect("create table");
        let results = engine.run_script_atomic(
            "INSERT INTO t VALUES(1); INSERT INTO missing VALUES(2); INSERT INTO t VALUES(3);",
        );
        assert!(results.iter().any(|result| result.error.is_some()));
        assert_eq!(engine.count("t"), 0);
    }

    #[test]
    fn json_import_rolls_back_whole_batch() {
        let engine = SqliteEngine::open_memory().expect("open memory database");
        engine
            .execute_batch("CREATE TABLE t(id INTEGER PRIMARY KEY)")
            .expect("create table");
        let result =
            navicat_domain::sql::import_json_text(&engine, "t", r#"[{"id":1},{"id":1}]"#);
        assert!(result.is_err());
        assert_eq!(engine.count("t"), 0);
    }
}
