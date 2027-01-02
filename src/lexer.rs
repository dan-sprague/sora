use crate::token::{Delimiter, Identifier, Keyword, NumericLiteral, Operator, Token};
use crate::SoraError;
use std::iter::Peekable;
use std::str::Chars;

fn scan_number(first: char, chars: &mut Peekable<Chars<'_>>) -> Result<Token, SoraError> {
    let mut number = String::from(first);
    // Read the whole malformed literal, so that errors can show all of it.
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() || c == '.' {
            number.push(c);
            chars.next();
        } else {
            break;
        }
    }

    if number.starts_with('.') || number.ends_with('.') || number.matches('.').count() > 1 {
        return Err(SoraError::InvalidNumber(number));
    }

    match number.contains('.') {
        true => Ok(Token::Number(NumericLiteral::Decimal(number))),
        false => Ok(Token::Number(NumericLiteral::Integer(number))),
    }
}

fn scan_identifier(first: char, chars: &mut Peekable<Chars<'_>>) -> Result<Token, SoraError> {
    let mut identifier = String::from(first);

    while let Some(&c) = chars.peek() {
        if c.is_alphanumeric() || c == '_' {
            identifier.push(c);
            chars.next();
        } else {
            break;
        }
    }

    match identifier.as_str() {
        "let" => Ok(Token::Keyword(Keyword::Let)),
        _ => Ok(Token::Identifier(Identifier(identifier))),
    }
}

fn scan_symbol(c: char, chars: &mut Peekable<Chars<'_>>) -> Result<Token, SoraError> {
    match c {
        '+' => {
            if chars.next_if_eq(&'=').is_some() {
                Ok(Token::Operator(Operator::PlusEquals))
            } else {
                Ok(Token::Operator(Operator::Plus))
            }
        }
        '-' => {
            if chars.next_if_eq(&'=').is_some() {
                Ok(Token::Operator(Operator::MinusEquals))
            } else {
                Ok(Token::Operator(Operator::Minus))
            }
        }
        '*' => {
            if chars.next_if_eq(&'=').is_some() {
                Ok(Token::Operator(Operator::StarEquals))
            } else {
                Ok(Token::Operator(Operator::Star))
            }
        }
        '/' => {
            if chars.next_if_eq(&'=').is_some() {
                Ok(Token::Operator(Operator::SlashEquals))
            } else {
                Ok(Token::Operator(Operator::Slash))
            }
        }
        '=' => Ok(Token::Operator(Operator::Equals)),

        '(' => Ok(Token::Delimiter(Delimiter::LeftParen)),
        ')' => Ok(Token::Delimiter(Delimiter::RightParen)),

        _ => Err(SoraError::UnexpectedCharacter(c)),
    }
}

pub(crate) fn tokenize(source: &str) -> Result<Vec<Token>, SoraError> {
    let mut tokens = Vec::new();
    let mut chars = source.chars().peekable();

    while let Some(c) = chars.next() {
        let token = match c {
            c if c.is_whitespace() => continue,
            c if c.is_ascii_digit() => scan_number(c, &mut chars)?,
            '.' if chars.peek().is_some_and(char::is_ascii_digit) => scan_number(c, &mut chars)?,
            c if c.is_alphabetic() || c == '_' => scan_identifier(c, &mut chars)?,
            _ => scan_symbol(c, &mut chars)?,
        };

        tokens.push(token);
    }

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_number() {
        assert_eq!(
            tokenize("12.5"),
            Ok(vec![Token::Number(NumericLiteral::Decimal(
                "12.5".to_string()
            ))])
        );
    }

    #[test]
    fn test_variable_tokens() {
        assert_eq!(
            tokenize("let mass12 = 2.5"),
            Ok(vec![
                Token::Keyword(Keyword::Let),
                Token::Identifier(Identifier("mass12".to_string())),
                Token::Operator(Operator::Equals),
                Token::Number(NumericLiteral::Decimal("2.5".to_string())),
            ])
        );
    }

    #[test]
    fn test_keyword_boundaries() {
        assert_eq!(
            tokenize("let letter letdown"),
            Ok(vec![
                Token::Keyword(Keyword::Let),
                Token::Identifier(Identifier("letter".to_string())),
                Token::Identifier(Identifier("letdown".to_string())),
            ])
        );
    }

    #[test]
    fn test_identifier_boundaries() {
        assert_eq!(
            tokenize("mass+2"),
            Ok(vec![
                Token::Identifier(Identifier("mass".to_string())),
                Token::Operator(Operator::Plus),
                Token::Number(NumericLiteral::Integer("2".to_string())),
            ])
        );
    }

    #[test]
    fn test_compound_assignment_operators() {
        assert_eq!(
            tokenize("+ += - -= * *= / /="),
            Ok(vec![
                Token::Operator(Operator::Plus),
                Token::Operator(Operator::PlusEquals),
                Token::Operator(Operator::Minus),
                Token::Operator(Operator::MinusEquals),
                Token::Operator(Operator::Star),
                Token::Operator(Operator::StarEquals),
                Token::Operator(Operator::Slash),
                Token::Operator(Operator::SlashEquals),
            ])
        );
    }

    #[test]
    fn test_unicode_identifiers() {
        assert_eq!(
            tokenize("let Δt = 0.01"),
            Ok(vec![
                Token::Keyword(Keyword::Let),
                Token::Identifier(Identifier("Δt".to_string())),
                Token::Operator(Operator::Equals),
                Token::Number(NumericLiteral::Decimal("0.01".to_string())),
            ])
        );
    }

    #[test]
    fn test_leading_decimal() {
        assert_eq!(
            tokenize(".5"),
            Err(SoraError::InvalidNumber(".5".to_string()))
        );
    }

    #[test]
    fn test_trailing_decimal() {
        assert_eq!(
            tokenize("5."),
            Err(SoraError::InvalidNumber("5.".to_string()))
        );
    }

    #[test]
    fn test_multiple_decimals() {
        assert_eq!(
            tokenize("1.2.3"),
            Err(SoraError::InvalidNumber("1.2.3".to_string()))
        );
    }

    #[test]
    fn test_invalid_character() {
        assert_eq!(tokenize("2 @ 3"), Err(SoraError::UnexpectedCharacter('@')));
    }
}
