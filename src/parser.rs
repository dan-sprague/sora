use crate::ast::{BinaryOp, Expr, Statement};
use crate::err::SoraError;
use crate::token::{Delimiter, Keyword, Operator, Token};

fn parse_primary(tokens: &[Token], pos: &mut usize) -> Result<Expr, SoraError> {
    match tokens.get(*pos) {
        Some(Token::Number(n)) => {
            *pos += 1;
            Ok(Expr::Number(n.clone()))
        }

        Some(Token::Delimiter(Delimiter::LeftParen)) => {
            *pos += 1;

            let expr = parse_expression(tokens, pos)?;

            match tokens.get(*pos) {
                Some(Token::Delimiter(Delimiter::RightParen)) => {
                    *pos += 1;
                    Ok(())
                }
                _ => Err(SoraError::ExpectedClosingParenthesis),
            }?;

            Ok(expr)
        }

        Some(Token::Identifier(s)) => {
            *pos += 1;
            Ok(Expr::Variable(s.clone()))
        }

        _ => Err(SoraError::ExpectedExpression),
    }
}

fn parse_term(tokens: &[Token], pos: &mut usize) -> Result<Expr, SoraError> {
    let mut left = parse_primary(tokens, pos)?;

    loop {
        match tokens.get(*pos) {
            Some(Token::Operator(Operator::Star)) => {
                *pos += 1;
                let right = parse_primary(tokens, pos)?;

                left = Expr::Binary {
                    op: BinaryOp::Multiply,
                    left: Box::new(left),
                    right: Box::new(right),
                }
            }

            Some(Token::Operator(Operator::Slash)) => {
                *pos += 1;
                let right = parse_primary(tokens, pos)?;

                left = Expr::Binary {
                    op: BinaryOp::Divide,
                    left: Box::new(left),
                    right: Box::new(right),
                }
            }

            _ => break,
        }
    }

    Ok(left)
}

fn parse_expression(tokens: &[Token], pos: &mut usize) -> Result<Expr, SoraError> {
    let mut left = parse_term(tokens, pos)?;

    loop {
        match tokens.get(*pos) {
            Some(Token::Operator(Operator::Plus)) => {
                *pos += 1;
                let right = parse_term(tokens, pos)?;

                left = Expr::Binary {
                    op: BinaryOp::Add,
                    left: Box::new(left),
                    right: Box::new(right),
                }
            }

            Some(Token::Operator(Operator::Minus)) => {
                *pos += 1;
                let right = parse_term(tokens, pos)?;

                left = Expr::Binary {
                    op: BinaryOp::Subtract,
                    left: Box::new(left),
                    right: Box::new(right),
                }
            }

            _ => break,
        }
    }

    Ok(left)
}

pub(crate) fn parse_statement(tokens: &[Token], pos: &mut usize) -> Result<Statement, SoraError> {
    match tokens.get(*pos) {
        Some(Token::Keyword(Keyword::Let)) => {
            *pos += 1;

            let name = match tokens.get(*pos) {
                Some(Token::Identifier(s)) => {
                    *pos += 1;
                    s.clone()
                }
                _ => return Err(SoraError::ExpectedIdentifier),
            };

            match tokens.get(*pos) {
                Some(Token::Operator(Operator::Equals)) => {
                    *pos += 1;
                    let expr = parse_expression(tokens, pos)?;
                    Ok(Statement::Let { name, value: expr })
                }
                _ => Err(SoraError::ExpectedEquals),
            }
        }

        Some(Token::Identifier(name))
            if tokens.get(*pos + 1) == Some(&Token::Operator(Operator::Equals)) =>
        {
            *pos += 2;
            let value = parse_expression(tokens, pos)?;
            Ok(Statement::Assignment {
                name: name.clone(),
                value,
            })
        }

        Some(
            Token::Number(_)
            | Token::Identifier(_) // identifiers not followed by `=`
            | Token::Operator(_)
            | Token::Delimiter(_),
        )
        | None => {
            let expr = parse_expression(tokens, pos)?;
            Ok(Statement::Expression(expr))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::BinaryOp;
    use crate::lexer::tokenize;
    use crate::token::{Identifier, NumericLiteral};

    fn integer(s: &str) -> Expr {
        Expr::Number(NumericLiteral::Integer(s.to_string()))
    }

    fn binary(op: BinaryOp, left: Expr, right: Expr) -> Expr {
        Expr::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        }
    }

    #[test]
    fn test_let_statement() {
        let tokens = tokenize("let mass = 2 + 3 * 4").unwrap();
        let mut pos = 0;
        let statement = parse_statement(&tokens, &mut pos).unwrap();

        assert_eq!(
            statement,
            Statement::Let {
                name: Identifier("mass".to_string()),
                value: binary(
                    BinaryOp::Add,
                    integer("2"),
                    binary(BinaryOp::Multiply, integer("3"), integer("4")),
                ),
            }
        );
        assert_eq!(pos, tokens.len());
    }

    #[test]
    fn test_assignment_statement() {
        let tokens = tokenize("mass = mass + 1").unwrap();
        let mut pos = 0;
        assert_eq!(
            parse_statement(&tokens, &mut pos).unwrap(),
            Statement::Assignment {
                name: Identifier("mass".to_string()),
                value: binary(
                    BinaryOp::Add,
                    Expr::Variable(Identifier("mass".to_string())),
                    integer("1"),
                ),
            }
        );
        assert_eq!(pos, tokens.len());
    }

    #[test]
    fn test_expression_statement() {
        let tokens = tokenize("mass * 4").unwrap();
        let mut pos = 0;
        assert_eq!(
            parse_statement(&tokens, &mut pos).unwrap(),
            Statement::Expression(binary(
                BinaryOp::Multiply,
                Expr::Variable(Identifier("mass".to_string())),
                integer("4"),
            ))
        );
        assert_eq!(pos, tokens.len());
    }

    #[test]
    fn test_statement_shared_cursor() {
        // Test cursor reuse only; statement separator rules are not implemented.
        let tokens = tokenize("let mass = 5\nlet velocity = 10").unwrap();
        let mut pos = 0;
        assert_eq!(
            parse_statement(&tokens, &mut pos).unwrap(),
            Statement::Let {
                name: Identifier("mass".to_string()),
                value: integer("5"),
            }
        );
        assert_eq!(pos, 4);
        assert_eq!(
            parse_statement(&tokens, &mut pos).unwrap(),
            Statement::Let {
                name: Identifier("velocity".to_string()),
                value: integer("10"),
            }
        );
        assert_eq!(pos, tokens.len());
    }

    #[test]
    fn test_let_missing_identifier() {
        let mut pos = 0;
        assert!(matches!(
            parse_statement(&tokenize("let = 5").unwrap(), &mut pos),
            Err(SoraError::ExpectedIdentifier)
        ));
    }

    #[test]
    fn test_let_missing_equals() {
        let mut pos = 0;
        assert!(matches!(
            parse_statement(&tokenize("let mass 5").unwrap(), &mut pos),
            Err(SoraError::ExpectedEquals)
        ));
    }

    #[test]
    fn test_let_missing_initializer() {
        let mut pos = 0;
        assert!(matches!(
            parse_statement(&tokenize("let mass =").unwrap(), &mut pos),
            Err(SoraError::ExpectedExpression)
        ));
    }
}
