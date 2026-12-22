use crate::{
    ast::{
        AstError,
        expr::{Expr, UnaryExprKind},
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
        let expr = match next_tok!(iter)? {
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
        if iter
            .peek()
            .is_some_and(|tok| tok.kind == TokenKind::Symbol(Symbol::OpenParen))
        {
            iter.next();
            let args = parse_multi_tok(iter, Expr::parse, Symbol::Comma, Symbol::CloseParen)?;
            Ok(Expr::Call {
                callee: Box::new(expr),
                args,
            })
        } else {
            Ok(expr)
        }
    }
}
