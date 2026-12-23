#[derive(Debug,PartialEq)]
enum Token {
    Number(f64),
    Plus,
    Minus,
    Star,
    Slash,
    LeftParen,
    RightParen
}

#[derive(Debug)]
enum Expr {
    Number(f64),
    Add(Box<Expr>,Box<Expr>),
    Subtract(Box<Expr>,Box<Expr>),
    Multiply(Box<Expr>,Box<Expr>),
    Divide(Box<Expr>,Box<Expr>),
}

fn finish_number(number_buffer: &mut String,tokens: &mut Vec<Token>) {
     if number_buffer.ends_with('.') {
               panic!("Expected a digit after decimal point");
        }
    let value = number_buffer.parse::<f64>().unwrap();
    tokens.push(Token::Number(value));
    number_buffer.clear()
}

fn tokenize(source: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut seen_decimal = false;
    let mut number_buffer = String::new();

    for c in source.chars() {

        if !number_buffer.is_empty() && !c.is_ascii_digit() && c != '.' {
            finish_number(&mut number_buffer, &mut tokens);
            seen_decimal=false;
        }
        match c {
            c if c.is_ascii_digit() => {
                number_buffer.push(c);
            }
            '+' => tokens.push(Token::Plus),
            '.' if !seen_decimal && !number_buffer.is_empty() => {
                number_buffer.push(c);
                seen_decimal = true;
                }
            '.' if number_buffer.is_empty() => {
                panic!("Expected a digit before decimal point");
            }
            '.' => {
                panic!("Multiple decimal points in number");
                }
            '(' => tokens.push(Token::LeftParen),
            ')' => tokens.push(Token::RightParen),
            '-' => tokens.push(Token::Minus),
            '*' => tokens.push(Token::Star),
            '/' => tokens.push(Token::Slash),
            c if c.is_whitespace()=> (),
            _ => panic!("Unexpected character: {:?}", c),
        }

    }
    if !number_buffer.is_empty() {
        finish_number(&mut number_buffer, &mut tokens);
    }
    return tokens 
}

fn main() {
    let tokens = tokenize("2 + ");
    let mut pos = 0;
    let expr = parse_expression(&tokens, &mut pos);
    if pos != tokens.len() {
        panic!("Invalid expression.")
    }

    println!("{:#?}", expr);
    println!("Position: {}", pos);
    println!("Result: {}", evaluate(&expr));

}

fn evaluate(expr: &Expr) -> f64 {
    match expr {
        Expr::Number(n) => *n,
        Expr::Add(left,right) => {
            evaluate(left) + evaluate(right)
        }
        Expr::Subtract(left,right ) => {
            evaluate(left) - evaluate(right)
        }
        Expr::Multiply(left,right, ) => {
            evaluate(left) * evaluate(right)
        }
        Expr::Divide(left,right, ) => {
            evaluate(left) / evaluate(right)
        }
    }
}


fn parse_primary(tokens: &[Token], pos: &mut usize) -> Expr {
    match tokens.get(*pos) {
        Some(Token::Number(n)) => {
            *pos += 1;
             Expr::Number(*n)
        }
        Some(Token::LeftParen) => {
            *pos +=1;
            let expr = parse_expression(tokens, pos);
            match tokens.get(*pos) {
                Some(Token::RightParen) => *pos += 1,
                _ => panic!("Expected closing parenthesis"),
            }
            expr
            }
        _ => panic!("Expected a primary expression"),
    }
}

fn parse_term(tokens: &[Token],pos: &mut usize) -> Expr {
    let mut left = parse_primary(tokens, pos);
    while *pos < tokens.len() {
        match &tokens[*pos] {
            Token::Star => {
                *pos += 1;
                let right = parse_primary(tokens, pos);
                left = Expr::Multiply(Box::new(left),Box::new(right));
            }
            Token::Slash => {
                *pos += 1;
                let right = parse_primary(tokens, pos);
                left = Expr::Divide(Box::new(left),Box::new(right));
            }
            _ => break
        }
    }
    left
}

fn parse_expression(tokens: &[Token], pos: &mut usize) -> Expr {
    let mut left = parse_term(tokens, pos);
    while *pos < tokens.len() {
        match &tokens[*pos] {
            Token::Plus => {
                *pos += 1;
                let right = parse_term(tokens,pos);
                left = Expr::Add(Box::new(left),Box::new(right));
            }
            Token::Minus => {
                *pos += 1;
                let right = parse_term(tokens,pos);
                left = Expr::Subtract(Box::new(left),Box::new(right));
            }
            _ => break,
        }
    }
    left 
}

#[test]
fn test_number() {
    let tokens = tokenize("12.5");
    assert_eq!(tokens.len(),1);
    assert_eq!(tokens[0], Token::Number(12.5));
}