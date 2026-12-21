use crate::{
    ast::{AstError, expr::Expr, parser::Parser},
    lexer::TokenKind,
    next_tok,
};

impl Parser for Expr {
    fn parse<I: Iterator<Item = crate::lexer::Token>>(
        iter: &mut std::iter::Peekable<I>,
    ) -> Result<Self, AstError> {
        match next_tok!(iter)?.1 {
            TokenKind::Literal(literal) => Ok(Expr::Literal(literal)),
            _ => AstError::todo("another expr"),
        }
    }
}
