use crate::types::Type;

#[derive(Debug, PartialEq, Clone)]
pub enum SoraError {
    UnexpectedCharacter(char),
    InvalidNumber(String),
    ExpectedIdentifier,
    ExpectedEquals,
    ExpectedClosingParenthesis,
    ExpectedExpression,
    UndefinedVariable(String),
    UnexpectedTrailingTokens,
    InvalidConversion { from: Type, to: Type },
    IntegerOverflow,
    UndefinedError,
}
