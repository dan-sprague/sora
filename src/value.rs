use crate::types::Type;
use std::fmt;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Value {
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

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::I64(n) => write!(f, "{}", n),
            // Debug formatting keeps the decimal point on whole floats, so
            // 5.0 is distinguishable from the integer 5.
            Value::F64(x) => write!(f, "{:?}", x),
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

    #[test]
    fn test_display_distinguishes_integers_from_whole_floats() {
        assert_eq!(Value::I64(5).to_string(), "5");
        assert_eq!(Value::F64(5.0).to_string(), "5.0");
        assert_eq!(Value::F64(2.5).to_string(), "2.5");
    }
}
