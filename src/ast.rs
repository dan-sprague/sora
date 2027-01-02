use crate::token::{Identifier, NumericLiteral};

#[derive(Debug, PartialEq, Clone, Copy)]
pub(crate) enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
}

impl BinaryOp {
    pub(crate) fn symbol(self) -> &'static str {
        match self {
            BinaryOp::Add => "+",
            BinaryOp::Subtract => "-",
            BinaryOp::Multiply => "*",
            BinaryOp::Divide => "/",
        }
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum Expr {
    Number(NumericLiteral),
    Variable(Identifier),
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

pub(crate) struct Binary {
    op: BinaryOp,
    left: Box<Expr>,
    right: Box<Expr>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Statement {
    Let {
        name: Identifier,
        value: Expr,
    },
    Expression(Expr),
    Assignment {
        name: Identifier,
        value: Expr,
    },
    CompoundAssignment {
        name: Identifier,
        op: BinaryOp,
        value: Expr,
    },
}
