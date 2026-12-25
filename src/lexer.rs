use crate::token::{Delimiter, Identifier, Keyword, NumericLiteral, Operator, Token};
use crate::SoraError;
use std::iter::Peekable;
use std::str::Chars;

fn scan_number(first: char, chars: &mut Peekable<Chars<'_>>) -> Result<Token, SoraError> {
    let mut number = String::from(first);
    while let Some(&c) = chars.peek() {
        match c {
            c if c.is_ascii_digit() => {
                number.push(c);
                chars.next();
            }
            '.' => {
                if number.contains('.') {
                    return Err(SoraError::InvalidNumber(number.to_string()));
                }

                number.push(c);
                chars.next();
            }
            _ => break,
        }
    }

    if number.ends_with('.') {
        return Err(SoraError::InvalidNumber(
            "Decimal numbers must finish with a digit e.g. 5.0".to_string(),
        ));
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

fn scan_symbol(c: char) -> Result<Token, SoraError> {
    match c {
        '+' => Ok(Token::Operator(Operator::Plus)),
        '-' => Ok(Token::Operator(Operator::Minus)),
        '*' => Ok(Token::Operator(Operator::Star)),
        '/' => Ok(Token::Operator(Operator::Slash)),
        '=' => Ok(Token::Operator(Operator::Equals)),

        '(' => Ok(Token::Delimiter(Delimiter::LeftParen)),
        ')' => Ok(Token::Delimiter(Delimiter::RightParen)),

        '.' => Err(SoraError::InvalidNumber(
            "Expected a digit before a decimal".to_string(),
        )),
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
            c if c.is_alphabetic() || c == '_' => scan_identifier(c, &mut chars)?,
            _ => scan_symbol(c)?,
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
            Err(SoraError::InvalidNumber(
                "Expected a digit before a decimal".to_string()
            ))
        );
    }

    #[test]
    fn test_trailing_decimal() {
        assert_eq!(
            tokenize("5."),
            Err(SoraError::InvalidNumber(
                "Decimal numbers must finish with a digit e.g. 5.0".to_string()
            ))
        );
    }

    #[test]
    fn test_multiple_decimals() {
        assert_eq!(
            tokenize("1.2.3"),
            Err(SoraError::InvalidNumber("1.2".to_string()))
        );
    }

    #[test]
    fn test_invalid_character() {
        assert_eq!(tokenize("2 @ 3"), Err(SoraError::UnexpectedCharacter('@')));
    }
}
