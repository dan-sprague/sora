use crate::err::SoraError;
use crate::token::NumericLiteral;
use crate::value::Value;
use crate::typed_ast::{TypedExpr, TypedExprKind};
use crate::ast::Expr;
use crate::types::Type;

pub(crate) enum Conversion {
    Identity,
    Promotion,
    Invalid,
}


fn resolve_literal(literal: &NumericLiteral) -> Result<Value, SoraError> {
    match literal {
        NumericLiteral::Integer(s) => s
            .parse::<i64>()
            .map(Value::I64)
            .map_err(|_| SoraError::InvalidNumber(s.clone())),
        NumericLiteral::Decimal(s) => s
            .parse::<f64>()
            .map(Value::F64)
            .map_err(|_| SoraError::InvalidNumber(s.clone())),
    }
}


fn analyze_literal(literal: &NumericLiteral) -> Result<TypedExpr,SoraError> {
    let val = resolve_literal(literal)?;
    Ok(TypedExpr {
        ty: val.ty(),
        kind: TypedExprKind::Literal(val)
    })
}

fn promote(left: Type, right: Type) -> Type {
    match (left,right) {
        (Type::I64,Type::I64) => Type::I64,
        (Type::I64,Type::F64) => Type::F64,
        (Type::F64,Type::I64) => Type::F64,
        (Type::F64,Type::F64) => Type::F64
    }
}

pub(crate) fn classify_conversion(from: Type, to: Type) -> Conversion {
    match (from,to) {
        (Type::I64,Type::I64) => Conversion::Identity,
        (Type::I64,Type::F64) => Conversion::Promotion,
        (Type::F64,Type::F64) => Conversion::Identity,
        (Type::F64,Type::I64) => Conversion::Invalid
    }
}

fn convert(expr: TypedExpr, target: Type) -> Result<TypedExpr,SoraError> {
    let from = expr.ty;
    let conversion = classify_conversion(from, target);
    match conversion {
        Conversion::Identity => Ok(expr),
        Conversion::Promotion => {
            Ok(TypedExpr {
                ty: target,
                kind: TypedExprKind::Convert(Box::new(expr))
            })
        },
        Conversion::Invalid => Err(SoraError::InvalidConversion { from:from , to: target })
        }
}

fn analyze_expr(expr: &Expr) -> Result<TypedExpr,SoraError> {
    match expr {
        Expr::Number(n) => analyze_literal(n),

        Expr::Add(left,right) => {
            let left = analyze_expr(left)?;
            let right = analyze_expr(right)?;
            
            let promotion = promote(left.ty,right.ty);
            let left = convert(left,promotion)?;
            let right = convert(right,promotion)?;

            Ok(TypedExpr {
                ty: promotion,
                kind: TypedExprKind::Add(Box::new(left),Box::new(right))
            })
        }
        _ => todo!()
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
            Err(SoraError::InvalidNumber("9223372036854775808".to_string()))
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
    fn test_mixed_addition() {
        let expr = Expr::Add(
            Box::new(crate::ast::Expr::Number(decimal("4.0"))),
            Box::new(crate::ast::Expr::Number(integer("3"))),
        );

        // The integer operand is promoted; the float operand is left alone.
        assert_eq!(
            analyze_expr(&expr),
            Ok(TypedExpr {
                ty: Type::F64,
                kind: TypedExprKind::Add(
                    Box::new(TypedExpr {
                        ty: Type::F64,
                        kind: TypedExprKind::Literal(Value::F64(4.0)),
                    }),
                    Box::new(TypedExpr {
                        ty: Type::F64,
                        kind: TypedExprKind::Convert(Box::new(TypedExpr {
                            ty: Type::I64,
                            kind: TypedExprKind::Literal(Value::I64(3)),
                        })),
                    }),
                ),
            })
        );
    }
}
