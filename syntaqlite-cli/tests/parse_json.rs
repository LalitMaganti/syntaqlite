// Copyright 2025 The syntaqlite Authors. All rights reserved.
// Licensed under the Apache License, Version 2.0.

//! Regression tests for JSON output from `syntaqlite parse`.
#![cfg(feature = "bundled-sqlite-dialect")]

use std::process::Command;

use serde_json::Value;

fn parse_json(sql: &str) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_syntaqlite"))
        .args(["parse", "--no-config", "-e", sql, "--output", "json"])
        .output()
        .expect("run syntaqlite parse");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("valid JSON")
}

#[test]
fn quoted_identifiers_serialize_as_decoded_names() {
    for (sql, name) in [
        (r#"SELECT "a""b";"#, r#"a"b"#),
        ("SELECT `a``b`;", "a`b"),
        (r#"SELECT [a""b];"#, r#"a""b"#),
        ("SELECT plain;", "plain"),
    ] {
        let ast = parse_json(sql);
        let expr = &ast[0]["columns"]["children"][0]["expr"];
        assert_eq!(expr["type"], "ColumnRef", "{sql}");
        assert_eq!(expr["column"], name, "{sql}");
    }

    let ast = parse_json("SELECT * FROM 'a''b';");
    assert_eq!(ast[0]["from_clause"]["table_name"], "a'b");
}

#[test]
fn literals_keep_authored_text_and_empty_spans_stay_null() {
    let ast = parse_json(r#"SELECT 'a''b', "";"#);
    let columns = &ast[0]["columns"]["children"];

    let literal = &columns[0]["expr"];
    assert_eq!(literal["type"], "Literal");
    assert_eq!(literal["source"], "'a''b'");

    let identifier = &columns[1]["expr"];
    assert_eq!(identifier["type"], "ColumnRef");
    assert_eq!(identifier.get("column"), Some(&Value::Null));
    assert_eq!(identifier.get("table"), Some(&Value::Null));
}
