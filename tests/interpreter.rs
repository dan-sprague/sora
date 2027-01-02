use sora::{interpret, Session, SoraError, Value};

fn interpret_expression(source: &str) -> Result<Option<Value>, SoraError> {
    interpret(&mut Session::default(), source)
}

// Interpreter tests

#[test]
fn test_precedence() {
    assert_eq!(interpret_expression("2 + 3 * 4"), Ok(Some(Value::I64(14))));
}

#[test]
fn test_associativity() {
    assert_eq!(interpret_expression("8 / 4 / 2"), Ok(Some(Value::F64(1.0))));
    assert_eq!(interpret_expression("8 - 3 - 2"), Ok(Some(Value::I64(3))));
}

#[test]
fn test_parentheses() {
    assert_eq!(
        interpret_expression("(2 + 3) * 4"),
        Ok(Some(Value::I64(20)))
    );
    assert_eq!(
        interpret_expression("2 * (3 + 4)"),
        Ok(Some(Value::I64(14)))
    );
}

#[test]
fn test_nested_parentheses() {
    assert_eq!(
        interpret_expression("2 * (3 + (4 * 5))"),
        Ok(Some(Value::I64(46)))
    );
    assert_eq!(
        interpret_expression("((2 + 3) * (4 - 1))"),
        Ok(Some(Value::I64(15)))
    );
    assert_eq!(interpret_expression("(((2)))"), Ok(Some(Value::I64(2))));
}

// Variable tests

#[test]
fn test_variable_expression() {
    let mut session = Session::default();
    interpret(&mut session, "let mass = 5.0").unwrap();
    interpret(&mut session, "let velocity = 10.0").unwrap();

    assert_eq!(
        interpret(&mut session, "mass * velocity + 2"),
        Ok(Some(Value::F64(52.0)))
    );
}

#[test]
fn test_undefined_variable() {
    assert_eq!(
        interpret_expression("mass * 2"),
        Err(SoraError::UndefinedVariable {
            name: "mass".to_string(),
            similar: None
        })
    );
}

// Syntax error tests

#[test]
fn test_missing_operand() {
    assert_eq!(
        interpret_expression("2 +"),
        Err(SoraError::ExpectedExpression {
            after: Some("+".to_string()),
            found: None
        })
    );
}

#[test]
fn test_missing_rightparen() {
    assert_eq!(
        interpret_expression("(2 + 3"),
        Err(SoraError::ExpectedClosingParenthesis { found: None })
    );
}

#[test]
fn test_front_rightparen() {
    assert_eq!(
        interpret_expression(")2 + 3"),
        Err(SoraError::ExpectedExpression {
            after: None,
            found: Some(")".to_string())
        })
    );
}

#[test]
fn test_dangling_rightparen() {
    assert_eq!(
        interpret_expression("2 + 3)"),
        Err(SoraError::UnexpectedTrailingTokens {
            after: "3".to_string(),
            found: ")".to_string()
        })
    );
}

#[test]
fn test_trailing_tokens() {
    assert_eq!(
        interpret_expression("2 + 3 4"),
        Err(SoraError::UnexpectedTrailingTokens {
            after: "3".to_string(),
            found: "4".to_string()
        })
    );
}

#[test]
fn test_empty_input() {
    assert_eq!(
        interpret_expression(""),
        Err(SoraError::ExpectedExpression {
            after: None,
            found: None
        })
    );
}

// Statement execution tests

#[test]
fn test_declaration_stores_evaluated_value() {
    let mut session = Session::default();
    assert_eq!(interpret(&mut session, "let mass = 2 + 3 * 4"), Ok(None));
    assert_eq!(interpret(&mut session, "mass"), Ok(Some(Value::I64(14))));
}

#[test]
fn test_persistent_environment() {
    let mut session = Session::default();
    assert_eq!(interpret(&mut session, "let mass = 5.0"), Ok(None));
    assert_eq!(interpret(&mut session, "let velocity = 10.0"), Ok(None));
    assert_eq!(
        interpret(&mut session, "mass * velocity"),
        Ok(Some(Value::F64(50.0)))
    );
}

#[test]
fn test_dependent_declaration() {
    let mut session = Session::default();
    interpret(&mut session, "let mass = 5").unwrap();
    interpret(&mut session, "let velocity = 10").unwrap();
    assert_eq!(
        interpret(&mut session, "let momentum = mass * velocity"),
        Ok(None)
    );
    assert_eq!(
        interpret(&mut session, "momentum / 2"),
        Ok(Some(Value::F64(25.0)))
    );
}

#[test]
fn test_invalid_declaration_does_not_modify_environment() {
    let mut session = Session::default();
    interpret(&mut session, "let mass = 5").unwrap();
    assert_eq!(
        interpret(&mut session, "let mass = 10 20"),
        Err(SoraError::UnexpectedTrailingTokens {
            after: "10".to_string(),
            found: "20".to_string()
        })
    );
    assert_eq!(interpret(&mut session, "mass"), Ok(Some(Value::I64(5))));
}

#[test]
fn test_failed_initializer_does_not_modify_environment() {
    let mut session = Session::default();
    interpret(&mut session, "let mass = 5").unwrap();
    assert_eq!(
        interpret(&mut session, "let mass = unknown * 2"),
        Err(SoraError::UndefinedVariable {
            name: "unknown".to_string(),
            similar: None
        })
    );
    assert_eq!(interpret(&mut session, "mass"), Ok(Some(Value::I64(5))));
}

// Error message tests

#[test]
fn test_error_messages() {
    let mut session = Session::default();
    interpret(&mut session, "let mass = 5").unwrap();
    interpret(&mut session, "let debt = 0 - 5").unwrap();

    for (source, message, help) in [
        ("2 @ 3", "unexpected character `@`", None),
        ("2 ^ 3", "unexpected character `^`", Some("exponentiation is not supported yet; use repeated multiplication, e.g. `x * x`")),
        (".5", "`.5` is not a valid number", Some("add a digit before the decimal point: `0.5`")),
        ("5.", "`5.` is not a valid number", Some("add a digit after the decimal point: `5.0`")),
        ("1.2.3", "`1.2.3` is not a valid number", Some("a number can contain only one decimal point")),
        ("9223372036854775808", "integer `9223372036854775808` is too large for i64", Some("the largest i64 is 9223372036854775807; write `9223372036854775808.0` to use an approximate f64 instead")),
        ("let 5 = 2", "expected a variable name after `let`, but found `5`", Some("names must start with a letter or `_`")),
        ("let let = 2", "expected a variable name after `let`, but found `let`", Some("`let` is a keyword and cannot be used as a name")),
        ("let v 5", "expected `=` after `let v`, but found `5`", Some("declare a variable with `let v = value`")),
        ("(2 + 3", "an opening `(` is never closed", Some("add the missing `)`")),
        ("(2 3)", "expected an operator or `)`, but found `3`", None),
        ("", "expected an expression, but the input is empty", Some("enter an expression such as `2 + 3`, or `let x = 5`")),
        ("2 +", "expected an expression after `+`, but the input ended", None),
        ("-2", "expected an expression, but found `-`", Some("negative numbers are not supported yet; write `(0 - 2)` instead of `-2`")),
        ("mass == 5", "expected an expression after `=`, but found `=`", Some("comparison with `==` is not supported yet")),
        ("2 + 3)", "unexpected `)` after `3`", Some("this `)` has no matching `(`")),
        ("2mass", "unexpected `mass` after `2`", Some("multiplication must be explicit: put `*` between `2` and `mass`")),
        ("mass + 1 = 2", "unexpected `=` after `1`", Some("only a variable name can be assigned to, e.g. `x = 5`")),
        ("mas * 2", "variable `mas` is not defined", Some("did you mean `mass`?")),
        ("Mass = 2", "cannot assign to `Mass` because it is not defined", Some("did you mean `mass`?")),
        ("velocity", "variable `velocity` is not defined", Some("define it first with `let velocity = value`")),
        ("v = 2", "cannot assign to `v` because it is not defined", Some("use `let v = value` to create a new variable")),
        ("mass = 2.5", "cannot assign a value of type f64 to `mass`, which has type i64", Some("define `mass` as f64 first with `let mass = 5.0`, or use `let mass = value` to create a new `mass`")),
        ("debt = 2.5", "cannot assign a value of type f64 to `debt`, which has type i64", Some("a variable keeps its type; use `let debt = value` to create a new `debt` of type f64")),
        ("9223372036854775807 + mass", "integer overflow: the result of `9223372036854775807 + 5` does not fit in i64", Some("make one operand a decimal, e.g. `2.0` instead of `2`, to calculate with approximate f64 values")),
    ] {
        let expected = match help {
            Some(help) => format!("{message}\n  help: {help}"),
            None => message.to_string(),
        };
        let error = interpret(&mut session, source).unwrap_err();
        assert_eq!(error.to_string(), expected, "source: {source}");
    }
}
