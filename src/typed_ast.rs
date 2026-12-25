use crate::types::Type;
use crate::value::Value;


#[derive(Debug,PartialEq)]
pub(crate) struct TypedExpr {
    pub(crate) ty: Type,
    pub(crate) kind: TypedExprKind
}

#[derive(Debug,PartialEq)]
pub(crate) enum TypedExprKind {
    Literal(Value),
    Add(Box<TypedExpr>,Box<TypedExpr>),
    Convert(Box<TypedExpr>),
}