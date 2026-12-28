use crate::ast::{Binary, BinaryOp, Expr};
use crate::environment::SemanticEnv;
use crate::err::SoraError;
use crate::token::NumericLiteral;
use crate::typed_ast::{TypedExpr, TypedExprKind};
use crate::types::Type;
use crate::value::Value;

pub(crate) enum Conversion {
    Identity,
    Promotion,
    Invalid,
}

struct BinaryOpSignature {
    lty: Type,
    rty: Type,
    resty: Type,
}

fn binary_op_signature(op: BinaryOp, left: Type, right: Type) -> BinaryOpSignature {
    match op {
        BinaryOp::Add | BinaryOp::Multiply | BinaryOp::Subtract => {
            let ty = promote(left, right);
            BinaryOpSignature {
                lty: ty,
                rty: ty,
                resty: ty,
            }
        }
        BinaryOp::Divide => BinaryOpSignature {
            lty: Type::F64,
            rty: Type::F64,
            resty: Type::F64,
        },
    }
}

fn resolve_literal(literal: &NumericLiteral) -> Result<Value, SoraError> {
    match literal {
        NumericLiteral::Integer(s) => s
            .parse::<i64>()
            .map(Value::I64)
            .map_err(|_| SoraError::IntegerLiteralOutOfRange(s.clone())),
        NumericLiteral::Decimal(s) => s
            .parse::<f64>()
            .map(Value::F64)
            .map_err(|_| SoraError::InvalidNumber(s.clone())),
    }
}

fn analyze_literal(literal: &NumericLiteral) -> Result<TypedExpr, SoraError> {
    let val = resolve_literal(literal)?;
    Ok(TypedExpr {
        ty: val.ty(),
        kind: TypedExprKind::Literal(val),
    })
}

fn analyze_binary(
    semantic_env: &SemanticEnv,
    op: BinaryOp,
    left: &Expr,
    right: &Expr,
) -> Result<TypedExpr, SoraError> {
    let left = analyze_expr(semantic_env, left)?;
    let right = analyze_expr(semantic_env, right)?;

    let signature = binary_op_signature(op, left.ty, right.ty);

    let left = convert(left, signature.lty)?;
    let right = convert(right, signature.rty)?;

    Ok(TypedExpr {
        ty: signature.resty,
        kind: TypedExprKind::Binary {
            op: op,
            left: Box::new(left),
            right: Box::new(right),
        },
    })
}

pub(crate) fn promote(left: Type, right: Type) -> Type {
    match (left, right) {
        (Type::I64, Type::I64) => Type::I64,
        (Type::I64, Type::F64) => Type::F64,
        (Type::F64, Type::I64) => Type::F64,
        (Type::F64, Type::F64) => Type::F64,
    }
}

pub(crate) fn classify_conversion(from: Type, to: Type) -> Conversion {
    match (from, to) {
        (Type::I64, Type::I64) => Conversion::Identity,
        (Type::I64, Type::F64) => Conversion::Promotion,
        (Type::F64, Type::F64) => Conversion::Identity,
        (Type::F64, Type::I64) => Conversion::Invalid,
    }
}

pub(crate) fn convert(expr: TypedExpr, target: Type) -> Result<TypedExpr, SoraError> {
    let from = expr.ty;
    let conversion = classify_conversion(from, target);
    match conversion {
        Conversion::Identity => Ok(expr),
        Conversion::Promotion => Ok(TypedExpr {
            ty: target,
            kind: TypedExprKind::Convert(Box::new(expr)),
        }),
        Conversion::Invalid => Err(SoraError::InvalidConversion {
            from: from,
            to: target,
        }),
    }
}

pub(crate) fn analyze_expr(
    semantic_env: &SemanticEnv,
    expr: &Expr,
) -> Result<TypedExpr, SoraError> {
    match expr {
        Expr::Number(n) => analyze_literal(n),

        Expr::Binary { op, left, right } => analyze_binary(semantic_env, *op, left, right),
        Expr::Variable(i) => {
            let bid =
                semantic_env
                    .resolve_name(&i.0)
                    .ok_or_else(|| SoraError::UndefinedVariable {
                        name: i.0.clone(),
                        similar: semantic_env.similar_name(&i.0),
                    })?;
            let ty = semantic_env
                .get_type(bid)
                .expect("binding ID has no associated type");

            Ok(TypedExpr {
                ty,
                kind: TypedExprKind::Variable(bid),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn integer(s: &str) -> NumericLiteral {
        NumericLiteral::Integer(s.to_string())
    }

    fn decimal(s: &str) -> NumericLiteral {
        NumericLiteral::Decimal(s.to_string())
    }

    fn binary(op: BinaryOp, left: NumericLiteral, right: NumericLiteral) -> Expr {
        Expr::Binary {
            op,
            left: Box::new(Expr::Number(left)),
            right: Box::new(Expr::Number(right)),
        }
    }

    fn typed_literal(value: Value) -> TypedExpr {
        TypedExpr {
            ty: value.ty(),
            kind: TypedExprKind::Literal(value),
        }
    }

    fn typed_binary(op: BinaryOp, ty: Type, left: TypedExpr, right: TypedExpr) -> TypedExpr {
        TypedExpr {
            ty,
            kind: TypedExprKind::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            },
        }
    }

    fn promoted(value: Value) -> TypedExpr {
        TypedExpr {
            ty: Type::F64,
            kind: TypedExprKind::Convert(Box::new(typed_literal(value))),
        }
    }

    #[test]
    fn test_integer_literal() {
        assert_eq!(resolve_literal(&integer("42")), Ok(Value::I64(42)));
    }

    #[test]
    fn test_decimal_literal() {
        assert_eq!(resolve_literal(&decimal("2.5")), Ok(Value::F64(2.5)));
    }

    #[test]
    fn test_whole_decimal_stays_float() {
        assert_eq!(resolve_literal(&decimal("5.0")), Ok(Value::F64(5.0)));
    }

    #[test]
    fn test_large_integer_keeps_precision() {
        // 2^53 + 1 is the first integer an f64 cannot represent.
        assert_eq!(
            resolve_literal(&integer("9007199254740993")),
            Ok(Value::I64(9007199254740993))
        );
    }

    #[test]
    fn test_integer_range_limit() {
        assert_eq!(
            resolve_literal(&integer("9223372036854775807")),
            Ok(Value::I64(i64::MAX))
        );
        assert_eq!(
            resolve_literal(&integer("9223372036854775808")),
            Err(SoraError::IntegerLiteralOutOfRange(
                "9223372036854775808".to_string()
            ))
        );
    }

    #[test]
    fn test_malformed_decimal_literal() {
        assert_eq!(
            resolve_literal(&decimal("1.2.3")),
            Err(SoraError::InvalidNumber("1.2.3".to_string()))
        );
    }

    #[test]
    fn test_integer_addition() {
        assert_eq!(
            analyze_expr(
                &SemanticEnv::default(),
                &binary(BinaryOp::Add, integer("4"), integer("3"))
            ),
            Ok(typed_binary(
                BinaryOp::Add,
                Type::I64,
                typed_literal(Value::I64(4)),
                typed_literal(Value::I64(3)),
            ))
        );
    }

    #[test]
    fn test_integer_subtraction() {
        assert_eq!(
            analyze_expr(
                &SemanticEnv::default(),
                &binary(BinaryOp::Subtract, integer("4"), integer("3"))
            ),
            Ok(typed_binary(
                BinaryOp::Subtract,
                Type::I64,
                typed_literal(Value::I64(4)),
                typed_literal(Value::I64(3)),
            ))
        );
    }

    #[test]
    fn test_integer_multiplication() {
        assert_eq!(
            analyze_expr(
                &SemanticEnv::default(),
                &binary(BinaryOp::Multiply, integer("4"), integer("3"))
            ),
            Ok(typed_binary(
                BinaryOp::Multiply,
                Type::I64,
                typed_literal(Value::I64(4)),
                typed_literal(Value::I64(3)),
            ))
        );
    }

    #[test]
    fn test_integer_division_promotes_to_float() {
        assert_eq!(
            analyze_expr(
                &SemanticEnv::default(),
                &binary(BinaryOp::Divide, integer("4"), integer("3"))
            ),
            Ok(typed_binary(
                BinaryOp::Divide,
                Type::F64,
                promoted(Value::I64(4)),
                promoted(Value::I64(3)),
            ))
        );
    }

    #[test]
    fn test_mixed_addition() {
        assert_eq!(
            analyze_expr(
                &SemanticEnv::default(),
                &binary(BinaryOp::Add, decimal("4.0"), integer("3"))
            ),
            Ok(typed_binary(
                BinaryOp::Add,
                Type::F64,
                typed_literal(Value::F64(4.0)),
                promoted(Value::I64(3)),
            ))
        );
    }
}
