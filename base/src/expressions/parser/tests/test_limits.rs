#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::HashMap;

use crate::expressions::parser::tests::utils::new_parser;
use crate::expressions::parser::Node;
use crate::expressions::types::CellReferenceRC;

/// Parses with room for a tree of 8,192 levels, which a test thread lacks.
fn parse_error(formula: String) -> Option<String> {
    std::thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(move || {
            let worksheets = vec!["Sheet1".to_string()];
            let mut parser = new_parser(worksheets, vec![], HashMap::new());
            let cell = CellReferenceRC {
                sheet: "Sheet1".to_string(),
                row: 1,
                column: 1,
            };
            match parser.parse(&formula, &cell) {
                Node::ParseErrorKind(error) => Some(error.message),
                _ => None,
            }
        })
        .unwrap()
        .join()
        .unwrap()
}

#[test]
fn a_formula_within_the_limits_is_read() {
    for formula in [
        format!("B1{}", "+B1".repeat(255)),
        format!("B1{}", "&B1".repeat(255)),
        format!("{}B1", "-".repeat(255)),
        format!("B1{}", "%".repeat(255)),
        format!("{}B1{}", "ABS(".repeat(64), ")".repeat(64)),
        format!("{}B1{}", "(".repeat(120), ")".repeat(120)),
        // Many operators, in a tree that is not tall
        format!("SUM({}B1*2)", "B1*2,".repeat(2000)),
        format!("B1{}", "+(B1*2-B1/3)".repeat(250)),
    ] {
        assert_eq!(parse_error(formula), None);
    }
}

#[test]
fn a_formula_with_more_operators_in_a_row_than_the_limit_is_an_error() {
    for formula in [
        format!("B1{}", "+B1".repeat(9000)),
        format!("B1{}", "&B1".repeat(9000)),
        format!("B1{}", "*B1".repeat(9000)),
        format!("B1{}", "^B1".repeat(9000)),
        format!("B1{}", "=B1".repeat(9000)),
        format!("{}B1", "-".repeat(50000)),
        format!("B1{}", "%".repeat(9000)),
        format!("B1{}", " B1".repeat(9000)),
        format!("B1{}", "+B1".repeat(256)),
        // Brackets and operators add up
        format!(
            "{}B1{}{}",
            "(".repeat(100),
            "+B1".repeat(200),
            ")".repeat(100)
        ),
    ] {
        assert_eq!(
            parse_error(formula).as_deref(),
            Some("The formula has too many operators in a row")
        );
    }
}

#[test]
fn a_formula_nested_deeper_than_the_limit_is_an_error() {
    for formula in [
        format!("{}B1{}", "(".repeat(5000), ")".repeat(5000)),
        format!("{}B1{}", "ABS(".repeat(2000), ")".repeat(2000)),
        format!("{}B1{}", "SUM(1,".repeat(2000), ")".repeat(2000)),
    ] {
        assert_eq!(
            parse_error(formula).as_deref(),
            Some("The formula is nested too deep")
        );
    }
}
