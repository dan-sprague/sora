use std::fmt;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Type {
    I64,
    F64,
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Type::I64 => "i64",
            Type::F64 => "f64",
        })
    }
}
