#[derive(Debug, PartialEq, Clone)]
pub enum SoraError {
    UnexpectedCharacter(char),
    InvalidNumber(String),
    ExpectedIdentifier,
    ExpectedEquals,
    ExpectedClosingParenthesis,
    ExpectedExpression,
    UndefinedVariable(String),
    UnexpectedTrailingTokens
}