//! 纯 SQL 与数据变换辅助函数（零 GUI 与零具体数据库驱动依赖）。

use crate::engine::DbEngine;
use crate::model::{Column, ObjKind};
use anyhow::{anyhow, Result};

/// 给标识符加双引号并转义内部双引号。
pub fn quote_ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// 判断语句是否控制事务。
pub fn is_transaction_control(statement: &str) -> bool {
    let keyword = statement
        .trim_start()
        .split(|c: char| c.is_whitespace() || c == ';')
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    matches!(
        keyword.as_str(),
        "BEGIN" | "START" | "COMMIT" | "END" | "ROLLBACK"
    )
}

/// Split a SQL script into statements, respecting single/double quotes, line comments and block comments.
pub fn split_sql(script: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = script.chars().peekable();
    let mut in_s = false;
    let mut in_d = false;
    let mut in_line = false;
    let mut in_block = false;
    while let Some(c) = chars.next() {
        if in_line {
            cur.push(c);
            if c == '\n' {
                in_line = false;
            }
            continue;
        }
        if in_block {
            cur.push(c);
            if c == '*' && chars.peek() == Some(&'/') {
                cur.push(chars.next().unwrap());
                in_block = false;
            }
            continue;
        }
        if in_s {
            cur.push(c);
            if c == '\'' {
                in_s = false;
            }
            continue;
        }
        if in_d {
            cur.push(c);
            if c == '"' {
                in_d = false;
            }
            continue;
        }
        match c {
            '\'' => {
                in_s = true;
                cur.push(c);
            }
            '"' => {
                in_d = true;
                cur.push(c);
            }
            '-' if chars.peek() == Some(&'-') => {
                in_line = true;
                cur.push(c);
            }
            '/' if chars.peek() == Some(&'*') => {
                cur.push(c);
                cur.push(chars.next().unwrap());
                in_block = true;
            }
            ';' => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// 由列定义生成建表列片段。
pub fn build_create_table(columns: &[Column]) -> Result<String> {
    if columns.is_empty() {
        return Err(anyhow!("no columns"));
    }
    let mut defs = Vec::new();
    for c in columns {
        let mut d = format!(
            "{} {}",
            quote_ident(&c.name),
            if c.decl_type.is_empty() {
                "TEXT"
            } else {
                &c.decl_type
            }
        );
        if c.pk {
            d.push_str(" PRIMARY KEY");
        }
        if c.notnull && !c.pk {
            d.push_str(" NOT NULL");
        }
        if let Some(def) = &c.default {
            if !def.is_empty() {
                d.push_str(&format!(" DEFAULT {}", def));
            }
        }
        defs.push(d);
    }
    Ok(defs.join(", "))
}

/// 把 `CREATE TABLE <old> (...)` 中的表名替换为新表名（按 ASCII 字节定位，避免 Unicode 大小写改变索引）。
pub fn rename_create_table(create_sql: &str, new_name: &str) -> String {
    if create_sql.is_empty() {
        return String::new();
    }
    if let Some(pos) = create_sql
        .as_bytes()
        .windows("CREATE TABLE".len())
        .position(|w| w.eq_ignore_ascii_case(b"CREATE TABLE"))
    {
        let after = &create_sql[pos + "CREATE TABLE".len()..];
        let trimmed = after.trim_start();
        if let Some(paren) = trimmed.find('(') {
            let rest = &trimmed[paren..];
            let head = &create_sql[..pos];
            return format!("{}CREATE TABLE {}{}", head, quote_ident(new_name), rest);
        }
    }
    create_sql.to_string()
}

/// Non-destructive SQL pretty-printer: uppercases keywords *outside* string
/// literals / quoted identifiers and inserts line breaks before major clauses.
/// String literals and quoted identifiers are preserved verbatim.
pub fn beautify_sql(sql: &str) -> String {
    const KEYWORDS: &[&str] = &[
        "SELECT", "FROM", "WHERE", "GROUP", "BY", "ORDER", "HAVING", "LIMIT", "OFFSET", "JOIN",
        "LEFT", "RIGHT", "INNER", "OUTER", "ON", "AND", "OR", "NOT", "INSERT", "INTO", "VALUES",
        "UPDATE", "SET", "DELETE", "CREATE", "TABLE", "ALTER", "DROP", "AS", "DISTINCT", "UNION",
        "ALL", "CASE", "WHEN", "THEN", "ELSE", "END", "IS", "NULL", "IN", "LIKE", "BETWEEN", "ASC",
        "DESC", "COUNT", "SUM", "AVG", "MIN", "MAX",
    ];

    let mut up = String::new();
    let mut chars = sql.chars().peekable();
    let (mut in_single, mut in_double) = (false, false);
    while let Some(c) = chars.next() {
        if in_single {
            up.push(c);
            if c == '\'' {
                in_single = false;
            }
            continue;
        }
        if in_double {
            up.push(c);
            if c == '"' {
                in_double = false;
            }
            continue;
        }
        match c {
            '\'' => {
                in_single = true;
                up.push(c);
            }
            '"' => {
                in_double = true;
                up.push(c);
            }
            _ if c.is_alphabetic() => {
                let mut w = String::from(c);
                while let Some(&n) = chars.peek() {
                    if n.is_alphanumeric() || n == '_' {
                        w.push(n);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let upper = w.to_uppercase();
                if KEYWORDS.contains(&upper.as_str()) {
                    up.push_str(&upper);
                } else {
                    up.push_str(&w);
                }
            }
            _ => up.push(c),
        }
    }

    for k in [
        "FROM",
        "WHERE",
        "GROUP BY",
        "ORDER BY",
        "HAVING",
        "LIMIT",
        "UNION",
        "LEFT JOIN",
        "RIGHT JOIN",
        "INNER JOIN",
        "JOIN",
    ] {
        up = up.replace(&format!(" {} ", k), &format!("\n{} ", k));
    }
    up.trim().to_string()
}

/// 按指定规则对单个字段值脱敏。
pub fn mask_value(val: &str, rule: &str) -> String {
    match rule {
        "姓名保留首字" => match val.chars().next() {
            Some(first) => format!("{}**", first),
            None => "***".into(),
        },
        "邮箱掩码" => match val.split_once('@') {
            Some((local, domain)) => {
                let first = local
                    .chars()
                    .next()
                    .map(|c| c.to_string())
                    .unwrap_or_default();
                format!("{}***@{}", first, domain)
            }
            None => "***".into(),
        },
        "手机掩码" => {
            let chars: Vec<char> = val.chars().collect();
            if chars.len() >= 7 {
                let head: String = chars[..3].iter().collect();
                let tail: String = chars[chars.len() - 2..].iter().collect();
                format!("{}****{}", head, tail)
            } else {
                "***".into()
            }
        }
        "随机数字" => {
            let len = val.chars().count().max(6);
            (0..len)
                .map(|_| char::from_digit(rand::random::<u32>() % 10, 10).unwrap())
                .collect()
        }
        _ => "***".into(),
    }
}

/// 分析 SQL 文本并返回大纲与重构建议报告。
pub fn analyze_sql(sql: &str) -> String {
    let mut out = String::new();
    let stmts = split_sql(sql);
    out.push_str(&format!("语句数: {}\n", stmts.len()));
    let mut all_tables: Vec<String> = Vec::new();
    let mut all_cols: Vec<String> = Vec::new();
    let mut suggestions: Vec<String> = Vec::new();
    for (i, s) in stmts.iter().enumerate() {
        let upper = s.to_uppercase();
        let kind = [
            "SELECT", "INSERT", "UPDATE", "DELETE", "CREATE", "ALTER", "DROP", "WITH",
        ]
        .iter()
        .find(|k| upper.trim_start().starts_with(**k))
        .copied()
        .unwrap_or("OTHER");
        out.push_str(&format!("\n[{:02}] 类型: {}\n", i + 1, kind));
        let mut first_line: String = s
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .chars()
            .take(90)
            .collect();
        if first_line.is_empty() {
            first_line = "(空)".into();
        }
        out.push_str(&format!("     {}", first_line));
        if s.lines().count() > 1 {
            out.push_str(" ...");
        }
        out.push('\n');
        let tables = extract_after_keywords(s, &["FROM", "JOIN", "INTO", "UPDATE"]);
        if !tables.is_empty() {
            out.push_str(&format!("     引用表: {}\n", tables.join(", ")));
            for t in &tables {
                if !all_tables.contains(t) {
                    all_tables.push(t.clone());
                }
            }
        }
        if kind == "SELECT" {
            if upper.contains("SELECT *") {
                suggestions.push(format!(
                    "语句 {}: 使用 SELECT * 会读取全部列，建议显式列出所需字段",
                    i + 1
                ));
            }
            if !upper.contains("WHERE") && upper.contains("FROM") && !upper.contains("LIMIT") {
                suggestions.push(format!(
                    "语句 {}: 缺少 WHERE/LIMIT，可能返回全表，请注意性能",
                    i + 1
                ));
            }
            let cols = extract_select_columns(s);
            if !cols.is_empty() {
                out.push_str(&format!("     输出列: {}\n", cols.join(", ")));
                for c in cols {
                    if !all_cols.contains(&c) {
                        all_cols.push(c);
                    }
                }
            }
        }
        if kind == "UPDATE" && !upper.contains("WHERE") {
            suggestions.push(format!("语句 {}: UPDATE 无 WHERE，将更新整表", i + 1));
        }
        if kind == "DELETE" && !upper.contains("WHERE") {
            suggestions.push(format!("语句 {}: DELETE 无 WHERE，将删除整表数据", i + 1));
        }
        if upper.contains(", ")
            && upper.contains("FROM")
            && upper.contains("WHERE")
            && !upper.contains("JOIN")
        {
            suggestions.push(format!("语句 {}: 隐式连接写法，建议改用显式 JOIN", i + 1));
        }
    }
    out.push_str("\n---- 汇总 ----\n");
    out.push_str(&format!(
        "涉及表 ({}): {}\n",
        all_tables.len(),
        if all_tables.is_empty() {
            "（无）".to_string()
        } else {
            all_tables.join(", ")
        }
    ));
    out.push_str(&format!(
        "涉及输出列 ({}): {}\n",
        all_cols.len(),
        if all_cols.is_empty() {
            "（无）".to_string()
        } else {
            all_cols.join(", ")
        }
    ));
    out.push_str("\n---- 重构建议 ----\n");
    if suggestions.is_empty() {
        out.push_str("未发现明显问题。\n");
    } else {
        for s in suggestions {
            out.push_str(&format!("- {}\n", s));
        }
    }
    out
}

fn extract_after_keywords(sql: &str, keywords: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let tokens: Vec<&str> = sql.split_whitespace().collect();
    for (i, tok) in tokens.iter().enumerate() {
        if keywords.iter().any(|k| tok.eq_ignore_ascii_case(k)) {
            if let Some(next) = tokens.get(i + 1) {
                let t = next.trim_matches(|c: char| {
                    c == '(' || c == ')' || c == ',' || c == ';' || c == '"' || c == '`'
                });
                if !t.is_empty()
                    && !t.eq_ignore_ascii_case("SELECT")
                    && !t.eq_ignore_ascii_case("ON")
                {
                    if !out.iter().any(|x: &String| x.eq_ignore_ascii_case(t)) {
                        out.push(t.to_string());
                    }
                }
            }
        }
    }
    out
}

fn extract_select_columns(sql: &str) -> Vec<String> {
    let upper = sql.to_uppercase();
    let Some(sel) = upper.find("SELECT") else {
        return Vec::new();
    };
    let Some(from) = upper.find("FROM") else {
        return Vec::new();
    };
    if from <= sel {
        return Vec::new();
    }
    let raw = &sql[sel + 6..from];
    raw.split(',')
        .map(|c| {
            let c = c.trim();
            let c = c.split_whitespace().next().unwrap_or(c);
            c.trim_matches(|ch: char| ch == '(' || ch == ')')
                .to_string()
        })
        .filter(|c| !c.is_empty() && c != "*" && !c.contains('('))
        .collect()
}

/// 跨表搜索包含指定关键字的字段值，最多返回 500 条命中。
pub fn find_in_db(e: &dyn DbEngine, needle: &str) -> Vec<(String, String, String)> {
    let mut hits = Vec::new();
    if needle.trim().is_empty() {
        return hits;
    }
    let tables: Vec<String> = e
        .objects()
        .into_iter()
        .filter(|o| o.kind == ObjKind::Table)
        .map(|o| o.name)
        .collect();
    let esc = needle.replace('\'', "''");
    for t in tables {
        for c in e.columns(&t) {
            let sql = format!(
                "SELECT CAST({} AS TEXT) FROM {} WHERE CAST({} AS TEXT) LIKE '%{}%' LIMIT 20",
                quote_ident(&c.name),
                quote_ident(&t),
                quote_ident(&c.name),
                esc
            );
            let r = e.query(&sql);
            if r.error.is_none() {
                for row in r.rows {
                    if let Some(v) = row.into_iter().next().flatten() {
                        hits.push((t.clone(), c.name.clone(), v));
                    }
                }
            }
            if hits.len() >= 500 {
                return hits;
            }
        }
    }
    hits
}

fn json_val_to_string(v: &serde_json::Value) -> Option<String> {
    match v {
        serde_json::Value::Null => None,
        serde_json::Value::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    }
}

/// Import a JSON array of objects into a table atomically. Column set is derived
/// from the union of keys across all objects; missing keys become NULL.
pub fn import_json_text(e: &dyn DbEngine, table: &str, content: &str) -> Result<usize, String> {
    let arr: serde_json::Value =
        serde_json::from_str(content).map_err(|err| format!("JSON 解析失败: {err}"))?;
    let items = arr
        .as_array()
        .ok_or_else(|| "JSON 顶层需为对象数组".to_string())?;
    if items.is_empty() {
        return Ok(0);
    }
    let mut cols: Vec<String> = Vec::new();
    for item in items {
        if let Some(obj) = item.as_object() {
            for k in obj.keys() {
                if !cols.contains(k) {
                    cols.push(k.clone());
                }
            }
        }
    }
    if let Err(err) = e.begin_immediate() {
        return Err(format!("无法开始事务: {err}"));
    }
    let mut n = 0;
    for item in items {
        if let Some(obj) = item.as_object() {
            let vals: Vec<Option<String>> = cols
                .iter()
                .map(|c| obj.get(c).and_then(json_val_to_string))
                .collect();
            if let Err(err) = e.insert_row(table, &cols, &vals) {
                let _ = e.rollback();
                return Err(format!("JSON 第 {} 条导入失败: {err}", n + 1));
            }
            n += 1;
        }
    }
    if let Err(err) = e.commit() {
        let _ = e.rollback();
        return Err(format!("JSON 导入提交失败，已回滚: {err}"));
    }
    Ok(n)
}
