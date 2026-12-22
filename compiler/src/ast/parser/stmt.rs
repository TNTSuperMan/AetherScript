use crate::{
    ast::{
        AstError,
        expr::Expr,
        parser::Parser,
        stmt::{Block, If, Stmt, While},
    },
    err,
    lexer::{Symbol, Token, TokenKind, WordSymbol},
    next_tok,
};

impl Parser for Block {
    fn parse<I: Iterator<Item = Token>>(
        iter: &mut std::iter::Peekable<I>,
    ) -> Result<Self, AstError> {
        next_tok!(iter, TokenKind::Symbol(Symbol::OpenBrace) => {})?;
        let mut stmts = vec![];
        if let Some(Token {
            kind: TokenKind::Symbol(Symbol::CloseBrace),
            ..
        }) = iter.peek()
        {
            iter.next();
            return Ok(Block { stmts, val: None });
        }
        loop {
            let stmt = Stmt::parse(iter)?;
            match iter.peek().ok_or_else(AstError::eof)?.tuple() {
                (_, TokenKind::Symbol(Symbol::CloseBrace)) => {
                    iter.next();
                    return Ok(if let Stmt::Expr(expr) = stmt {
                        Block {
                            stmts,
                            val: Some(expr),
                        }
                    } else {
                        stmts.push(stmt);
                        Block { stmts, val: None }
                    });
                }
                (_, TokenKind::Symbol(Symbol::Semi)) => {
                    iter.next();
                    stmts.push(stmt);
                }
                (at, t) => return err!(at, "unknown token: {t:?} (during block)"),
            }
        }
    }
}

impl Parser for Stmt {
    fn parse<I: Iterator<Item = Token>>(
        iter: &mut std::iter::Peekable<I>,
    ) -> Result<Self, AstError> {
        match iter.peek().ok_or_else(AstError::eof)?.kind {
            TokenKind::WordSymbol(WordSymbol::If) => {
                iter.next();
                let condition = Expr::parse(iter)?;
                let then = Block::parse(iter)?;
                let elses = if iter
                    .peek()
                    .is_some_and(|t| t.kind == TokenKind::WordSymbol(WordSymbol::Else))
                {
                    iter.next();
                    Some(Block::parse(iter)?)
                } else {
                    None
                };
                Ok(Stmt::If(If {
                    condition,
                    then,
                    elses,
                }))
            }
            TokenKind::WordSymbol(WordSymbol::While) => {
                iter.next();
                Ok(Stmt::While(While {
                    condition: Expr::parse(iter)?,
                    body: Block::parse(iter)?,
                }))
            }
            _ => Ok(Stmt::Expr(Expr::parse(iter)?)),
        }
    }
}
