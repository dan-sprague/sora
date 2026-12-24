use crate::evaluator::execute;
use crate::lexer::tokenize;
use crate::parser::parse_statement;
use std::collections::HashMap;

pub fn interpret(env: &mut HashMap<String, f64>, source: &str) -> Option<f64> {
    let mut pos = 0;
    let tokens = tokenize(source);
    let stmt = parse_statement(&tokens, &mut pos);

    if pos != tokens.len() {
        panic!("Invalid expression.");
    }

    execute(env, &stmt)
}
