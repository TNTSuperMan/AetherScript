use crate::{
    ast::{
        AstError,
        expr::{AssignKind, AssignTarget, Expr, UnaryExprKind},
        parser::{Parser, parse_multi_tok},
    },
    err,
    lexer::{Symbol, TokenKind},
    next_tok,
};

impl Parser for Expr {
    fn parse<I: Iterator<Item = crate::lexer::Token>>(
        iter: &mut std::iter::Peekable<I>,
    ) -> Result<Self, AstError> {
        let mut expr = match next_tok!(iter)? {
            (_, TokenKind::Literal(literal)) => Expr::Literal(literal),
            (_, TokenKind::Identifier(id)) => Expr::Identifier(id),
            (_, TokenKind::Symbol(Symbol::Bang)) => {
                return Ok(Expr::Unary {
                    kind: UnaryExprKind::BoolNot,
                    expr: Box::new(Expr::parse(iter)?),
                });
            }
            (_, TokenKind::Symbol(Symbol::Tilde)) => {
                return Ok(Expr::Unary {
                    kind: UnaryExprKind::BitNot,
                    expr: Box::new(Expr::parse(iter)?),
                });
            }
            (at, t) => return err!(at, "unknown or unimplemented token: {t:?} (while expr)"),
        };
        while let Some(tok) = iter.peek() {
            match tok.kind {
                TokenKind::Symbol(Symbol::OpenParen) => {
                    iter.next();
                    let args =
                        parse_multi_tok(iter, Expr::parse, Symbol::Comma, Symbol::CloseParen)?;
                    expr = Expr::Call {
                        callee: Box::new(expr),
                        args,
                    };
                }
                TokenKind::Symbol(Symbol::Dot) => {
                    iter.next();
                    let (_, name) = next_tok!(iter, TokenKind::Identifier(id) => id)?;
                    expr = Expr::Member {
                        object: Box::new(expr),
                        name,
                    };
                }
                TokenKind::Symbol(Symbol::OpenBracket) => {
                    iter.next();
                    let key = Expr::parse(iter)?;
                    next_tok!(iter, TokenKind::Symbol(Symbol::CloseBracket) => {})?;
                    expr = Expr::Index {
                        array: Box::new(expr),
                        key: Box::new(key),
                    };
                }
                TokenKind::Symbol(Symbol::Eq) => {
                    let at = tok.at;
                    iter.next();
                    let value = Expr::parse(iter)?;
                    let target = match expr {
                        Expr::Identifier(id) => AssignTarget::Identifier(id),
                        Expr::Member { object, name } => AssignTarget::Member { object, name },
                        Expr::Index { array, key } => AssignTarget::Index { array, key },
                        _ => return err!(at, "cannot assign to {expr:?}"),
                    };
                    return Ok(Expr::Assign {
                        target,
                        value: Box::new(value),
                        kind: AssignKind::Normal,
                    });
                }
                _ => {
                    return Ok(expr);
                }
            }
        }
        Ok(expr)
    }
}
