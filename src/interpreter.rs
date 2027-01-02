use crate::ast::Expr;
use crate::ast::Statement;
use crate::environment::Session;
use crate::err::SoraError;
use crate::evaluator::evaluate_typed;
use crate::lexer::tokenize;
use crate::parser::parse_statement;
use crate::semantic::{analyze_expr, convert};
use crate::token::Identifier;
use crate::value::Value;

fn execute_assignment(
    session: &mut Session,
    name: Identifier,
    value: Expr,
) -> Result<Option<Value>, SoraError> {
    let bid = session.semantic().resolve_name(&name.0).ok_or_else(|| {
        SoraError::AssignmentToUndefined {
            name: name.0.clone(),
            similar: session.semantic().similar_name(&name.0),
        }
    })?;
    let target_ty = session
        .semantic()
        .get_type(bid)
        .expect("Compiler error: unable to access type.");

    let typed_expr = analyze_expr(session.semantic(), &value)?;

    let current = session
        .runtime()
        .get_value(bid)
        .expect("Compiler error: unable to access value.");

    let converted_expr = convert(typed_expr, target_ty).map_err(|error| match error {
        SoraError::InvalidConversion { from, to } => SoraError::AssignmentTypeMismatch {
            name: name.0,
            declared: to,
            found: from,
            current,
        },
        other => other,
    })?;

    let value = evaluate_typed(session.runtime(), &converted_expr)?;

    session.update_binding(bid, &value);
    Ok(None)
}

pub fn interpret(session: &mut Session, source: &str) -> Result<Option<Value>, SoraError> {
    let mut pos = 0;
    let tokens = tokenize(source)?;
    let stmt = parse_statement(&tokens, &mut pos)?;

    if pos != tokens.len() {
        // A parsed statement has consumed at least one token.
        return Err(SoraError::UnexpectedTrailingTokens {
            after: tokens[pos - 1].to_string(),
            found: tokens[pos].to_string(),
        });
    }

    match stmt {
        Statement::Let { name, value } => {
            let typed_expr = analyze_expr(session.semantic(), &value)?;
            let value = evaluate_typed(session.runtime(), &typed_expr)?;
            session.register_binding(name.0, typed_expr.ty, value);
            Ok(None)
        }

        Statement::Assignment { name, value } => execute_assignment(session, name, value),
        Statement::Expression(expr) => {
            let typed_expr = analyze_expr(session.semantic(), &expr)?;
            let value = evaluate_typed(session.runtime(), &typed_expr)?;
            Ok(Some(value))
        }
        Statement::CompoundAssignment { name, op, value } => {
            let expr = Expr::Binary {
                op,
                left: Box::new(Expr::Variable(name.clone())),
                right: Box::new(value),
            };
            execute_assignment(session, name, expr)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Type;

    fn undefined(name: &str) -> SoraError {
        SoraError::UndefinedVariable {
            name: name.to_string(),
            similar: None,
        }
    }

    fn overflow(left: i64, right: i64) -> SoraError {
        SoraError::IntegerOverflow {
            op: "+",
            left,
            right,
        }
    }

    #[test]
    fn test_typed_integer_addition() {
        assert_eq!(
            interpret(&mut Session::default(), "2 + 3"),
            Ok(Some(Value::I64(5)))
        );
    }

    #[test]
    fn test_typed_mixed_addition_promotes_to_float() {
        assert_eq!(
            interpret(&mut Session::default(), "2 + 3.5"),
            Ok(Some(Value::F64(5.5)))
        );
    }

    #[test]
    fn test_typed_integer_division_returns_float() {
        assert_eq!(
            interpret(&mut Session::default(), "5 / 2"),
            Ok(Some(Value::F64(2.5)))
        );
    }

    #[test]
    fn test_typed_nested_expression_promotes_integer_result() {
        assert_eq!(
            interpret(&mut Session::default(), "(2 + 3) * 4.5"),
            Ok(Some(Value::F64(22.5)))
        );
    }

    #[test]
    fn test_typed_large_integer_addition_keeps_precision() {
        // 2^53 + 1 is not representable as an f64, so this fails if the
        // operands are ever routed through floating point.
        assert_eq!(
            interpret(&mut Session::default(), "9007199254740993 + 1"),
            Ok(Some(Value::I64(9007199254740994)))
        );
    }

    #[test]
    fn test_typed_integer_addition_overflow() {
        assert_eq!(
            interpret(&mut Session::default(), "9223372036854775807 + 1"),
            Err(overflow(i64::MAX, 1))
        );
    }

    #[test]
    fn test_typed_declaration_persists_and_keeps_type() {
        let mut session = Session::default();
        assert_eq!(interpret(&mut session, "let n = 2 + 3"), Ok(None));
        assert_eq!(interpret(&mut session, "let x = n * 1.5"), Ok(None));
        assert_eq!(interpret(&mut session, "n"), Ok(Some(Value::I64(5))));
        assert_eq!(interpret(&mut session, "x"), Ok(Some(Value::F64(7.5))));
    }

    #[test]
    fn test_typed_rebinding_can_use_old_value_and_change_type() {
        let mut session = Session::default();
        interpret(&mut session, "let x = 5").unwrap();
        assert_eq!(interpret(&mut session, "let x = x / 2"), Ok(None));
        assert_eq!(interpret(&mut session, "x"), Ok(Some(Value::F64(2.5))));
    }

    #[test]
    fn test_typed_undefined_variable() {
        assert_eq!(
            interpret(&mut Session::default(), "mass * 2"),
            Err(undefined("mass"))
        );
    }

    #[test]
    fn test_typed_failed_initializer_keeps_existing_binding() {
        let mut session = Session::default();
        interpret(&mut session, "let x = 5").unwrap();
        assert_eq!(
            interpret(&mut session, "let x = 9223372036854775807 + x"),
            Err(overflow(i64::MAX, 5))
        );
        assert_eq!(interpret(&mut session, "x"), Ok(Some(Value::I64(5))));
    }

    #[test]
    fn test_assignment_updates_value() {
        let mut session = Session::default();
        interpret(&mut session, "let x = 5").unwrap();
        assert_eq!(interpret(&mut session, "x = x + 2"), Ok(None));
        assert_eq!(interpret(&mut session, "x"), Ok(Some(Value::I64(7))));
    }

    #[test]
    fn test_assignment_promotes_integer_to_float() {
        let mut session = Session::default();
        interpret(&mut session, "let x = 1.5").unwrap();
        assert_eq!(interpret(&mut session, "x = 2"), Ok(None));
        assert_eq!(interpret(&mut session, "x"), Ok(Some(Value::F64(2.0))));
    }

    #[test]
    fn test_assignment_rejects_float_to_integer() {
        let mut session = Session::default();
        interpret(&mut session, "let x = 5").unwrap();
        // The type decides, not the value: 4 / 2 is a whole number but an f64.
        for source in ["x = 2.5", "x = 4 / 2"] {
            assert_eq!(
                interpret(&mut session, source),
                Err(SoraError::AssignmentTypeMismatch {
                    name: "x".to_string(),
                    declared: Type::I64,
                    found: Type::F64,
                    current: Value::I64(5),
                })
            );
        }
    }

    #[test]
    fn test_assignment_to_undefined_variable() {
        let mut session = Session::default();
        assert_eq!(
            interpret(&mut session, "x = 5"),
            Err(SoraError::AssignmentToUndefined {
                name: "x".to_string(),
                similar: None,
            })
        );
        // The failed assignment must not have declared `x`.
        assert_eq!(interpret(&mut session, "x"), Err(undefined("x")));
    }

    #[test]
    fn test_failed_assignment_keeps_original_value() {
        let mut session = Session::default();
        interpret(&mut session, "let x = 5").unwrap();
        // One failure per stage: conversion, name resolution, evaluation.
        for (source, error) in [
            (
                "x = 2.5",
                SoraError::AssignmentTypeMismatch {
                    name: "x".to_string(),
                    declared: Type::I64,
                    found: Type::F64,
                    current: Value::I64(5),
                },
            ),
            ("x = y", undefined("y")),
            ("x = 9223372036854775807 + x", overflow(i64::MAX, 5)),
        ] {
            assert_eq!(interpret(&mut session, source), Err(error));
            assert_eq!(interpret(&mut session, "x"), Ok(Some(Value::I64(5))));
        }
    }

    #[test]
    fn test_assignment_keeps_binding_id() {
        let mut session = Session::default();
        interpret(&mut session, "let x = 1.5").unwrap();
        let original = session.semantic().resolve_name("x").unwrap();

        assert_eq!(interpret(&mut session, "x = 2"), Ok(None));

        assert_eq!(session.semantic().resolve_name("x"), Some(original));
        assert_eq!(session.semantic().get_type(original), Some(Type::F64));
        assert_eq!(session.runtime().get_value(original), Some(Value::F64(2.0)));
    }
}
