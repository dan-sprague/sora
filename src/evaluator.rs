use crate::{
    ast::BinaryOp,
    environment::RuntimeEnv,
    err::SoraError,
    typed_ast::{TypedExpr, TypedExprKind},
    types::Type,
    value::Value,
};

fn convert_value(value: Value, target: Type) -> Result<Value, SoraError> {
    match (value, target) {
        (Value::I64(n), Type::F64) => Ok(Value::F64(n as f64)),
        (Value::I64(n), Type::I64) => Ok(Value::I64(n)),
        (Value::F64(_), Type::I64) => Err(SoraError::InvalidConversion {
            from: Type::F64,
            to: target,
        }),
        (Value::F64(x), Type::F64) => Ok(Value::F64(x)),
    }
}

fn integer_overflow(op: BinaryOp, left: i64, right: i64) -> SoraError {
    SoraError::IntegerOverflow {
        op: op.symbol(),
        left,
        right,
    }
}

pub(crate) fn evaluate_typed(
    runtime_env: &RuntimeEnv,
    expr: &TypedExpr,
) -> Result<Value, SoraError> {
    match &expr.kind {
        TypedExprKind::Literal(value) => Ok(*value),
        TypedExprKind::Binary { op, left, right } => {
            let eval_left = evaluate_typed(runtime_env, left)?;
            let eval_right = evaluate_typed(runtime_env, right)?;

            match (op, eval_left, eval_right) {
                (BinaryOp::Add, Value::I64(a), Value::I64(b)) => a
                    .checked_add(b)
                    .map(Value::I64)
                    .ok_or_else(|| integer_overflow(*op, a, b)),
                (BinaryOp::Subtract, Value::I64(a), Value::I64(b)) => a
                    .checked_sub(b)
                    .map(Value::I64)
                    .ok_or_else(|| integer_overflow(*op, a, b)),
                (BinaryOp::Multiply, Value::I64(a), Value::I64(b)) => a
                    .checked_mul(b)
                    .map(Value::I64)
                    .ok_or_else(|| integer_overflow(*op, a, b)),
                (BinaryOp::Divide, Value::I64(_), Value::I64(_)) => {
                    unreachable!("integer operands in typed division")
                }

                (BinaryOp::Add, Value::F64(a), Value::F64(b)) => Ok(Value::F64(a + b)),
                (BinaryOp::Subtract, Value::F64(a), Value::F64(b)) => Ok(Value::F64(a - b)),
                (BinaryOp::Multiply, Value::F64(a), Value::F64(b)) => Ok(Value::F64(a * b)),
                (BinaryOp::Divide, Value::F64(a), Value::F64(b)) => Ok(Value::F64(a / b)),

                (_, Value::I64(_), Value::F64(_)) | (_, Value::F64(_), Value::I64(_)) => {
                    unreachable!("mixed operand types in typed binary expression")
                }
            }
        }
        TypedExprKind::Convert(child) => {
            let value = evaluate_typed(runtime_env, child)?;
            let target = expr.ty;

            convert_value(value, target)
        }
        TypedExprKind::Variable(i) => {
            let res = runtime_env
                .get_value(*i)
                .expect("binding ID has no associated runtime value");
            Ok(res)
        }
    }
}
