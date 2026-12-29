use crate::{
    ast::{
        AstError,
        expr::{AssignKind, AssignTarget, Expr, UnaryExprKind},
        parser::Parser,
    },
    err,
    lexer::{Symbol, TokenKind},
    next,
};

impl Parser for Expr {
    fn parse<I: super::helper::LexIter>(
        iter: &mut super::helper::LexHelper<I>,
    ) -> Result<Self, AstError> {
        let mut expr = match iter.next()? {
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
        loop {
            match iter.peek()? {
                (_, TokenKind::Symbol(Symbol::OpenParen)) => {
                    iter.take_one();
                    let args = Expr::parse_multi(iter, Symbol::Comma, Symbol::CloseParen)?;
                    expr = Expr::Call {
                        callee: Box::new(expr),
                        args,
                    };
                }
                (_, TokenKind::Symbol(Symbol::Dot)) => {
                    iter.take_one();
                    let (_, name) = next!(iter, TokenKind::Identifier(id) => id)?;
                    expr = Expr::Member {
                        object: Box::new(expr),
                        name,
                    };
                }
                (_, TokenKind::Symbol(Symbol::OpenBracket)) => {
                    iter.take_one();
                    let key = Expr::parse(iter)?;
                    next!(iter, TokenKind::Symbol(Symbol::CloseBracket) => {})?;
                    expr = Expr::Index {
                        array: Box::new(expr),
                        key: Box::new(key),
                    };
                }
                (at, TokenKind::Symbol(Symbol::Eq)) => {
                    iter.take_one();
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
