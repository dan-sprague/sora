use crate::ast::{BinaryOp, Expr, Statement};
use crate::err::SoraError;
use crate::token::{Delimiter, Keyword, Operator, Token};

/// The source text of the token at `pos`, or `None` at the end of the input.
fn text_at(tokens: &[Token], pos: usize) -> Option<String> {
    tokens.get(pos).map(Token::to_string)
}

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
                _ => Err(SoraError::ExpectedClosingParenthesis {
                    found: text_at(tokens, *pos),
                }),
            }?;

            Ok(expr)
        }

        Some(Token::Identifier(s)) => {
            *pos += 1;
            Ok(Expr::Variable(s.clone()))
        }

        _ => Err(SoraError::ExpectedExpression {
            after: pos.checked_sub(1).and_then(|prev| text_at(tokens, prev)),
            found: text_at(tokens, *pos),
        }),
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
        // Variable declaration
        Some(Token::Keyword(Keyword::Let)) => {
            *pos += 1;

            let name = match tokens.get(*pos) {
                Some(Token::Identifier(s)) => {
                    *pos += 1;
                    s.clone()
                }
                _ => {
                    return Err(SoraError::ExpectedIdentifier {
                        found: text_at(tokens, *pos),
                    })
                }
            };

            match tokens.get(*pos) {
                Some(Token::Operator(Operator::Equals)) => {
                    *pos += 1;
                    let expr = parse_expression(tokens, pos)?;
                    Ok(Statement::Let { name, value: expr })
                }
                _ => Err(SoraError::ExpectedEquals {
                    name: name.0,
                    found: text_at(tokens, *pos),
                }),
            }
        }

        // Ordinary assignment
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

        // Compound assignment
        Some(Token::Identifier(name))
            if matches!(
                tokens.get(*pos + 1),
                Some(Token::Operator(
                    Operator::PlusEquals
                        | Operator::MinusEquals
                        | Operator::StarEquals
                        | Operator::SlashEquals
                ))
            ) =>
        {
            let op = match tokens.get(*pos + 1) {
                Some(Token::Operator(Operator::PlusEquals)) => BinaryOp::Add,
                Some(Token::Operator(Operator::MinusEquals)) => BinaryOp::Subtract,
                Some(Token::Operator(Operator::StarEquals)) => BinaryOp::Multiply,
                Some(Token::Operator(Operator::SlashEquals)) => BinaryOp::Divide,
                _ => unreachable!(),
            };

            *pos += 2;
            let value = parse_expression(tokens, pos)?;

            Ok(Statement::CompoundAssignment {
                name: name.clone(),
                op,
                value,
            })
        }

        // Expression fallback
        Some(
            Token::Number(_) | Token::Identifier(_) | Token::Operator(_) | Token::Delimiter(_),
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
            Err(SoraError::ExpectedIdentifier { found: Some(f) }) if f == "="
        ));
    }
    #[test]
    fn test_compound_assignment() {
        let tokens = tokenize("x += 2").unwrap();
        let mut pos = 0;

        let stmt = parse_statement(&tokens, &mut pos).unwrap();

        assert_eq!(
            stmt,
            Statement::CompoundAssignment {
                name: Identifier("x".to_string()),
                op: BinaryOp::Add,
                value: Expr::Number(NumericLiteral::Integer("2".to_string())),
            }
        );

        assert_eq!(pos, tokens.len());
    }

    #[test]
    fn test_let_missing_equals() {
        let mut pos = 0;
        assert!(matches!(
            parse_statement(&tokenize("let mass 5").unwrap(), &mut pos),
            Err(SoraError::ExpectedEquals { name, found: Some(f) }) if name == "mass" && f == "5"
        ));
    }

    #[test]
    fn test_let_missing_initializer() {
        let mut pos = 0;
        assert!(matches!(
            parse_statement(&tokenize("let mass =").unwrap(), &mut pos),
            Err(SoraError::ExpectedExpression { after: Some(a), found: None }) if a == "="
        ));
    }
}
