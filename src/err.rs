use crate::types::Type;
use crate::value::Value;
use std::fmt;

/// `found` fields hold the source text of the offending token, or `None` if
/// the input ended. `after` fields hold the text of the token before it.
/// `current` holds the variable's value before the rejected assignment.
#[derive(Debug, PartialEq, Clone)]
pub enum SoraError {
    UnexpectedCharacter(char),
    InvalidNumber(String),
    IntegerLiteralOutOfRange(String),
    ExpectedIdentifier {
        found: Option<String>,
    },
    ExpectedEquals {
        name: String,
        found: Option<String>,
    },
    ExpectedClosingParenthesis {
        found: Option<String>,
    },
    ExpectedExpression {
        after: Option<String>,
        found: Option<String>,
    },
    UnexpectedTrailingTokens {
        after: String,
        found: String,
    },
    UndefinedVariable {
        name: String,
        similar: Option<String>,
    },
    AssignmentToUndefined {
        name: String,
        similar: Option<String>,
    },
    AssignmentTypeMismatch {
        name: String,
        declared: Type,
        found: Type,
        current: Value,
    },
    InvalidConversion {
        from: Type,
        to: Type,
    },
    IntegerOverflow {
        op: &'static str,
        left: i64,
        right: i64,
    },
}

impl std::error::Error for SoraError {}

/// Writes what went wrong, then a `help:` line if there is advice to give.
impl fmt::Display for SoraError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())?;
        if let Some(help) = self.help() {
            write!(f, "\n  help: {help}")?;
        }
        Ok(())
    }
}

fn describe(found: &Option<String>) -> String {
    match found {
        Some(token) => format!("found `{token}`"),
        None => "the input ended".to_string(),
    }
}

fn starts_like_name(token: &str) -> bool {
    token.starts_with(|c: char| c.is_alphabetic() || c == '_')
}

fn starts_like_number(token: &str) -> bool {
    token.starts_with(|c: char| c.is_ascii_digit())
}

impl SoraError {
    fn message(&self) -> String {
        match self {
            Self::UnexpectedCharacter(c) => format!("unexpected character `{}`", c.escape_debug()),
            Self::InvalidNumber(literal) => format!("`{literal}` is not a valid number"),
            Self::IntegerLiteralOutOfRange(literal) => {
                format!("integer `{literal}` is too large for i64")
            }
            Self::ExpectedIdentifier { found } => {
                format!(
                    "expected a variable name after `let`, but {}",
                    describe(found)
                )
            }
            Self::ExpectedEquals { name, found } => {
                format!("expected `=` after `let {name}`, but {}", describe(found))
            }
            Self::ExpectedClosingParenthesis { found: None } => {
                "an opening `(` is never closed".to_string()
            }
            Self::ExpectedClosingParenthesis { found } => {
                format!("expected an operator or `)`, but {}", describe(found))
            }
            Self::ExpectedExpression {
                after: None,
                found: None,
            } => "expected an expression, but the input is empty".to_string(),
            Self::ExpectedExpression { after: None, found } => {
                format!("expected an expression, but {}", describe(found))
            }
            Self::ExpectedExpression {
                after: Some(after),
                found,
            } => format!(
                "expected an expression after `{after}`, but {}",
                describe(found)
            ),
            Self::UnexpectedTrailingTokens { after, found } => {
                format!("unexpected `{found}` after `{after}`")
            }
            Self::UndefinedVariable { name, .. } => format!("variable `{name}` is not defined"),
            Self::AssignmentToUndefined { name, .. } => {
                format!("cannot assign to `{name}` because it is not defined")
            }
            Self::AssignmentTypeMismatch {
                name,
                declared,
                found,
                ..
            } => format!(
                "cannot assign a value of type {found} to `{name}`, which has type {declared}"
            ),
            Self::InvalidConversion { from, to } => {
                format!("cannot implicitly convert {from} to {to}")
            }
            Self::IntegerOverflow { op, left, right } => {
                format!("integer overflow: the result of `{left} {op} {right}` does not fit in i64")
            }
        }
    }

    fn help(&self) -> Option<String> {
        let help = match self {
            Self::UnexpectedCharacter(c) => match c {
                '^' => "exponentiation is not supported yet; use repeated multiplication, e.g. `x * x`",
                '#' => "comments are not supported yet",
                ':' => "type annotations are not supported yet; the type is inferred, e.g. `let x = 2.0` is f64",
                '×' | '·' => "use `*` for multiplication",
                '÷' => "use `/` for division",
                '−' | '–' | '—' => "this is not the ASCII minus sign; use `-` for subtraction",
                ',' => "commas cannot be used in numbers; write `1000`, not `1,000`",
                _ => return None,
            }
            .to_string(),
            Self::InvalidNumber(literal) => {
                if literal.matches('.').count() > 1 {
                    "a number can contain only one decimal point".to_string()
                } else if literal.starts_with('.') {
                    format!("add a digit before the decimal point: `0{literal}`")
                } else if literal.ends_with('.') {
                    format!("add a digit after the decimal point: `{literal}0`")
                } else {
                    return None;
                }
            }
            Self::IntegerLiteralOutOfRange(literal) => format!(
                "the largest i64 is {}; write `{literal}.0` to use an approximate f64 instead",
                i64::MAX
            ),
            Self::ExpectedIdentifier { found } => match found.as_deref() {
                Some("let") => "`let` is a keyword and cannot be used as a name".to_string(),
                Some(token) if starts_like_number(token) => {
                    "names must start with a letter or `_`".to_string()
                }
                _ => "declare a variable with `let name = value`".to_string(),
            },
            Self::ExpectedEquals { name, .. } => {
                format!("declare a variable with `let {name} = value`")
            }
            Self::ExpectedClosingParenthesis { found: None } => "add the missing `)`".to_string(),
            Self::ExpectedClosingParenthesis { .. } => return None,
            Self::ExpectedExpression { after, found } => {
                match (after.as_deref(), found.as_deref()) {
                    (_, Some("-")) => {
                        "negative numbers are not supported yet; write `(0 - 2)` instead of `-2`"
                    }
                    (Some("="), Some("=")) => "comparison with `==` is not supported yet",
                    (Some("("), Some(")")) => "parentheses must contain an expression",
                    (_, Some(")")) if after.is_none() => "this `)` has no matching `(`",
                    (_, Some("let")) => "`let` can only appear at the start of a statement",
                    (None, Some("=")) => "put a variable name before `=`, e.g. `x = 5`",
                    (None, None) => "enter an expression such as `2 + 3`, or `let x = 5`",
                    _ => return None,
                }
                .to_string()
            }
            Self::UnexpectedTrailingTokens { after, found } => match found.as_str() {
                ")" => "this `)` has no matching `(`".to_string(),
                "let" => "enter one statement at a time".to_string(),
                "=" => "only a variable name can be assigned to, e.g. `x = 5`".to_string(),
                _ if starts_like_name(found) || found == "(" || after == ")" => {
                    format!("multiplication must be explicit: put `*` between `{after}` and `{found}`")
                }
                _ => "put an operator between the two values, or enter one statement at a time"
                    .to_string(),
            },
            Self::UndefinedVariable {
                similar: Some(similar),
                ..
            }
            | Self::AssignmentToUndefined {
                similar: Some(similar),
                ..
            } => format!("did you mean `{similar}`?"),
            Self::UndefinedVariable { name, .. } => {
                format!("define it first with `let {name} = value`")
            }
            Self::AssignmentToUndefined { name, .. } => {
                format!("use `let {name} = value` to create a new variable")
            }
            // Negative numbers cannot be written yet, so only a non-negative
            // integer is shown as a decimal.
            Self::AssignmentTypeMismatch {
                name,
                found: Type::F64,
                current: Value::I64(n),
                ..
            } if *n >= 0 => format!(
                "define `{name}` as f64 first with `let {name} = {n}.0`, or use `let {name} = value` to create a new `{name}`"
            ),
            Self::AssignmentTypeMismatch { name, found, .. } => format!(
                "a variable keeps its type; use `let {name} = value` to create a new `{name}` of type {found}"
            ),
            Self::InvalidConversion { .. } => return None,
            Self::IntegerOverflow { .. } => {
                "make one operand a decimal, e.g. `2.0` instead of `2`, to calculate with approximate f64 values".to_string()
            }
        };
        Some(help)
    }
}
