use crate::ast::{Expr, Statement};
use std::collections::HashMap;

fn evaluate(env: &HashMap<String, f64>, expr: &Expr) -> f64 {
    match expr {
        Expr::Number(n) => *n,
        Expr::Add(left, right) => evaluate(env, left) + evaluate(env, right),
        Expr::Subtract(left, right) => evaluate(env, left) - evaluate(env, right),
        Expr::Multiply(left, right) => evaluate(env, left) * evaluate(env, right),
        Expr::Divide(left, right) => evaluate(env, left) / evaluate(env, right),
        Expr::Variable(name) => match env.get(&name.0) {
            Some(value) => *value,
            None => panic!("Undefined variable: {}", name.0),
        },
    }
}

pub(crate) fn execute(env: &mut HashMap<String, f64>, stmt: &Statement) -> Option<f64> {
    match stmt {
        Statement::Let { name, value } => {
            let val = evaluate(env, value);
            env.insert(name.0.clone(), val);
            None
        }
        Statement::Expression(expr) => Some(evaluate(env, expr)),
    }
}
