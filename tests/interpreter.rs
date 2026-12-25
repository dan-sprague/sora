use sora::{interpret, SoraError};
use std::collections::HashMap;

fn interpret_expression(source: &str) -> Result<Option<f64>, SoraError> {
    interpret(&mut HashMap::new(), source)
}

// Interpreter tests

#[test]
fn test_precedence() {
    assert_eq!(interpret_expression("2 + 3 * 4"), Ok(Some(14.0)));
}

#[test]
fn test_associativity() {
    assert_eq!(interpret_expression("8 / 4 / 2"), Ok(Some(1.0)));
    assert_eq!(interpret_expression("8 - 3 - 2"), Ok(Some(3.0)));
}

#[test]
fn test_parentheses() {
    assert_eq!(interpret_expression("(2 + 3) * 4"), Ok(Some(20.0)));
    assert_eq!(interpret_expression("2 * (3 + 4)"), Ok(Some(14.0)));
}

#[test]
fn test_nested_parentheses() {
    assert_eq!(interpret_expression("2 * (3 + (4 * 5))"), Ok(Some(46.0)));
    assert_eq!(interpret_expression("((2 + 3) * (4 - 1))"), Ok(Some(15.0)));
    assert_eq!(interpret_expression("(((2)))"), Ok(Some(2.0)));
}

// Variable tests

#[test]
fn test_variable_expression() {
    let mut env = HashMap::new();
    env.insert("mass".to_string(), 5.0);
    env.insert("velocity".to_string(), 10.0);

    assert_eq!(interpret(&mut env, "mass * velocity + 2"), Ok(Some(52.0)));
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
    let mut env = HashMap::new();
    assert_eq!(interpret(&mut env, "let mass = 2 + 3 * 4"), Ok(None));
    assert_eq!(env.get("mass"), Some(&14.0));
}

#[test]
fn test_persistent_environment() {
    let mut env = HashMap::new();
    assert_eq!(interpret(&mut env, "let mass = 5.0"), Ok(None));
    assert_eq!(interpret(&mut env, "let velocity = 10.0"), Ok(None));
    assert_eq!(interpret(&mut env, "mass * velocity"), Ok(Some(50.0)));
}

#[test]
fn test_dependent_declaration() {
    let mut env = HashMap::new();
    interpret(&mut env, "let mass = 5").unwrap();
    interpret(&mut env, "let velocity = 10").unwrap();
    assert_eq!(
        interpret(&mut env, "let momentum = mass * velocity"),
        Ok(None)
    );
    assert_eq!(interpret(&mut env, "momentum / 2"), Ok(Some(25.0)));
}

#[test]
fn test_invalid_declaration_does_not_modify_environment() {
    let mut env = HashMap::new();
    interpret(&mut env, "let mass = 5").unwrap();
    let before = env.clone();
    assert_eq!(
        interpret(&mut env, "let mass = 10 20"),
        Err(SoraError::UnexpectedTrailingTokens)
    );
    assert_eq!(env, before);
}

#[test]
fn test_failed_initializer_does_not_modify_environment() {
    let mut env = HashMap::new();
    interpret(&mut env, "let mass = 5").unwrap();
    let before = env.clone();
    assert_eq!(
        interpret(&mut env, "let mass = unknown * 2"),
        Err(SoraError::UndefinedVariable("unknown".to_string()))
    );
    assert_eq!(env, before);
}
