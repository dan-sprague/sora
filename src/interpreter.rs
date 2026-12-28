use crate::ast::Statement;
use crate::environment::Session;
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

fn interpret_typed(session: &mut Session, source: &str) -> Result<Option<Value>, SoraError> {
    let mut pos = 0;
    let tokens = tokenize(source)?;
    let stmt = parse_statement(&tokens, &mut pos)?;

    if pos != tokens.len() {
        return Err(SoraError::UnexpectedTrailingTokens);
    }

    match stmt {
        Statement::Let { name, value } => {
            let typed_expr = analyze_expr(session.semantic(), &value)?;
            let value = evaluate_typed(session.runtime(), &typed_expr)?;
            session.register_binding(name.0, typed_expr.ty, value);
            Ok(None)
        }

        Statement::Expression(expr) => {
            let typed_expr = analyze_expr(session.semantic(), &expr)?;
            let value = evaluate_typed(session.runtime(), &typed_expr)?;
            Ok(Some(value))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typed_integer_addition() {
        assert_eq!(
            interpret_typed(&mut Session::default(), "2 + 3"),
            Ok(Some(Value::I64(5)))
        );
    }

    #[test]
    fn test_typed_mixed_addition_promotes_to_float() {
        assert_eq!(
            interpret_typed(&mut Session::default(), "2 + 3.5"),
            Ok(Some(Value::F64(5.5)))
        );
    }

    #[test]
    fn test_typed_integer_division_returns_float() {
        assert_eq!(
            interpret_typed(&mut Session::default(), "5 / 2"),
            Ok(Some(Value::F64(2.5)))
        );
    }

    #[test]
    fn test_typed_nested_expression_promotes_integer_result() {
        assert_eq!(
            interpret_typed(&mut Session::default(), "(2 + 3) * 4.5"),
            Ok(Some(Value::F64(22.5)))
        );
    }

    #[test]
    fn test_typed_large_integer_addition_keeps_precision() {
        // 2^53 + 1 is not representable as an f64, so this fails if the
        // operands are ever routed through floating point.
        assert_eq!(
            interpret_typed(&mut Session::default(), "9007199254740993 + 1"),
            Ok(Some(Value::I64(9007199254740994)))
        );
    }

    #[test]
    fn test_typed_integer_addition_overflow() {
        assert_eq!(
            interpret_typed(&mut Session::default(), "9223372036854775807 + 1"),
            Err(SoraError::IntegerOverflow)
        );
    }

    #[test]
    fn test_typed_declaration_persists_and_keeps_type() {
        let mut session = Session::default();
        assert_eq!(interpret_typed(&mut session, "let n = 2 + 3"), Ok(None));
        assert_eq!(interpret_typed(&mut session, "let x = n * 1.5"), Ok(None));
        assert_eq!(interpret_typed(&mut session, "n"), Ok(Some(Value::I64(5))));
        assert_eq!(
            interpret_typed(&mut session, "x"),
            Ok(Some(Value::F64(7.5)))
        );
    }

    #[test]
    fn test_typed_rebinding_can_use_old_value_and_change_type() {
        let mut session = Session::default();
        interpret_typed(&mut session, "let x = 5").unwrap();
        assert_eq!(interpret_typed(&mut session, "let x = x / 2"), Ok(None));
        assert_eq!(
            interpret_typed(&mut session, "x"),
            Ok(Some(Value::F64(2.5)))
        );
    }

    #[test]
    fn test_typed_undefined_variable() {
        assert_eq!(
            interpret_typed(&mut Session::default(), "mass * 2"),
            Err(SoraError::UndefinedVariable("mass".to_string()))
        );
    }

    #[test]
    fn test_typed_failed_initializer_keeps_existing_binding() {
        let mut session = Session::default();
        interpret_typed(&mut session, "let x = 5").unwrap();
        assert_eq!(
            interpret_typed(&mut session, "let x = 9223372036854775807 + x"),
            Err(SoraError::IntegerOverflow)
        );
        assert_eq!(interpret_typed(&mut session, "x"), Ok(Some(Value::I64(5))));
    }
}
