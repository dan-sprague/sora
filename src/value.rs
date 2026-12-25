use crate::types::Type;

#[derive(Debug, PartialEq, Clone, Copy)]
pub(crate) enum Value {
    I64(i64),
    F64(f64),
}

impl Value {
    pub(crate) fn ty(&self) -> Type {
        match self {
            Value::I64(_) => Type::I64,
            Value::F64(_) => Type::F64,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_value_types() {
        assert_eq!(Value::I64(5).ty(), Type::I64);
        assert_eq!(Value::F64(5.0).ty(), Type::F64);
    }
}
