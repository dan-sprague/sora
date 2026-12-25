use crate::{ast::{Expr, Statement}, err::SoraError, token::NumericLiteral};
use std::{collections::HashMap, vec};

// All values are f64 for now, so integer literals are widened here.
fn evaluate_literal(literal: &NumericLiteral) -> Result<f64, SoraError> {
    match literal {
        NumericLiteral::Integer(s) | NumericLiteral::Decimal(s) => s
            .parse::<f64>()
            .map_err(|_| SoraError::InvalidNumber(s.clone())),
    }
}

fn evaluate(env: &HashMap<String, f64>, expr: &Expr) -> Result<f64,SoraError> {
    match expr {
        Expr::Number(n) => evaluate_literal(n),
        Expr::Add(left, right) => Ok(evaluate(env, left)? + evaluate(env, right)?),
        Expr::Subtract(left, right) => Ok(evaluate(env, left)? - evaluate(env, right)?),
        Expr::Multiply(left, right) => Ok(evaluate(env, left)? * evaluate(env, right)?),
        Expr::Divide(left, right) => Ok(evaluate(env, left)? / evaluate(env, right)?),
        Expr::Variable(name) => match env.get(&name.0) {
            Some(value) => Ok(*value),
            None => Err(SoraError::UndefinedVariable(name.0.clone())),
        },
    }
}

pub(crate) fn execute(
    env: &mut HashMap<String, f64>,
    stmt: &Statement,) -> Result<Option<f64>, SoraError> {
    match stmt {
        Statement::Let { name, value } => {
            let val = evaluate(env, value)?;
            env.insert(name.0.clone(), val);
            Ok(None)
        }
        Statement::Expression(expr) => {
            Ok(Some(evaluate(env, expr)?))
        }
    }
}
