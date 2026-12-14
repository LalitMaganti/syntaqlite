// Copyright 2025 The syntaqlite Authors. All rights reserved.
// Licensed under the Apache License, Version 2.0.

//! JSON serialization of macro-expanded AST spans.
#![cfg(all(feature = "sqlite", feature = "serde-json"))]

use serde_json::Value;
use syntaqlite_syntax::{MacroArg, MacroLookup, MacroOutput, Parser, ParserConfig};

struct IdentifierMacros;

impl MacroLookup for IdentifierMacros {
    fn lookup(&mut self, name: &str, _args: &[MacroArg<'_>], out: &mut MacroOutput) -> bool {
        let body = match name {
            "quoted" => r#""a""b""#,
            "bare" => "unquoted",
            "empty" => r#""""#,
            _ => return false,
        };
        out.write(body);
        true
    }
}

#[test]
fn quoted_macro_spans_use_the_expanded_identifier() {
    let mut parser = Parser::with_config(&ParserConfig::default().with_macro_fallback(true));
    parser.set_macro_lookup(Some(Box::new(IdentifierMacros)));
    let mut session = parser.parse(r#"SELECT quoted!("ignored""text"), bare!(), empty!();"#);
    let stmt = session
        .next()
        .transpose()
        .expect("parse macro invocations")
        .expect("one statement")
        .erase();
    let ast = serde_json::to_value(stmt.root_node()).expect("serialize AST");
    let columns = &ast["columns"]["children"];

    assert_eq!(columns[0]["expr"]["column"], r#"a"b"#);
    assert_eq!(columns[1]["expr"]["column"], "bare!()");
    assert_eq!(columns[2]["expr"].get("column"), Some(&Value::Null));
}
