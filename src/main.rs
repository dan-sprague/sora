use std::iter::Peekable;
use std::str::Chars;
use std::collections::HashMap;
// ============================================================
// Tokens
// ============================================================

#[derive(Debug, PartialEq)]
enum Token {
    Number(f64),
    Identifier(String),
    Keyword(Keyword),
    Operator(Operator),
    Delimiter(Delimiter),
}

#[derive(Debug, PartialEq)]
enum Keyword {
    Let,
}

#[derive(Debug, PartialEq)]
enum Operator {
    Plus,
    Minus,
    Star,
    Slash,
    Equals,
}

#[derive(Debug, PartialEq)]
enum Delimiter {
    LeftParen,
    RightParen,
}

// ============================================================
// Abstract syntax tree
// ============================================================

#[derive(Debug)]
enum Expr {
    Number(f64),
    Add(Box<Expr>, Box<Expr>),
    Subtract(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
    Divide(Box<Expr>, Box<Expr>),
    Variable(String)

}

#[derive(Debug)]
enum Statement {
    Let {
        name: String,
        value: Expr
    },
    Expression(Expr)
}


// ============================================================
// Lexer
// ============================================================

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
        _ => Token::Identifier(identifier),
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

fn tokenize(source: &str) -> Vec<Token> {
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

// ============================================================
// Parser
// ============================================================

fn parse_primary(tokens: &[Token], pos: &mut usize) -> Expr {
    match tokens.get(*pos) {
        Some(Token::Number(n)) => {
            *pos += 1;
            Expr::Number(*n)
        }

        Some(Token::Delimiter(Delimiter::LeftParen)) => {
            *pos += 1;

            let expr = parse_expression(tokens, pos);

            match tokens.get(*pos) {
                Some(Token::Delimiter(Delimiter::RightParen)) => {
                    *pos += 1;
                }
                _ => panic!("Expected closing parenthesis"),
            }

            expr
        }

        Some(Token::Identifier(s)) => {
            *pos += 1;
            Expr::Variable(s.clone())
        }

        _ => panic!("Expected a primary expression"),
    }
}

fn parse_term(tokens: &[Token], pos: &mut usize) -> Expr {
    let mut left = parse_primary(tokens, pos);

    loop {
        match tokens.get(*pos) {
            Some(Token::Operator(Operator::Star)) => {
                *pos += 1;
                let right = parse_primary(tokens, pos);

                left = Expr::Multiply(
                    Box::new(left),
                    Box::new(right),
                );
            }

            Some(Token::Operator(Operator::Slash)) => {
                *pos += 1;
                let right = parse_primary(tokens, pos);

                left = Expr::Divide(
                    Box::new(left),
                    Box::new(right),
                );
            }

            _ => break,
        }
    }

    left
}

fn parse_expression(tokens: &[Token], pos: &mut usize) -> Expr {
    let mut left = parse_term(tokens, pos);

    loop {
        match tokens.get(*pos) {
            Some(Token::Operator(Operator::Plus)) => {
                *pos += 1;
                let right = parse_term(tokens, pos);

                left = Expr::Add(
                    Box::new(left),
                    Box::new(right),
                );
            }

            Some(Token::Operator(Operator::Minus)) => {
                *pos += 1;
                let right = parse_term(tokens, pos);

                left = Expr::Subtract(
                    Box::new(left),
                    Box::new(right),
                );
            }

            _ => break,
        }
    }

    left
}

fn parse_statement(tokens: &[Token]) -> Statement {
    
}

fn parse(tokens: &[Token]) -> Expr {
    let mut pos = 0;
    let expr = parse_expression(tokens, &mut pos);

    if pos != tokens.len() {
        panic!("Invalid expression.");
    }

    expr
}

// ============================================================
// Evaluator
// ============================================================

fn evaluate(env: &HashMap<String,f64>,expr: &Expr) -> f64 {
    match expr {
        Expr::Number(n) => *n,
        Expr::Add(left, right) => evaluate(env,left) + evaluate(env,right),
        Expr::Subtract(left, right) => evaluate(env,left) - evaluate(env,right),
        Expr::Multiply(left, right) => evaluate(env,left) * evaluate(env,right),
        Expr::Divide(left, right) => evaluate(env,left) / evaluate(env,right),
        Expr::Variable(name) => match env.get(name) {
            Some(value) => *value,
            None => panic!("Undefined variable: {}", name),
        },
    }
}

// ============================================================
// Interpreter
// ============================================================

fn interpret(env: &HashMap<String,f64>,source: &str) -> f64 {
    let tokens = tokenize(source);
    let expr = parse(&tokens);


    evaluate(env,&expr)
}

fn main() {
    let env: HashMap<String,f64> = HashMap::new();
    println!("{}", interpret(&env,"2 + 3 * 4"));
    println!("{:?}", tokenize("let mass12 = 2.5"));
}

// ============================================================
// Tests
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn interpret_expression(source: &str) -> f64 {
        interpret(&HashMap::new(), source)
    }

    // Lexer tests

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
                Token::Identifier("mass12".to_string()),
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
                Token::Identifier("letter".to_string()),
                Token::Identifier("letdown".to_string()),
            ]
        );
    }

    #[test]
    fn test_identifier_boundaries() {
        assert_eq!(
            tokenize("mass+2"),
            vec![
                Token::Identifier("mass".to_string()),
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
                Token::Identifier("Δt".to_string()),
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

    // Interpreter tests

    #[test]
    fn test_precedence() {
        assert_eq!(interpret_expression("2 + 3 * 4"), 14.0);
    }

    #[test]
    fn test_associativity() {
        assert_eq!(interpret_expression("8 / 4 / 2"), 1.0);
        assert_eq!(interpret_expression("8 - 3 - 2"), 3.0);
    }

    #[test]
    fn test_parentheses() {
        assert_eq!(interpret_expression("(2 + 3) * 4"), 20.0);
        assert_eq!(interpret_expression("2 * (3 + 4)"), 14.0);
    }

    #[test]
    fn test_nested_parentheses() {
        assert_eq!(interpret_expression("2 * (3 + (4 * 5))"), 46.0);
        assert_eq!(interpret_expression("((2 + 3) * (4 - 1))"), 15.0);
        assert_eq!(interpret_expression("(((2)))"), 2.0);
    }

    // Variable tests

    #[test]
    fn test_variable_expression() {
        let mut env = HashMap::new();
        env.insert("mass".to_string(), 5.0);
        env.insert("velocity".to_string(), 10.0);

        assert_eq!(interpret(&env, "mass * velocity + 2"), 52.0);
    }

    #[test]
    #[should_panic(expected = "Undefined variable: mass")]
    fn test_undefined_variable() {
        interpret(&HashMap::new(), "mass * 2");
    }

    // Syntax error tests

    #[test]
    #[should_panic(expected = "Expected a primary expression")]
    fn test_missing_operand() {
        interpret_expression("2 +");
    }

    #[test]
    #[should_panic(expected = "Expected closing parenthesis")]
    fn test_missing_rightparen() {
        interpret_expression("(2 + 3");
    }

    #[test]
    #[should_panic(expected = "Expected a primary expression")]
    fn test_front_rightparen() {
        interpret_expression(")2 + 3");
    }

    #[test]
    #[should_panic(expected = "Invalid expression.")]
    fn test_dangling_rightparen() {
        interpret_expression("2 + 3)");
    }

    #[test]
    #[should_panic(expected = "Invalid expression.")]
    fn test_trailing_tokens() {
        interpret_expression("2 + 3 4");
    }

    #[test]
    #[should_panic(expected = "Expected a primary expression")]
    fn test_empty_input() {
        interpret_expression("");
    }
}