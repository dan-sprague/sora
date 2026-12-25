use crate::err::SoraError;
use crate::evaluator::execute;
use crate::lexer::tokenize;
use crate::parser::parse_statement;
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
