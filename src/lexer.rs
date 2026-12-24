use crate::token::{Delimiter, Identifier, Keyword, Operator, Token};
use std::iter::Peekable;
use std::str::Chars;

fn scan_number(first: char, chars: &mut Peekable<Chars<'_>>) -> Token {
    let mut number = String::from(first);

    while let Some(&c) = chars.peek() {
        match c {
            c if c.is_ascii_digit() => {
                number.push(c);
                chars.next();
            }
            '.' => {
                if number.contains('.') {
                    panic!("Multiple decimal points in number");
                }

                number.push(c);
                chars.next();
            }
            _ => break,
        }
    }

    if number.ends_with('.') {
        panic!("Expected a digit after decimal point");
    }

    Token::Number(number.parse::<f64>().unwrap())
}

fn scan_identifier(first: char, chars: &mut Peekable<Chars<'_>>) -> Token {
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
        "let" => Token::Keyword(Keyword::Let),
        _ => Token::Identifier(Identifier(identifier)),
    }
}

fn scan_symbol(c: char) -> Token {
    match c {
        '+' => Token::Operator(Operator::Plus),
        '-' => Token::Operator(Operator::Minus),
        '*' => Token::Operator(Operator::Star),
        '/' => Token::Operator(Operator::Slash),
        '=' => Token::Operator(Operator::Equals),

        '(' => Token::Delimiter(Delimiter::LeftParen),
        ')' => Token::Delimiter(Delimiter::RightParen),

        '.' => panic!("Expected a digit before decimal point"),
        _ => panic!("Unexpected character: {:?}", c),
    }
}

pub(crate) fn tokenize(source: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = source.chars().peekable();

    while let Some(c) = chars.next() {
        let token = match c {
            c if c.is_whitespace() => continue,
            c if c.is_ascii_digit() => scan_number(c, &mut chars),
            c if c.is_alphabetic() || c == '_' => {
                scan_identifier(c, &mut chars)
            }
            _ => scan_symbol(c),
        };

        tokens.push(token);
    }

    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_number() {
        assert_eq!(
            tokenize("12.5"),
            vec![Token::Number(12.5)]
        );
    }

    #[test]
    fn test_variable_tokens() {
        assert_eq!(
            tokenize("let mass12 = 2.5"),
            vec![
                Token::Keyword(Keyword::Let),
                Token::Identifier(Identifier("mass12".to_string())),
                Token::Operator(Operator::Equals),
                Token::Number(2.5),
            ]
        );
    }

    #[test]
    fn test_keyword_boundaries() {
        assert_eq!(
            tokenize("let letter letdown"),
            vec![
                Token::Keyword(Keyword::Let),
                Token::Identifier(Identifier("letter".to_string())),
                Token::Identifier(Identifier("letdown".to_string())),
            ]
        );
    }

    #[test]
    fn test_identifier_boundaries() {
        assert_eq!(
            tokenize("mass+2"),
            vec![
                Token::Identifier(Identifier("mass".to_string())),
                Token::Operator(Operator::Plus),
                Token::Number(2.0),
            ]
        );
    }

    #[test]
    fn test_unicode_identifiers() {
        assert_eq!(
            tokenize("let Δt = 0.01"),
            vec![
                Token::Keyword(Keyword::Let),
                Token::Identifier(Identifier("Δt".to_string())),
                Token::Operator(Operator::Equals),
                Token::Number(0.01),
            ]
        );
    }

    #[test]
    #[should_panic(expected = "Expected a digit before decimal point")]
    fn test_leading_decimal() {
        tokenize(".5");
    }

    #[test]
    #[should_panic(expected = "Expected a digit after decimal point")]
    fn test_trailing_decimal() {
        tokenize("5.");
    }

    #[test]
    #[should_panic(expected = "Multiple decimal points in number")]
    fn test_multiple_decimals() {
        tokenize("1.2.3");
    }

    #[test]
    #[should_panic(expected = "Unexpected character")]
    fn test_invalid_character() {
        tokenize("2 @ 3");
    }
}
