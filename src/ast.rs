use crate::token::{Identifier, NumericLiteral};

#[derive(Debug, PartialEq)]
pub(crate) enum Expr {
    Number(NumericLiteral),
    Add(Box<Expr>, Box<Expr>),
    Subtract(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
    Divide(Box<Expr>, Box<Expr>),
    Variable(Identifier),
}

#[derive(Debug, PartialEq)]
pub(crate) enum Statement {
    Let {
        name: Identifier,
        value: Expr,
    },
    Expression(Expr),
}
