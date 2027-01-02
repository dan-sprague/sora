use std::fmt;

#[derive(Debug, PartialEq, Clone)]
pub(crate) struct Identifier(pub(crate) String);

#[derive(Debug, PartialEq)]
pub(crate) enum Token {
    Number(NumericLiteral),
    Identifier(Identifier),
    Keyword(Keyword),
    Operator(Operator),
    Delimiter(Delimiter),
}

#[derive(Debug, PartialEq)]
pub(crate) enum Keyword {
    Let,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Operator {
    Plus,
    Minus,
    Star,
    Slash,
    Equals,
    PlusEquals,
    MinusEquals,
    StarEquals,
    SlashEquals,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Delimiter {
    LeftParen,
    RightParen,
}

#[derive(Debug, PartialEq, Clone)]
pub(crate) enum NumericLiteral {
    Integer(String),
    Decimal(String),
}

/// Displays a token as it is written in source code.
impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Token::Number(NumericLiteral::Integer(s) | NumericLiteral::Decimal(s)) => s,
            Token::Identifier(Identifier(name)) => name,
            Token::Keyword(Keyword::Let) => "let",
            Token::Operator(Operator::Plus) => "+",
            Token::Operator(Operator::Minus) => "-",
            Token::Operator(Operator::Star) => "*",
            Token::Operator(Operator::Slash) => "/",
            Token::Operator(Operator::Equals) => "=",
            Token::Operator(Operator::PlusEquals) => "+=",
            Token::Operator(Operator::MinusEquals) => "-=",
            Token::Operator(Operator::StarEquals) => "*=",
            Token::Operator(Operator::SlashEquals) => "/=",
            Token::Delimiter(Delimiter::LeftParen) => "(",
            Token::Delimiter(Delimiter::RightParen) => ")",
        })
    }
}
