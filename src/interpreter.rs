use crate::ast::Statement;
use crate::err::SoraError;
use crate::evaluator::{evaluate_typed, execute};
use crate::lexer::tokenize;
use crate::parser::parse_statement;
use crate::semantic::analyze_expr;
use crate::value::Value;
use std::collections::HashMap;

pub fn interpret(env: &mut HashMap<String, f64>, source: &str) -> Result<Option<f64>, SoraError> {
    let mut pos = 0;
    let tokens = tokenize(source)?;
    let stmt = parse_statement(&tokens, &mut pos)?;

    if pos != tokens.len() {
        return Err(SoraError::UnexpectedTrailingTokens);
    }

    Ok(execute(env, &stmt)?)
}

fn interpret_typed(source: &str) -> Result<Value, SoraError> {
    let mut pos = 0;
    let tokens = tokenize(source)?;
    let stmt = parse_statement(&tokens, &mut pos)?;

    if pos != tokens.len() {
        return Err(SoraError::UnexpectedTrailingTokens);
    }

    match stmt {
        Statement::Let { .. } => todo!(),
        Statement::Expression(expr) => {
            let typed_expr = analyze_expr(&expr)?;
            evaluate_typed(&typed_expr)
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typed_integer_addition() {
        assert_eq!(
            interpret_typed("2 + 3"),
            Ok(Value::I64(5))
        );
    }

    #[test]
    fn test_typed_mixed_addition_promotes_to_float() {
        assert_eq!(
            interpret_typed("2 + 3.5"),
            Ok(Value::F64(5.5))
        );
    }

    #[test]
    fn test_typed_integer_division_returns_float() {
        assert_eq!(
            interpret_typed("5 / 2"),
            Ok(Value::F64(2.5))
        );
    }

    #[test]
    fn test_typed_nested_expression_promotes_integer_result() {
        assert_eq!(
            interpret_typed("(2 + 3) * 4.5"),
            Ok(Value::F64(22.5))
        );
    }

    #[test]
    fn test_typed_large_integer_addition_keeps_precision() {
        // 2^53 + 1 is not representable as an f64, so this fails if the
        // operands are ever routed through floating point.
        assert_eq!(
            interpret_typed("9007199254740993 + 1"),
            Ok(Value::I64(9007199254740994))
        );
    }

    #[test]
    fn test_typed_integer_addition_overflow() {
        assert_eq!(
            interpret_typed("9223372036854775807 + 1"),
            Err(SoraError::IntegerOverflow)
        );
    }
}
