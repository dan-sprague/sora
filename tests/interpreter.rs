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
        Err(SoraError::UndefinedVariable("mass".to_string()))
    );
}

// Syntax error tests

#[test]
fn test_missing_operand() {
    assert_eq!(
        interpret_expression("2 +"),
        Err(SoraError::ExpectedExpression)
    );
}

#[test]
fn test_missing_rightparen() {
    assert_eq!(
        interpret_expression("(2 + 3"),
        Err(SoraError::ExpectedClosingParenthesis)
    );
}

#[test]
fn test_front_rightparen() {
    assert_eq!(
        interpret_expression(")2 + 3"),
        Err(SoraError::ExpectedExpression)
    );
}

#[test]
fn test_dangling_rightparen() {
    assert_eq!(
        interpret_expression("2 + 3)"),
        Err(SoraError::UnexpectedTrailingTokens)
    );
}

#[test]
fn test_trailing_tokens() {
    assert_eq!(
        interpret_expression("2 + 3 4"),
        Err(SoraError::UnexpectedTrailingTokens)
    );
}

#[test]
fn test_empty_input() {
    assert_eq!(interpret_expression(""), Err(SoraError::ExpectedExpression));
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
        Err(SoraError::UnexpectedTrailingTokens)
    );
    assert_eq!(interpret(&mut session, "mass"), Ok(Some(Value::I64(5))));
}

#[test]
fn test_failed_initializer_does_not_modify_environment() {
    let mut session = Session::default();
    interpret(&mut session, "let mass = 5").unwrap();
    assert_eq!(
        interpret(&mut session, "let mass = unknown * 2"),
        Err(SoraError::UndefinedVariable("unknown".to_string()))
    );
    assert_eq!(interpret(&mut session, "mass"), Ok(Some(Value::I64(5))));
}
