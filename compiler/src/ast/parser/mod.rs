use crate::{
    ast::{Module, ModuleStatement, func::Func, parser::error::AstError},
    err,
    lexer::{Symbol, Token, TokenKind, WordSymbol},
};
use std::iter::Peekable;

pub mod error;
mod expr;
mod func;
mod stmt;
mod types;

trait Parser: Sized {
    fn parse<I: Iterator<Item = Token>>(iter: &mut Peekable<I>) -> Result<Self, AstError>;
}

fn parse_multi_tok<I: Iterator<Item = Token>, T>(
    iter: &mut Peekable<I>,
    mut f: impl FnMut(&mut Peekable<I>) -> Result<T, AstError>,
    sep: Symbol,
    end: Symbol,
) -> Result<Box<[T]>, AstError> {
    let sep = TokenKind::Symbol(sep);
    let end = TokenKind::Symbol(end);
    let mut toks = vec![];

    if iter.peek().ok_or_else(AstError::eof)?.kind == end {
        iter.next();
        Ok(toks.into_boxed_slice())
    } else {
        loop {
            toks.push(f(iter)?);
            let sep_tok = iter.next().ok_or_else(AstError::eof)?;
            if sep_tok.kind == sep {
                continue;
            }
            if sep_tok.kind == end {
                break Ok(toks.into_boxed_slice());
            }
            break err!(
                sep_tok.at,
                "unknown token: {:?} (during multi tok)",
                sep_tok.kind
            );
        }
    }
}

#[macro_export]
macro_rules! next_tok {
    ($iter: expr) => {
        match $iter.next() {
            Some($crate::lexer::Token { at, kind }) => Ok((at, kind)),
            None => Err($crate::ast::parser::error::AstError::eof()),
        }
    };
    ($iter: expr, $($pat: pat => $expr: expr),+) => {
        next_tok!(
            @ $iter,
            format!("{} token expected", stringify!($($pat)or+)),
            $($pat => $expr),+
        )
    };
    (@ $iter: expr, $errmsg: expr, $($pat: pat => $expr: expr),+) => {
        next_tok!($iter).and_then(|(at, kind)| match kind {
            $(
                $pat => Ok((at, $expr)),
            ),+
            _ => Err(AstError {
                at,
                message: $errmsg,
            }),
        })
    };
}

pub fn parse<I: IntoIterator<Item = Token>>(iter: I) -> Result<Module, AstError> {
    let mut iter = iter.into_iter().peekable();
    let mut statements = vec![];
    while iter.peek().is_some() {
        statements.push(ModuleStatement::parse(&mut iter)?);
    }
    Ok(Module {
        statements: statements.into_boxed_slice(),
    })
}

impl Parser for ModuleStatement {
    fn parse<I: Iterator<Item = Token>>(iter: &mut Peekable<I>) -> Result<Self, AstError> {
        let tok = iter.peek().ok_or_else(AstError::eof)?;
        match tok.kind {
            TokenKind::WordSymbol(WordSymbol::Function) => {
                Ok(ModuleStatement::Func(Func::parse(iter)?))
            }
            TokenKind::WordSymbol(WordSymbol::Struct) => AstError::todo("struct"),
            TokenKind::WordSymbol(WordSymbol::Enum) => AstError::todo("enum"),
            TokenKind::WordSymbol(WordSymbol::Impl) => AstError::todo("impl"),
            ref t => err!(tok.at, "unknown token: {t:?} (during module stmt)"),
        }
    }
}
