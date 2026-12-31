//! 数据库引擎与领域规则的无界面自检入口。
//! 可通过 `navicat-rs --selftest` 或 `cargo test -p navicat-infra-db` 执行。

use crate::db::{build_create_table, split_sql, SqliteEngine}; // 引入模块 crate::db::
use crate::realdb::has_real_driver; // 引入模块 crate::realdb::has_real_driver
use navicat_domain::model::{Column, DbKind, ObjKind}; // 引入模块 navicat_domain::model::
use navicat_domain::sql::{analyze_sql, beautify_sql, find_in_db, import_json_text, mask_value}; // 引入模块 navicat_domain::sql::

/// SQLite 引擎层与核心纯函数的无界面功能自检，返回进程退出码（0 表示全部通过）。
pub fn run_selftest() -> i32 { // 定义公开函数 run_selftest
    let mut pass = 0u32; // 声明可变变量 pass
    let mut fail = 0u32; // 声明可变变量 fail
    let mut check = |name: &str, ok: bool, detail: String| { // 声明可变变量 check
        if ok { // 条件判断
            pass += 1; // 执行语句
            println!("[PASS] {name}  {detail}"); // 输出控制台信息
        } else { // 否则分支
            fail += 1; // 执行语句
            println!("[FAIL] {name}  {detail}"); // 输出控制台信息
        } // 结束代码块
    }; // 结束代码块

    let eng = match SqliteEngine::open_memory_seeded() { // 绑定变量 eng
        Ok(e) => e, // 返回成功结果
        Err(e) => { // 返回错误结果
            println!("[FATAL] cannot open seeded engine: {e}"); // 输出控制台信息
            return 2; // 返回结果
        } // 结束代码块
    }; // 结束代码块

    // 1. 对象枚举
    let objs = eng.objects(); // 绑定变量 objs
    let has = |n: &str, k: ObjKind| objs.iter().any(|o| o.name == n && o.kind == k); // 绑定变量 has
    let n_tables = objs.iter().filter(|o| o.kind == ObjKind::Table).count(); // 绑定变量 n_tables
    check( // 调用 check
        "objects/表枚举", // 执行语句
        n_tables >= 4 && has("customers", ObjKind::Table) && has("v_order_summary", ObjKind::View), // 执行语句
        format!( // 格式化字符串
            "{n_tables} tables, {} views", // 执行语句
            objs.iter().filter(|o| o.kind == ObjKind::View).count() // 执行语句
        ), // 结束代码块
    ); // 执行语句

    // 2. 行数统计
    let cnt = eng.count("customers"); // 绑定变量 cnt
    check("count/行数统计", cnt == 6, format!("customers = {cnt}")); // 赋值 check("count/行数统计", cnt

    // 3. 查询结果形状
    let q = eng.query("SELECT id, name FROM customers ORDER BY id"); // 绑定变量 q
    check( // 调用 check
        "query/结果集", // 执行语句
        q.error.is_none() && q.columns.len() == 2 && q.rows.len() == 6, // 执行语句
        format!("cols={:?} rows={}", q.columns, q.rows.len()), // 格式化字符串
    ); // 执行语句

    // 4. 插入 / 删除 往返
    let new_id = eng.insert_row( // 绑定变量 new_id
        "customers", // 执行语句
        &[ // 执行语句
            "id".into(), // 执行语句
            "name".into(), // 执行语句
            "email".into(), // 执行语句
            "country".into(), // 执行语句
            "created_at".into(), // 执行语句
        ], // 结束代码块
        &[ // 执行语句
            Some("99".into()), // 构造有值选项
            Some("Selftest".into()), // 构造有值选项
            Some("t@e.st".into()), // 构造有值选项
            Some("CN".into()), // 构造有值选项
            Some("2026-11-01".into()), // 构造有值选项
        ], // 结束代码块
    ); // 执行语句
    let after_ins = eng.count("customers"); // 绑定变量 after_ins
    let rowid = match new_id { // 绑定变量 rowid
        Ok(_) => 99i64, // 返回成功结果
        Err(_) => -1, // 返回错误结果
    }; // 结束代码块
    let ins_ok = after_ins == 7; // 绑定变量 ins_ok
    let _ = eng.delete_row("customers", rowid); // 绑定变量 _
    let after_del = eng.count("customers"); // 绑定变量 after_del
    check( // 调用 check
        "DML/插入与删除", // 执行语句
        ins_ok && after_del == 6, // 执行语句
        format!("insert -> {after_ins}, delete -> {after_del}"), // 格式化字符串
    ); // 执行语句

    // 5. 单元格更新
    eng.update_cell("customers", 1, "country", Some("TESTLAND")) // 执行语句
        .ok(); // 调用方法 ok
    let u = eng.query("SELECT country FROM customers WHERE id = 1"); // 绑定变量 u
    let cell = u // 绑定变量 cell
        .rows // 调用方法 rows
        .first() // 调用方法 first
        .and_then(|r| r.first()) // 映射转换值
        .and_then(|c| c.clone()); // 映射转换值
    check( // 调用 check
        "DML/单元格更新", // 执行语句
        cell.as_deref() == Some("TESTLAND"), // 执行语句
        format!("country = {cell:?}"), // 格式化字符串
    ); // 执行语句
    eng.update_cell("customers", 1, "country", Some("China")) // 执行语句
        .ok(); // 调用方法 ok

    // 6. 多语句脚本
    let res = eng.run_script("SELECT 1; SELECT 2;"); // 绑定变量 res
    check( // 调用 check
        "script/多语句", // 执行语句
        res.len() == 2 && res.iter().all(|r| r.error.is_none()), // 执行语句
        format!("{} results", res.len()), // 格式化字符串
    ); // 执行语句

    // 7. split_sql（中文说明）
    let parts = split_sql("SELECT 1; SELECT 'a;b'; -- note\nSELECT 3"); // 绑定变量 parts
    check("split_sql/分号解析", parts.len() == 3, format!("{parts:?}")); // 调用 check

    // 8. build_create_table + 执行 DDL
    let cols = vec![ // 绑定变量 cols
        Column { // 构造或分支 Column
            cid: 0, // 字段/参数 cid
            name: "id".into(), // 字段/参数 name
            decl_type: "INTEGER".into(), // 字段/参数 decl_type
            notnull: false, // 字段/参数 notnull
            default: None, // 字段/参数 default
            pk: true, // 字段/参数 pk
        }, // 结束代码块
        Column { // 构造或分支 Column
            cid: 1, // 字段/参数 cid
            name: "label".into(), // 字段/参数 name
            decl_type: "TEXT".into(), // 字段/参数 decl_type
            notnull: true, // 字段/参数 notnull
            default: None, // 字段/参数 default
            pk: false, // 字段/参数 pk
        }, // 结束代码块
    ]; // 执行语句
    let ddl_ok = // 绑定变量 ddl_ok
        build_create_table(&cols).map(|d| eng.execute_batch(&format!("CREATE TABLE t_new ({d})"))); // 调用 build_create_table
    let created = ddl_ok.map(|r| r.is_ok()).unwrap_or(false) // 绑定变量 created
        && eng.objects().iter().any(|o| o.name == "t_new"); // 执行语句
    check( // 调用 check
        "DDL/建表语句", // 执行语句
        created, // 传入或列举 created
        "CREATE TABLE t_new generated & executed".into(), // 执行语句
    ); // 执行语句

    // 9. 外键
    let fks = eng.foreign_keys(); // 绑定变量 fks
    check( // 调用 check
        "外键/关系", // 执行语句
        !fks.is_empty(), // 执行语句
        format!("{} foreign keys", fks.len()), // 格式化字符串
    ); // 执行语句

    // 10. 完整性检查
    let integ = eng.integrity_check(); // 绑定变量 integ
    check("完整性检查", integ.to_lowercase().contains("ok"), integ); // 调用 check

    // 11. 版本
    let ver = eng.sqlite_version(); // 绑定变量 ver
    check("SQLite 版本", !ver.is_empty(), ver); // 调用 check

    // 12. 美化 SQL 须大写关键字但保留字符串字面量
    let b = beautify_sql("select name from customers where country = 'China'"); // 绑定变量 b
    check( // 调用 check
        "美化SQL/非破坏性", // 执行语句
        b.contains("SELECT") && b.contains("'China'") && !b.contains("'CHINA'"), // 执行语句
        b.replace('\n', " / "), // 执行语句
    ); // 执行语句

    // 13. 数据脱敏变换
    let m1 = mask_value("Alice", "姓名保留首字"); // 绑定变量 m1
    let m2 = mask_value("alice@example.com", "邮箱掩码"); // 绑定变量 m2
    let m3 = mask_value("13800138000", "手机掩码"); // 绑定变量 m3
    let m4 = mask_value("secret", "全遮蔽 (***)"); // 绑定变量 m4
    check( // 调用 check
        "数据脱敏/规则", // 执行语句
        m1 == "A**" && m2 == "a***@example.com" && m3 == "138****00" && m4 == "***", // 执行语句
        format!("name={m1} email={m2} phone={m3} all={m4}"), // 格式化字符串
    ); // 执行语句

    // 14. “新增记录”占位策略须满足 NOT NULL 约束
    let before = eng.count("customers"); // 绑定变量 before
    let ins = eng.insert_row( // 绑定变量 ins
        "customers", // 执行语句
        &[ // 执行语句
            "name".into(), // 执行语句
            "email".into(), // 执行语句
            "country".into(), // 执行语句
            "created_at".into(), // 执行语句
        ], // 结束代码块
        &[Some(String::new()), None, None, None], // 执行语句
    ); // 执行语句
    let after = eng.count("customers"); // 绑定变量 after
    if let Ok(id) = &ins { // 模式匹配条件分支
        let _ = eng.delete_row("customers", *id); // 绑定变量 _
    } // 结束代码块
    check( // 调用 check
        "添加记录/NOT NULL 占位", // 执行语句
        ins.is_ok() && after == before + 1, // 执行语句
        format!("insert_ok={} rows {} -> {}", ins.is_ok(), before, after), // 格式化字符串
    ); // 执行语句

    // 15. 结构对象：索引创建/删除
    let idx_ok = eng // 绑定变量 idx_ok
        .create_index("idx_cust_country", "customers", &["country".into()], false) // 调用方法 create_index
        .is_ok() // 调用方法 is_ok
        && eng // 执行语句
            .indexes("customers") // 调用方法 indexes
            .iter() // 调用方法 iter
            .any(|(n, _)| n == "idx_cust_country"); // 调用方法 any
    let drop_ok = eng.drop_object("INDEX", "idx_cust_country").is_ok() // 绑定变量 drop_ok
        && !eng // 执行语句
            .indexes("customers") // 调用方法 indexes
            .iter() // 调用方法 iter
            .any(|(n, _)| n == "idx_cust_country"); // 调用方法 any
    check( // 调用 check
        "对象/索引增删", // 执行语句
        idx_ok && drop_ok, // 执行语句
        format!("create={idx_ok} drop={drop_ok}"), // 格式化字符串
    ); // 执行语句

    // 16. 视图创建/删除
    let v_ok = eng // 绑定变量 v_ok
        .create_view("v_test", "SELECT id FROM customers") // 调用方法 create_view
        .is_ok() // 调用方法 is_ok
        && eng.views_list().iter().any(|(n, _)| n == "v_test"); // 执行语句
    let v_drop = eng.drop_object("VIEW", "v_test").is_ok(); // 绑定变量 v_drop
    check( // 调用 check
        "对象/视图增删", // 执行语句
        v_ok && v_drop, // 执行语句
        format!("create={v_ok} drop={v_drop}"), // 格式化字符串
    ); // 执行语句

    // 17. SQL 转储须包含结构与数据
    let dump = eng.dump_sql(None); // 绑定变量 dump
    check( // 调用 check
        "数据泵/SQL 导出", // 执行语句
        dump.contains("CREATE TABLE") // 执行语句
            && dump.contains("INSERT INTO \"customers\"") // 执行语句
            && dump.contains("COMMIT"), // 执行语句
        format!("{} bytes", dump.len()), // 格式化字符串
    ); // 执行语句

    // 18. 内存库备份（VACUUM INTO）
    let bak = std::env::temp_dir().join("navicat_rs_selftest_backup.sqlite"); // 绑定变量 bak
    let bak_s = bak.to_string_lossy().to_string(); // 绑定变量 bak_s
    let bak_ok = eng.vacuum_into(&bak_s).is_ok() // 绑定变量 bak_ok
        && std::fs::metadata(&bak) // 执行语句
            .map(|m| m.len() > 0) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
    let _ = std::fs::remove_file(&bak); // 绑定变量 _
    check("备份/内存库 VACUUM INTO", bak_ok, bak_s); // 调用 check

    // 19. SQL 大纲 / 重构分析
    let report = analyze_sql( // 绑定变量 report
        "SELECT * FROM customers; UPDATE customers SET country='x'; DELETE FROM products;", // 执行语句
    ); // 执行语句
    let outline_ok = report.contains("customers") // 绑定变量 outline_ok
        && report.contains("SELECT *") // 执行语句
        && report.contains("UPDATE 无 WHERE") // 执行语句
        && report.contains("DELETE 无 WHERE"); // 执行语句
    check( // 调用 check
        "SQL大纲/重构建议", // 执行语句
        outline_ok, // 传入或列举 outline_ok
        format!("{} 字符", report.len()), // 格式化字符串
    ); // 执行语句

    // 20. 查找于数据库（跨表值搜索）
    let hits = find_in_db(&eng, "China"); // 绑定变量 hits
    check( // 调用 check
        "查找于数据库", // 执行语句
        !hits.is_empty() && hits.iter().any(|(t, _, _)| t == "customers"), // 执行语句
        format!("{} 处匹配", hits.len()), // 格式化字符串
    ); // 执行语句

    // 21. JSON 导入（对象数组，键取并集）
    let _ = eng.execute_batch("CREATE TABLE jt(id INTEGER, name TEXT)"); // 绑定变量 _
    let jr = import_json_text( // 绑定变量 jr
        &eng, // 执行语句
        "jt", // 执行语句
        r#"[{"id":1,"name":"a"},{"id":2,"name":"b"}]"#, // 执行语句
    ); // 执行语句
    let jcnt = eng.count("jt"); // 绑定变量 jcnt
    check( // 调用 check
        "导入/JSON 数组", // 执行语句
        jr.map(|n| n == 2).unwrap_or(false) && jcnt == 2, // 执行语句
        format!("imported rows={jcnt}"), // 格式化字符串
    ); // 执行语句

    // 22. 跨引擎：真实 PostgreSQL 网络协议驱动已接入
    check( // 调用 check
        "跨引擎/真实驱动", // 执行语句
        has_real_driver(DbKind::PostgreSql), // 调用 has_real_driver
        "PostgreSQL 网络协议驱动已接入".into(), // 执行语句
    ); // 执行语句

    println!("\n==== SELFTEST: {} passed, {} failed ====", pass, fail); // 输出控制台信息
    if fail == 0 { // 条件判断
        0 // 执行语句
    } else { // 否则分支
        1 // 执行语句
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn selftest_passes_headless() { // 定义函数 selftest_passes_headless
        assert_eq!(run_selftest(), 0); // 断言校验结果
    } // 结束代码块
} // 结束代码块
