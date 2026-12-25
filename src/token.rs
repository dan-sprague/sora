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
