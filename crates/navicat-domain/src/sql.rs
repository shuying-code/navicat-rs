//! 纯 SQL 与数据变换辅助函数（零 GUI 与零具体数据库驱动依赖）。

use crate::engine::DbEngine; // 引入模块 crate::engine::DbEngine
use crate::model::{Column, ObjKind}; // 引入模块 crate::model::
use anyhow::{anyhow, Result}; // 引入模块 anyhow::

/// 给标识符加双引号并转义内部双引号。
pub fn quote_ident(name: &str) -> String { // 定义公开函数 quote_ident
    format!("\"{}\"", name.replace('"', "\"\"")) // 格式化字符串
} // 结束代码块

/// 判断语句是否控制事务。
pub fn is_transaction_control(statement: &str) -> bool { // 定义公开函数 is_transaction_control
    let keyword = statement // 绑定变量 keyword
        .trim_start() // 调用方法 trim_start
        .split(|c: char| c.is_whitespace() || c == ';') // 调用方法 split
        .next() // 调用方法 next
        .unwrap_or("") // 调用方法 unwrap_or
        .to_ascii_uppercase(); // 调用方法 to_ascii_uppercase
    matches!( // 执行语句
        keyword.as_str(), // 执行语句
        "BEGIN" | "START" | "COMMIT" | "END" | "ROLLBACK" // 执行语句
    ) // 结束代码块
} // 结束代码块

/// Split a SQL script into statements, respecting single/double quotes, line comments and block comments.（中文说明：加锁、拆分）
pub fn split_sql(script: &str) -> Vec<String> { // 定义公开函数 split_sql
    let mut out = Vec::new(); // 声明可变变量 out
    let mut cur = String::new(); // 声明可变变量 cur
    let mut chars = script.chars().peekable(); // 声明可变变量 chars
    let mut in_s = false; // 声明可变变量 in_s
    let mut in_d = false; // 声明可变变量 in_d
    let mut in_line = false; // 声明可变变量 in_line
    let mut in_block = false; // 声明可变变量 in_block
    while let Some(c) = chars.next() { // 模式匹配循环
        if in_line { // 条件判断
            cur.push(c); // 执行语句
            if c == '\n' { // 条件判断
                in_line = false; // 赋值 in_line
            } // 结束代码块
            continue; // 跳过本轮继续循环
        } // 结束代码块
        if in_block { // 条件判断
            cur.push(c); // 执行语句
            if c == '*' && chars.peek() == Some(&'/') { // 条件判断
                cur.push(chars.next().unwrap()); // 执行语句
                in_block = false; // 赋值 in_block
            } // 结束代码块
            continue; // 跳过本轮继续循环
        } // 结束代码块
        if in_s { // 条件判断
            cur.push(c); // 执行语句
            if c == '\'' { // 条件判断
                in_s = false; // 赋值 in_s
            } // 结束代码块
            continue; // 跳过本轮继续循环
        } // 结束代码块
        if in_d { // 条件判断
            cur.push(c); // 执行语句
            if c == '"' { // 条件判断
                in_d = false; // 赋值 in_d
            } // 结束代码块
            continue; // 跳过本轮继续循环
        } // 结束代码块
        match c { // 模式匹配分支
            '\'' => { // 匹配分支处理
                in_s = true; // 赋值 in_s
                cur.push(c); // 执行语句
            } // 结束代码块
            '"' => { // 匹配分支处理
                in_d = true; // 赋值 in_d
                cur.push(c); // 执行语句
            } // 结束代码块
            '-' if chars.peek() == Some(&'-') => { // 匹配分支处理
                in_line = true; // 赋值 in_line
                cur.push(c); // 执行语句
            } // 结束代码块
            '/' if chars.peek() == Some(&'*') => { // 匹配分支处理
                cur.push(c); // 执行语句
                cur.push(chars.next().unwrap()); // 执行语句
                in_block = true; // 赋值 in_block
            } // 结束代码块
            ';' => { // 匹配分支处理
                out.push(cur.trim().to_string()); // 执行语句
                cur.clear(); // 执行语句
            } // 结束代码块
            _ => cur.push(c), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
    if !cur.trim().is_empty() { // 条件判断
        out.push(cur.trim().to_string()); // 执行语句
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 由列定义生成建表列片段。
pub fn build_create_table(columns: &[Column]) -> Result<String> { // 定义公开函数 build_create_table
    if columns.is_empty() { // 条件判断
        return Err(anyhow!("no columns")); // 返回结果
    } // 结束代码块
    let mut defs = Vec::new(); // 声明可变变量 defs
    for c in columns { // 遍历循环
        let mut d = format!( // 声明可变变量 d
            "{} {}", // 执行语句
            quote_ident(&c.name), // 调用 quote_ident
            if c.decl_type.is_empty() { // 条件判断
                "TEXT" // 执行语句
            } else { // 否则分支
                &c.decl_type // 执行语句
            } // 结束代码块
        ); // 执行语句
        if c.pk { // 条件判断
            d.push_str(" PRIMARY KEY"); // 执行语句
        } // 结束代码块
        if c.notnull && !c.pk { // 条件判断
            d.push_str(" NOT NULL"); // 执行语句
        } // 结束代码块
        if let Some(def) = &c.default { // 模式匹配条件分支
            if !def.is_empty() { // 条件判断
                d.push_str(&format!(" DEFAULT {}", def)); // 执行语句
            } // 结束代码块
        } // 结束代码块
        defs.push(d); // 执行语句
    } // 结束代码块
    Ok(defs.join(", ")) // 返回成功结果
} // 结束代码块

/// 把 `CREATE TABLE <old> (...)` 中的表名替换为新表名（按 ASCII 字节定位，避免 Unicode 大小写改变索引）。
pub fn rename_create_table(create_sql: &str, new_name: &str) -> String { // 定义公开函数 rename_create_table
    if create_sql.is_empty() { // 条件判断
        return String::new(); // 返回结果
    } // 结束代码块
    if let Some(pos) = create_sql // 模式匹配条件分支
        .as_bytes() // 调用方法 as_bytes
        .windows("CREATE TABLE".len()) // 调用方法 windows
        .position(|w| w.eq_ignore_ascii_case(b"CREATE TABLE")) // 调用方法 position
    { // 开始代码块
        let after = &create_sql[pos + "CREATE TABLE".len()..]; // 绑定变量 after
        let trimmed = after.trim_start(); // 绑定变量 trimmed
        if let Some(paren) = trimmed.find('(') { // 模式匹配条件分支
            let rest = &trimmed[paren..]; // 绑定变量 rest
            let head = &create_sql[..pos]; // 绑定变量 head
            return format!("{}CREATE TABLE {}{}", head, quote_ident(new_name), rest); // 返回结果
        } // 结束代码块
    } // 结束代码块
    create_sql.to_string() // 执行语句
} // 结束代码块

/// Non-destructive SQL pretty-printer: uppercases keywords *outside* string（中文说明）
/// literals / quoted identifiers and inserts line breaks before major clauses.（中文说明：插入）
/// String literals and quoted identifiers are preserved verbatim.（中文说明）
pub fn beautify_sql(sql: &str) -> String { // 定义公开函数 beautify_sql
    const KEYWORDS: &[&str] = &[ // 定义常量 KEYWORDS
        "SELECT", "FROM", "WHERE", "GROUP", "BY", "ORDER", "HAVING", "LIMIT", "OFFSET", "JOIN", // 执行语句
        "LEFT", "RIGHT", "INNER", "OUTER", "ON", "AND", "OR", "NOT", "INSERT", "INTO", "VALUES", // 执行语句
        "UPDATE", "SET", "DELETE", "CREATE", "TABLE", "ALTER", "DROP", "AS", "DISTINCT", "UNION", // 执行语句
        "ALL", "CASE", "WHEN", "THEN", "ELSE", "END", "IS", "NULL", "IN", "LIKE", "BETWEEN", "ASC", // 执行语句
        "DESC", "COUNT", "SUM", "AVG", "MIN", "MAX", // 执行语句
    ]; // 执行语句

    let mut up = String::new(); // 声明可变变量 up
    let mut chars = sql.chars().peekable(); // 声明可变变量 chars
    let (mut in_single, mut in_double) = (false, false); // 解构绑定变量
    while let Some(c) = chars.next() { // 模式匹配循环
        if in_single { // 条件判断
            up.push(c); // 执行语句
            if c == '\'' { // 条件判断
                in_single = false; // 赋值 in_single
            } // 结束代码块
            continue; // 跳过本轮继续循环
        } // 结束代码块
        if in_double { // 条件判断
            up.push(c); // 执行语句
            if c == '"' { // 条件判断
                in_double = false; // 赋值 in_double
            } // 结束代码块
            continue; // 跳过本轮继续循环
        } // 结束代码块
        match c { // 模式匹配分支
            '\'' => { // 匹配分支处理
                in_single = true; // 赋值 in_single
                up.push(c); // 执行语句
            } // 结束代码块
            '"' => { // 匹配分支处理
                in_double = true; // 赋值 in_double
                up.push(c); // 执行语句
            } // 结束代码块
            _ if c.is_alphabetic() => { // 匹配分支处理
                let mut w = String::from(c); // 声明可变变量 w
                while let Some(&n) = chars.peek() { // 模式匹配循环
                    if n.is_alphanumeric() || n == '_' { // 条件判断
                        w.push(n); // 执行语句
                        chars.next(); // 执行语句
                    } else { // 否则分支
                        break; // 跳出循环
                    } // 结束代码块
                } // 结束代码块
                let upper = w.to_uppercase(); // 绑定变量 upper
                if KEYWORDS.contains(&upper.as_str()) { // 条件判断
                    up.push_str(&upper); // 执行语句
                } else { // 否则分支
                    up.push_str(&w); // 执行语句
                } // 结束代码块
            } // 结束代码块
            _ => up.push(c), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    for k in [ // 遍历循环
        "FROM", // 执行语句
        "WHERE", // 执行语句
        "GROUP BY", // 执行语句
        "ORDER BY", // 执行语句
        "HAVING", // 执行语句
        "LIMIT", // 执行语句
        "UNION", // 执行语句
        "LEFT JOIN", // 执行语句
        "RIGHT JOIN", // 执行语句
        "INNER JOIN", // 执行语句
        "JOIN", // 执行语句
    ] { // 执行语句
        up = up.replace(&format!(" {} ", k), &format!("\n{} ", k)); // 赋值 up
    } // 结束代码块
    up.trim().to_string() // 执行语句
} // 结束代码块

/// 按指定规则对单个字段值脱敏。
pub fn mask_value(val: &str, rule: &str) -> String { // 定义公开函数 mask_value
    match rule { // 模式匹配分支
        "姓名保留首字" => match val.chars().next() { // 匹配分支处理
            Some(first) => format!("{}**", first), // 构造有值选项
            None => "***".into(), // 匹配分支处理
        }, // 结束代码块
        "邮箱掩码" => match val.split_once('@') { // 匹配分支处理
            Some((local, domain)) => { // 构造有值选项
                let first = local // 绑定变量 first
                    .chars() // 调用方法 chars
                    .next() // 调用方法 next
                    .map(|c| c.to_string()) // 映射转换值
                    .unwrap_or_default(); // 调用方法 unwrap_or_default
                format!("{}***@{}", first, domain) // 格式化字符串
            } // 结束代码块
            None => "***".into(), // 匹配分支处理
        }, // 结束代码块
        "手机掩码" => { // 匹配分支处理
            let chars: Vec<char> = val.chars().collect(); // 绑定变量 chars
            if chars.len() >= 7 { // 条件判断
                let head: String = chars[..3].iter().collect(); // 绑定变量 head
                let tail: String = chars[chars.len() - 2..].iter().collect(); // 绑定变量 tail
                format!("{}****{}", head, tail) // 格式化字符串
            } else { // 否则分支
                "***".into() // 执行语句
            } // 结束代码块
        } // 结束代码块
        "随机数字" => { // 匹配分支处理
            let len = val.chars().count().max(6); // 绑定变量 len
            (0..len) // 执行语句
                .map(|_| char::from_digit(rand::random::<u32>() % 10, 10).unwrap()) // 映射转换值
                .collect() // 收集为集合
        } // 结束代码块
        _ => "***".into(), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 分析 SQL 文本并返回大纲与重构建议报告。
pub fn analyze_sql(sql: &str) -> String { // 定义公开函数 analyze_sql
    let mut out = String::new(); // 声明可变变量 out
    let stmts = split_sql(sql); // 绑定变量 stmts
    out.push_str(&format!("语句数: {}\n", stmts.len())); // 执行语句
    let mut all_tables: Vec<String> = Vec::new(); // 声明可变变量 all_tables
    let mut all_cols: Vec<String> = Vec::new(); // 声明可变变量 all_cols
    let mut suggestions: Vec<String> = Vec::new(); // 声明可变变量 suggestions
    for (i, s) in stmts.iter().enumerate() { // 遍历循环
        let upper = s.to_uppercase(); // 绑定变量 upper
        let kind = [ // 绑定变量 kind
            "SELECT", "INSERT", "UPDATE", "DELETE", "CREATE", "ALTER", "DROP", "WITH", // 执行语句
        ] // 结束代码块
        .iter() // 调用方法 iter
        .find(|k| upper.trim_start().starts_with(**k)) // 调用方法 find
        .copied() // 调用方法 copied
        .unwrap_or("OTHER"); // 调用方法 unwrap_or
        out.push_str(&format!("\n[{:02}] 类型: {}\n", i + 1, kind)); // 执行语句
        let mut first_line: String = s // 声明可变变量 first_line
            .lines() // 调用方法 lines
            .next() // 调用方法 next
            .unwrap_or("") // 调用方法 unwrap_or
            .trim() // 调用方法 trim
            .chars() // 调用方法 chars
            .take(90) // 调用方法 take
            .collect(); // 收集为集合
        if first_line.is_empty() { // 条件判断
            first_line = "(空)".into(); // 赋值 first_line
        } // 结束代码块
        out.push_str(&format!("     {}", first_line)); // 执行语句
        if s.lines().count() > 1 { // 条件判断
            out.push_str(" ..."); // 执行语句
        } // 结束代码块
        out.push('\n'); // 执行语句
        let tables = extract_after_keywords(s, &["FROM", "JOIN", "INTO", "UPDATE"]); // 绑定变量 tables
        if !tables.is_empty() { // 条件判断
            out.push_str(&format!("     引用表: {}\n", tables.join(", "))); // 执行语句
            for t in &tables { // 遍历循环
                if !all_tables.contains(t) { // 条件判断
                    all_tables.push(t.clone()); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        if kind == "SELECT" { // 条件判断
            if upper.contains("SELECT *") { // 条件判断
                suggestions.push(format!( // 执行语句
                    "语句 {}: 使用 SELECT * 会读取全部列，建议显式列出所需字段", // 执行语句
                    i + 1 // 执行语句
                )); // 执行语句
            } // 结束代码块
            if !upper.contains("WHERE") && upper.contains("FROM") && !upper.contains("LIMIT") { // 条件判断
                suggestions.push(format!( // 执行语句
                    "语句 {}: 缺少 WHERE/LIMIT，可能返回全表，请注意性能", // 执行语句
                    i + 1 // 执行语句
                )); // 执行语句
            } // 结束代码块
            let cols = extract_select_columns(s); // 绑定变量 cols
            if !cols.is_empty() { // 条件判断
                out.push_str(&format!("     输出列: {}\n", cols.join(", "))); // 执行语句
                for c in cols { // 遍历循环
                    if !all_cols.contains(&c) { // 条件判断
                        all_cols.push(c); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        if kind == "UPDATE" && !upper.contains("WHERE") { // 条件判断
            suggestions.push(format!("语句 {}: UPDATE 无 WHERE，将更新整表", i + 1)); // 执行语句
        } // 结束代码块
        if kind == "DELETE" && !upper.contains("WHERE") { // 条件判断
            suggestions.push(format!("语句 {}: DELETE 无 WHERE，将删除整表数据", i + 1)); // 执行语句
        } // 结束代码块
        if upper.contains(", ") // 条件判断
            && upper.contains("FROM") // 执行语句
            && upper.contains("WHERE") // 执行语句
            && !upper.contains("JOIN") // 执行语句
        { // 开始代码块
            suggestions.push(format!("语句 {}: 隐式连接写法，建议改用显式 JOIN", i + 1)); // 执行语句
        } // 结束代码块
    } // 结束代码块
    out.push_str("\n---- 汇总 ----\n"); // 执行语句
    out.push_str(&format!( // 执行语句
        "涉及表 ({}): {}\n", // 执行语句
        all_tables.len(), // 执行语句
        if all_tables.is_empty() { // 条件判断
            "（无）".to_string() // 执行语句
        } else { // 否则分支
            all_tables.join(", ") // 执行语句
        } // 结束代码块
    )); // 执行语句
    out.push_str(&format!( // 执行语句
        "涉及输出列 ({}): {}\n", // 执行语句
        all_cols.len(), // 执行语句
        if all_cols.is_empty() { // 条件判断
            "（无）".to_string() // 执行语句
        } else { // 否则分支
            all_cols.join(", ") // 执行语句
        } // 结束代码块
    )); // 执行语句
    out.push_str("\n---- 重构建议 ----\n"); // 执行语句
    if suggestions.is_empty() { // 条件判断
        out.push_str("未发现明显问题。\n"); // 执行语句
    } else { // 否则分支
        for s in suggestions { // 遍历循环
            out.push_str(&format!("- {}\n", s)); // 执行语句
        } // 结束代码块
    } // 结束代码块
    out // 执行语句
} // 结束代码块

fn extract_after_keywords(sql: &str, keywords: &[&str]) -> Vec<String> { // 定义函数 extract_after_keywords
    let mut out = Vec::new(); // 声明可变变量 out
    let tokens: Vec<&str> = sql.split_whitespace().collect(); // 绑定变量 tokens
    for (i, tok) in tokens.iter().enumerate() { // 遍历循环
        if keywords.iter().any(|k| tok.eq_ignore_ascii_case(k)) { // 条件判断
            if let Some(next) = tokens.get(i + 1) { // 模式匹配条件分支
                let t = next.trim_matches(|c: char| { // 绑定变量 t
                    c == '(' || c == ')' || c == ',' || c == ';' || c == '"' || c == '`' // 执行语句
                }); // 结束代码块
                if !t.is_empty() // 条件判断
                    && !t.eq_ignore_ascii_case("SELECT") // 执行语句
                    && !t.eq_ignore_ascii_case("ON") // 执行语句
                { // 开始代码块
                    if !out.iter().any(|x: &String| x.eq_ignore_ascii_case(t)) { // 条件判断
                        out.push(t.to_string()); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    out // 执行语句
} // 结束代码块

fn extract_select_columns(sql: &str) -> Vec<String> { // 定义函数 extract_select_columns
    let upper = sql.to_uppercase(); // 绑定变量 upper
    let Some(sel) = upper.find("SELECT") else { // 绑定变量 Some
        return Vec::new(); // 返回结果
    }; // 结束代码块
    let Some(from) = upper.find("FROM") else { // 绑定变量 Some
        return Vec::new(); // 返回结果
    }; // 结束代码块
    if from <= sel { // 条件判断
        return Vec::new(); // 返回结果
    } // 结束代码块
    let raw = &sql[sel + 6..from]; // 绑定变量 raw
    raw.split(',') // 执行语句
        .map(|c| { // 映射转换值
            let c = c.trim(); // 绑定变量 c
            let c = c.split_whitespace().next().unwrap_or(c); // 绑定变量 c
            c.trim_matches(|ch: char| ch == '(' || ch == ')') // 执行语句
                .to_string() // 类型/字符串转换
        }) // 结束代码块
        .filter(|c| !c.is_empty() && c != "*" && !c.contains('(')) // 按条件过滤
        .collect() // 收集为集合
} // 结束代码块

/// 跨表搜索包含指定关键字的字段值，最多返回 500 条命中。
pub fn find_in_db(e: &dyn DbEngine, needle: &str) -> Vec<(String, String, String)> { // 定义公开函数 find_in_db
    let mut hits = Vec::new(); // 声明可变变量 hits
    if needle.trim().is_empty() { // 条件判断
        return hits; // 返回结果
    } // 结束代码块
    let tables: Vec<String> = e // 绑定变量 tables
        .objects() // 调用方法 objects
        .into_iter() // 调用方法 into_iter
        .filter(|o| o.kind == ObjKind::Table) // 按条件过滤
        .map(|o| o.name) // 映射转换值
        .collect(); // 收集为集合
    let esc = needle.replace('\'', "''"); // 绑定变量 esc
    for t in tables { // 遍历循环
        for c in e.columns(&t) { // 遍历循环
            let sql = format!( // 绑定变量 sql
                "SELECT CAST({} AS TEXT) FROM {} WHERE CAST({} AS TEXT) LIKE '%{}%' LIMIT 20", // 执行语句
                quote_ident(&c.name), // 调用 quote_ident
                quote_ident(&t), // 调用 quote_ident
                quote_ident(&c.name), // 调用 quote_ident
                esc // 执行语句
            ); // 执行语句
            let r = e.query(&sql); // 绑定变量 r
            if r.error.is_none() { // 条件判断
                for row in r.rows { // 遍历循环
                    if let Some(v) = row.into_iter().next().flatten() { // 模式匹配条件分支
                        hits.push((t.clone(), c.name.clone(), v)); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            if hits.len() >= 500 { // 条件判断
                return hits; // 返回结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    hits // 执行语句
} // 结束代码块

fn json_val_to_string(v: &serde_json::Value) -> Option<String> { // 定义函数 json_val_to_string
    match v { // 模式匹配分支
        serde_json::Value::Null => None, // 匹配分支处理
        serde_json::Value::String(s) => Some(s.clone()), // 匹配分支处理
        other => Some(other.to_string()), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// Import a JSON array of objects into a table atomically. Column set is derived（中文说明：设置、导入）
/// from the union of keys across all objects; missing keys become NULL.（中文说明）
pub fn import_json_text(e: &dyn DbEngine, table: &str, content: &str) -> Result<usize, String> { // 定义公开函数 import_json_text
    let arr: serde_json::Value = // 绑定变量 arr
        serde_json::from_str(content).map_err(|err| format!("JSON 解析失败: {err}"))?; // 字段/参数 serde_json
    let items = arr // 绑定变量 items
        .as_array() // 调用方法 as_array
        .ok_or_else(|| "JSON 顶层需为对象数组".to_string())?; // 错误处理与转换
    if items.is_empty() { // 条件判断
        return Ok(0); // 返回结果
    } // 结束代码块
    let mut cols: Vec<String> = Vec::new(); // 声明可变变量 cols
    for item in items { // 遍历循环
        if let Some(obj) = item.as_object() { // 模式匹配条件分支
            for k in obj.keys() { // 遍历循环
                if !cols.contains(k) { // 条件判断
                    cols.push(k.clone()); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    if let Err(err) = e.begin_immediate() { // 模式匹配条件分支
        return Err(format!("无法开始事务: {err}")); // 返回结果
    } // 结束代码块
    let mut n = 0; // 声明可变变量 n
    for item in items { // 遍历循环
        if let Some(obj) = item.as_object() { // 模式匹配条件分支
            let vals: Vec<Option<String>> = cols // 绑定变量 vals
                .iter() // 调用方法 iter
                .map(|c| obj.get(c).and_then(json_val_to_string)) // 映射转换值
                .collect(); // 收集为集合
            if let Err(err) = e.insert_row(table, &cols, &vals) { // 模式匹配条件分支
                let _ = e.rollback(); // 绑定变量 _
                return Err(format!("JSON 第 {} 条导入失败: {err}", n + 1)); // 返回结果
            } // 结束代码块
            n += 1; // 执行语句
        } // 结束代码块
    } // 结束代码块
    if let Err(err) = e.commit() { // 模式匹配条件分支
        let _ = e.rollback(); // 绑定变量 _
        return Err(format!("JSON 导入提交失败，已回滚: {err}")); // 返回结果
    } // 结束代码块
    Ok(n) // 返回成功结果
} // 结束代码块
