use crate::{
    ast::{
        AstError,
        expr::Expr,
        parser::Parser,
        stmt::{Block, If, Stmt, While},
    },
    err,
    lexer::{Symbol, Token, TokenKind, WordSymbol},
    next,
};

impl Parser for Block {
    fn parse<I: super::helper::LexIter>(
        iter: &mut super::helper::LexHelper<I>,
    ) -> Result<Self, AstError> {
        next!(iter, TokenKind::Symbol(Symbol::OpenBrace) => {})?;
        let mut stmts = vec![];
        loop {
            if *iter.peek()?.1 == TokenKind::Symbol(Symbol::CloseBrace) {
                iter.take_one();
                return Ok(Block {
                    stmts: stmts.into_boxed_slice(),
                    val: None,
                });
            }
            let stmt = Stmt::parse(iter)?;
            match iter.peek()?.1 {
                TokenKind::Symbol(Symbol::CloseBrace) if let Stmt::Expr(expr) = stmt => {
                    iter.take_one();
                    return Ok(Block {
                        stmts: stmts.into_boxed_slice(),
                        val: Some(expr),
                    });
                }
                TokenKind::Symbol(Symbol::Semi) => {
                    iter.take_one();
                    stmts.push(stmt);
                }
                _ => stmts.push(stmt),
            }
        }
    }
}

impl Parser for Stmt {
    fn parse<I: super::helper::LexIter>(
        iter: &mut super::helper::LexHelper<I>,
    ) -> Result<Self, AstError> {
        match iter.peek()?.1 {
            TokenKind::WordSymbol(WordSymbol::If) => {
                iter.next();
                let condition = Expr::parse(iter)?;
                let then = Block::parse(iter)?;
                let elses = if *iter.peek()?.1 == TokenKind::WordSymbol(WordSymbol::Else) {
                    iter.take_one();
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
