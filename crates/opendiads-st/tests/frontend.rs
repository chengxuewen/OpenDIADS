//! The P1-4 acceptance: a valid file parses to an AST, a malformed one yields a
//! `line:column` diagnostic. Every row of `docs/contracts/st-subset-v1.md` §5 is asserted.
//!
//! Sabotage that reddens this: change a terminator keyword, or remove a diagnostic path.

use opendiads_st::{parse_source, Designator, Expr, Stmt};

#[test]
fn the_g001_source_parses_to_the_expected_ast() {
    let src = "i := 5; while i <> 0 do i := i - 1; end_while; S[0] := i;";
    let prog = parse_source(src).expect("g001 source must parse");

    assert_eq!(prog.statements.len(), 3, "assignment, while, assignment");

    match &prog.statements[0] {
        Stmt::Assign { target, value } => {
            assert_eq!(target, &Designator::Var("i".into()));
            assert_eq!(value, &Expr::Int(5));
        }
        other => panic!("statement 0 should be an assignment, got {other:?}"),
    }

    match &prog.statements[1] {
        Stmt::While { cond, body } => {
            // `i <> 0` -> Cmp(Ne, Ref(i), Int(0))
            assert_eq!(
                cond,
                &Expr::Cmp(opendiads_st::CmpOp::Ne,
                           Box::new(Expr::Ref(Designator::Var("i".into()))),
                           Box::new(Expr::Int(0)))
            );
            assert_eq!(body.len(), 1, "one statement in the loop");
        }
        other => panic!("statement 1 should be a while, got {other:?}"),
    }

    match &prog.statements[2] {
        Stmt::Assign { target, .. } => {
            assert_eq!(target, &Designator::Signal(0));
        }
        other => panic!("statement 2 should be a signal write, got {other:?}"),
    }
}

#[test]
fn arithmetic_precedence_is_respected() {
    // 1 + 2 * 3 -> Add(1, Mul(2, 3))
    let prog = parse_source("x := 1 + 2 * 3;").expect("parses");
    match &prog.statements[0] {
        Stmt::Assign { value, .. } => match value {
            Expr::Bin(opendiads_st::BinOp::Add, l, r) => {
                assert_eq!(**l, Expr::Int(1));
                assert!(matches!(**r, Expr::Bin(opendiads_st::BinOp::Mul, _, _)));
            }
            other => panic!("expected Add at the top, got {other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn parentheses_override_precedence() {
    let prog = parse_source("x := (1 + 2) * 3;").expect("parses");
    match &prog.statements[0] {
        Stmt::Assign { value, .. } => {
            assert!(matches!(value, Expr::Bin(opendiads_st::BinOp::Mul, _, _)));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn negative_literals_are_folded() {
    let prog = parse_source("x := -5;").expect("parses");
    match &prog.statements[0] {
        Stmt::Assign { value, .. } => assert_eq!(value, &Expr::Int(-5)),
        other => panic!("{other:?}"),
    }
}

#[test]
fn comments_are_ignored() {
    let src = "(* leading *) x := 1; // trailing\n y := 2;";
    let prog = parse_source(src).expect("parses");
    assert_eq!(prog.statements.len(), 2);
}

#[test]
fn if_else_parses_both_branches() {
    let src = "if x = 0 then y := 1; else y := 2; end_if;";
    let prog = parse_source(src).expect("parses");
    match &prog.statements[0] {
        Stmt::If { then_body, else_body, .. } => {
            assert_eq!(then_body.len(), 1);
            assert_eq!(else_body.len(), 1);
        }
        other => panic!("{other:?}"),
    }
}

fn expect_diag(src: &str) -> String {
    let errs = parse_source(src).expect_err("must be rejected");
    assert!(!errs.is_empty(), "at least one diagnostic");
    let d = &errs[0];
    assert!(d.line >= 1, "diagnostics carry a line");
    assert!(d.col >= 1, "diagnostics carry a column");
    d.to_string()
}

#[test]
fn ordering_comparison_is_rejected_with_the_v2_reason() {
    let msg = expect_diag("while i > 0 do i := i - 1; end_while;");
    assert!(msg.contains("need v2"), "order comparison must name v2: {msg}");
    assert!(msg.contains("1:"), "carries line:column: {msg}");
}

#[test]
fn each_diagnostic_row_fires() {
    // §5 table, one case per row.
    let cases: [(&str, &str); 8] = [
        ("x := ;", "expected an expression"),
        ("x := 1", "expected ';'"),
        ("end_if;", "expected a statement"),
        ("x := 1 + ;", "expected an expression"),
        ("S[300] := 1;", "outside 0..255"),
        ("x[0] := 1;", "only S[i] may be indexed"),
        ("if x = 0 then x := 1; ", "unexpected end of input"),
        ("x := (1 + 2;", "expected ')'"),
    ];
    for (src, needle) in cases {
        let msg = expect_diag(src);
        assert!(msg.contains(needle), "for {src:?} expected {needle:?}, got {msg:?}");
    }
}

#[test]
fn a_parseable_file_yields_no_diagnostics() {
    // The complement of the test above: valid input must produce an empty error list.
    let prog = parse_source("x := 0; while x <> 5 do x := x + 1; end_while; S[1] := x;");
    assert!(prog.is_ok());
}

#[test]
fn deep_nesting_does_not_overflow_a_reasonable_stack() {
    // 24 nested parens: the parser is recursive, so this states a real bound rather than
    // an unbounded claim.
    let src = format!("x := {}1{};", "(".repeat(24), ")".repeat(24));
    assert!(parse_source(&src).is_ok());
}