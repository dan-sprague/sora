use crate::ast::BinaryOp;
use crate::binding::BindingId;
use crate::types::Type;
use crate::value::Value;

#[derive(Debug, PartialEq)]
pub(crate) struct TypedExpr {
    pub(crate) ty: Type,
    pub(crate) kind: TypedExprKind,
}

#[derive(Debug, PartialEq)]
pub(crate) enum TypedExprKind {
    Literal(Value),
    Binary {
        op: BinaryOp,
        left: Box<TypedExpr>,
        right: Box<TypedExpr>,
    },
    Convert(Box<TypedExpr>),
    Variable(BindingId),
}
