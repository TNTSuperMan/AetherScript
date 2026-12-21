use crate::{
    ast::{
        AstError,
        func::{Func, FuncArg},
        parser::{Parser, parse_multi_tok},
        stmt::Block,
        types::{GenericArg, PrimitiveType, Type},
    },
    err,
    interner::IdentifierId,
    lexer::{Symbol, TokenKind, WordSymbol},
    next_tok,
};

impl Parser for FuncArg {
    fn parse<I: Iterator<Item = crate::lexer::Token>>(
        iter: &mut std::iter::Peekable<I>,
    ) -> Result<Self, AstError> {
        let (at, tok) = next_tok!(iter)?;
        let (name, mutable): (IdentifierId, bool) = match tok {
            TokenKind::Identifier(name) => (name, false),
            TokenKind::WordSymbol(WordSymbol::Mut) => (
                next_tok!(iter, TokenKind::Identifier(name) => name)?.1,
                true,
            ),
            _ => return err!(at, "unknown token: {tok:?} (during funcarg)"),
        };
        next_tok!(iter, TokenKind::Symbol(Symbol::Colon) => {})?;

        Ok(FuncArg {
            mutable,
            name,
            var_type: Type::parse(iter)?,
        })
    }
}

impl Parser for Func {
    fn parse<I: Iterator<Item = crate::lexer::Token>>(
        iter: &mut std::iter::Peekable<I>,
    ) -> Result<Self, AstError> {
        next_tok!(iter, TokenKind::WordSymbol(WordSymbol::Function) => {})?;
        let (_, name) = next_tok!(iter, TokenKind::Identifier(name) => name)?;

        let generics: Vec<GenericArg> = match next_tok!(iter)? {
            (_, TokenKind::Symbol(Symbol::OpenParen)) => vec![],
            (_, TokenKind::Symbol(Symbol::Lt)) => {
                let generics = parse_multi_tok(iter, GenericArg::parse, Symbol::Comma, Symbol::Gt)?;
                next_tok!(iter, TokenKind::Symbol(Symbol::OpenParen) => {})?;
                generics
            }
            (at, t) => return err!(at, "unknown token: {t:?} (while func args)"),
        };

        let args = parse_multi_tok(iter, FuncArg::parse, Symbol::Comma, Symbol::CloseParen)?;

        let return_type = match iter.peek().ok_or_else(AstError::eof)?.tuple() {
            (_, TokenKind::Symbol(Symbol::Colon)) => {
                iter.next();
                Type::parse(iter)?
            }
            (_, TokenKind::Symbol(Symbol::OpenBrace)) => Type::Primitive(PrimitiveType::None),
            (at, t) => return err!(at, "unknown token: {t:?} (while func ret type)"),
        };

        Ok(Func {
            attributes: vec![],
            is_async: false,
            is_unsafe: false,
            name,
            generics,
            self_arg: None,
            args,
            return_type,
            body: Block::parse(iter)?,
        })
    }
}
