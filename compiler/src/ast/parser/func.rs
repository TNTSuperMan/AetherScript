use crate::{
    ast::{
        AstError,
        func::{Func, FuncArg},
        parser::Parser,
        stmt::Block,
        types::{GenericArg, PrimitiveType, Type},
    },
    err,
    interner::IdentifierId,
    lexer::{Symbol, TokenKind, WordSymbol},
    next,
};

impl Parser for FuncArg {
    fn parse<I: super::helper::LexIter>(
        iter: &mut super::helper::LexHelper<I>,
    ) -> Result<Self, AstError> {
        let (at, tok) = iter.next()?;
        let (name, mutable): (IdentifierId, bool) = match tok {
            TokenKind::Identifier(name) => (name, false),
            TokenKind::WordSymbol(WordSymbol::Mut) => {
                (next!(iter, TokenKind::Identifier(name) => name)?.1, true)
            }
            _ => return err!(at, "unknown token: {tok:?} (during funcarg)"),
        };
        next!(iter, TokenKind::Symbol(Symbol::Colon) => {})?;

        Ok(FuncArg {
            mutable,
            name,
            var_type: Type::parse(iter)?,
        })
    }
}

impl Parser for Func {
    fn parse<I: super::helper::LexIter>(
        iter: &mut super::helper::LexHelper<I>,
    ) -> Result<Self, AstError> {
        next!(iter, TokenKind::WordSymbol(WordSymbol::Function) => {})?;
        let (_, name) = next!(iter, TokenKind::Identifier(name) => name)?;

        let generics = match iter.next()? {
            (_, TokenKind::Symbol(Symbol::OpenParen)) => Box::new([]),
            (_, TokenKind::Symbol(Symbol::Lt)) => {
                let generics = GenericArg::parse_multi(iter, Symbol::Comma, Symbol::Gt)?;
                next!(iter, TokenKind::Symbol(Symbol::OpenParen) => {})?;
                generics
            }
            (at, t) => return err!(at, "unknown token: {t:?} (while func args)"),
        };

        let args = FuncArg::parse_multi(iter, Symbol::Comma, Symbol::CloseParen)?;

        let return_type = match iter.peek()? {
            (_, TokenKind::Symbol(Symbol::Colon)) => {
                iter.next();
                Type::parse(iter)?
            }
            (_, TokenKind::Symbol(Symbol::OpenBrace)) => Type::Primitive(PrimitiveType::None),
            (at, t) => return err!(at, "unknown token: {t:?} (while func ret type)"),
        };

        Ok(Func {
            attributes: Box::new([]),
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
