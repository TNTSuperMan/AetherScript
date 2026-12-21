use crate::{
    ast::{
        AstError,
        expr::Expr,
        parser::Parser,
        stmt::{Block, If, Stmt, While},
    },
    lexer::{Symbol, Token, TokenKind, WordSymbol},
    next_tok,
};

impl Parser for Block {
    fn parse<I: Iterator<Item = Token>>(
        iter: &mut std::iter::Peekable<I>,
    ) -> Result<Self, AstError> {
        next_tok!(iter, TokenKind::Symbol(Symbol::OpenBrace) => {})?;
        let mut stmts = vec![];
        loop {
            if let Some(Token {
                kind: TokenKind::Symbol(Symbol::CloseBrace),
                ..
            }) = iter.peek()
            {
                iter.next();
                break Ok(Block { stmts });
            } else {
                stmts.push(Stmt::parse(iter)?);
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
                Ok(Stmt::If(If {
                    condition: Expr::parse(iter)?,
                    then: Block::parse(iter)?,
                    elses: None, // TODO: else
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
