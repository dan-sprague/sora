use sora::interpret;
use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn interpret_expression(source: &str) -> f64 {
    interpret(&mut HashMap::new(), source).expect("Expected a numerical result")
}

// Interpreter tests

#[test]
fn test_precedence() {
    assert_eq!(interpret_expression("2 + 3 * 4"), 14.0);
}

#[test]
fn test_associativity() {
    assert_eq!(interpret_expression("8 / 4 / 2"), 1.0);
    assert_eq!(interpret_expression("8 - 3 - 2"), 3.0);
}

#[test]
fn test_parentheses() {
    assert_eq!(interpret_expression("(2 + 3) * 4"), 20.0);
    assert_eq!(interpret_expression("2 * (3 + 4)"), 14.0);
}

#[test]
fn test_nested_parentheses() {
    assert_eq!(interpret_expression("2 * (3 + (4 * 5))"), 46.0);
    assert_eq!(interpret_expression("((2 + 3) * (4 - 1))"), 15.0);
    assert_eq!(interpret_expression("(((2)))"), 2.0);
}

// Variable tests

#[test]
fn test_variable_expression() {
    let mut env = HashMap::new();
    env.insert("mass".to_string(), 5.0);
    env.insert("velocity".to_string(), 10.0);

    assert_eq!(interpret(&mut env, "mass * velocity + 2"), Some(52.0));
}

#[test]
#[should_panic(expected = "Undefined variable: mass")]
fn test_undefined_variable() {
    interpret(&mut HashMap::new(), "mass * 2");
}

// Syntax error tests

#[test]
#[should_panic(expected = "Expected a primary expression")]
fn test_missing_operand() {
    interpret_expression("2 +");
}

#[test]
#[should_panic(expected = "Expected closing parenthesis")]
fn test_missing_rightparen() {
    interpret_expression("(2 + 3");
}

#[test]
#[should_panic(expected = "Expected a primary expression")]
fn test_front_rightparen() {
    interpret_expression(")2 + 3");
}

#[test]
#[should_panic(expected = "Invalid expression.")]
fn test_dangling_rightparen() {
    interpret_expression("2 + 3)");
}

#[test]
#[should_panic(expected = "Invalid expression.")]
fn test_trailing_tokens() {
    interpret_expression("2 + 3 4");
}

#[test]
#[should_panic(expected = "Expected a primary expression")]
fn test_empty_input() {
    interpret_expression("");
}

// Statement execution tests

#[test]
fn test_declaration_stores_evaluated_value() {
    let mut env = HashMap::new();
    assert_eq!(interpret(&mut env, "let mass = 2 + 3 * 4"), None);
    assert_eq!(env.get("mass"), Some(&14.0));
}

#[test]
fn test_persistent_environment() {
    let mut env = HashMap::new();
    assert_eq!(interpret(&mut env, "let mass = 5.0"), None);
    assert_eq!(interpret(&mut env, "let velocity = 10.0"), None);
    assert_eq!(interpret(&mut env, "mass * velocity"), Some(50.0));
}

#[test]
fn test_dependent_declaration() {
    let mut env = HashMap::new();
    interpret(&mut env, "let mass = 5");
    interpret(&mut env, "let velocity = 10");
    assert_eq!(interpret(&mut env, "let momentum = mass * velocity"), None);
    assert_eq!(interpret(&mut env, "momentum / 2"), Some(25.0));
}

#[test]
fn test_invalid_declaration_does_not_modify_environment() {
    let mut env = HashMap::new();
    interpret(&mut env, "let mass = 5");
    let before = env.clone();
    let result = catch_unwind(AssertUnwindSafe(|| {
        interpret(&mut env, "let mass = 10 20")
    }));
    assert!(result.is_err());
    assert_eq!(env, before);
}

#[test]
fn test_failed_initializer_does_not_modify_environment() {
    let mut env = HashMap::new();
    interpret(&mut env, "let mass = 5");
    let before = env.clone();
    let result = catch_unwind(AssertUnwindSafe(|| {
        interpret(&mut env, "let mass = unknown * 2")
    }));
    assert!(result.is_err());
    assert_eq!(env, before);
}
