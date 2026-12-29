use crate::{
    ast::{
        Module, ModuleStatement,
        func::Func,
        parser::{
            error::AstError,
            helper::{LexHelper, Parser},
        },
    },
    err,
    lexer::{Symbol, Token, TokenKind, WordSymbol},
};
use std::iter::Peekable;

pub mod error;
mod expr;
mod func;
mod helper;
mod stmt;
mod types;

pub fn parse<I: IntoIterator<Item = Token>>(iter: I) -> Result<Module, AstError> {
    let mut iter = LexHelper::new(iter);
    let mut statements = vec![];
    while !iter.is_end() {
        statements.push(ModuleStatement::parse(&mut iter)?);
    }
    Ok(Module {
        statements: statements.into_boxed_slice(),
    })
}

impl Parser for ModuleStatement {
    fn parse<I: helper::LexIter>(iter: &mut LexHelper<I>) -> Result<Self, AstError> {
        match iter.peek()? {
            (_, TokenKind::WordSymbol(WordSymbol::Function)) => {
                Ok(ModuleStatement::Func(Func::parse(iter)?))
            }
            (_, TokenKind::WordSymbol(WordSymbol::Struct)) => AstError::todo("struct"),
            (_, TokenKind::WordSymbol(WordSymbol::Enum)) => AstError::todo("enum"),
            (_, TokenKind::WordSymbol(WordSymbol::Impl)) => AstError::todo("impl"),
            (at, t) => err!(at, "unknown token: {t:?} (during module stmt)"),
        }
    }
}
