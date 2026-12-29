use crate::{
    ast::{
        AstError,
        parser::Parser,
        types::{GenericArg, ImprimitiveType, PrimitiveType, Trait, Type},
    },
    err,
    lexer::{Symbol, Token, TokenKind, WordSymbol},
    next,
};

impl Parser for Type {
    fn parse<I: super::helper::LexIter>(
        iter: &mut super::helper::LexHelper<I>,
    ) -> Result<Self, AstError> {
        match iter.peek()? {
            (_, TokenKind::WordSymbol(WordSymbol::Mut)) => {
                iter.take_one();
                Ok(Type::Impritive {
                    mutable: true,
                    typ: ImprimitiveType::parse(iter)?,
                })
            }
            (at, TokenKind::WordSymbol(w)) => {
                let pt = match w {
                    WordSymbol::Smi => PrimitiveType::Smi,
                    WordSymbol::Float => PrimitiveType::Float,
                    WordSymbol::Bigint => PrimitiveType::Bigint,
                    WordSymbol::Str => PrimitiveType::Str,
                    WordSymbol::Bool => PrimitiveType::Bool,
                    WordSymbol::Unique => PrimitiveType::Unique,
                    WordSymbol::None => PrimitiveType::None,
                    _ => return err!(at, "unknown word: {w:?} (while primitive type)"),
                };
                iter.take_one();
                Ok(Type::Primitive(pt))
            }
            (
                _,
                TokenKind::Identifier(_)
                | TokenKind::Symbol(Symbol::OpenBracket | Symbol::OpenBrace),
            ) => Ok(Type::Impritive {
                mutable: false,
                typ: ImprimitiveType::parse(iter)?,
            }),
            (at, t) => err!(at, "unknown or not implemented token: {t:?} (while type)"),
        }
    }
}

impl Parser for ImprimitiveType {
    fn parse<I: super::helper::LexIter>(
        iter: &mut super::helper::LexHelper<I>,
    ) -> Result<Self, AstError> {
        Ok(match iter.next()? {
            (_, TokenKind::Symbol(Symbol::OpenBracket)) => {
                let typ = Type::parse(iter)?;
                next!(iter, TokenKind::Symbol(Symbol::CloseBracket) => {})?;
                ImprimitiveType::Array(Box::new(typ))
            }
            (_, TokenKind::Symbol(Symbol::OpenParen)) => {
                let elements = Type::parse_multi(iter, Symbol::Comma, Symbol::CloseParen)?;
                ImprimitiveType::Tuple(elements)
            }
            (_, TokenKind::Identifier(name)) => {
                let generics = match iter.peek()?.1 {
                    TokenKind::Symbol(Symbol::Lt) => {
                        iter.take_one();
                        Type::parse_multi(iter, Symbol::Comma, Symbol::Gt)?
                    }
                    _ => Box::new([]),
                };
                ImprimitiveType::Identifier { name, generics }
            }
            (at, t) => return err!(at, "unknown token: {t:?} (while imprimitive type)"),
        })
    }
}

impl Parser for GenericArg {
    fn parse<I: super::helper::LexIter>(
        iter: &mut super::helper::LexHelper<I>,
    ) -> Result<Self, AstError> {
        let (_, name) = next!(iter, TokenKind::Identifier(id) => id)?;

        let base = match iter.peek()? {
            (_, TokenKind::Symbol(Symbol::Colon)) => {
                iter.take_one();
                Some(Trait::parse(iter)?)
            }
            _ => None,
        };
        Ok(GenericArg { name, base })
    }
}

impl Parser for Trait {
    fn parse<I: super::helper::LexIter>(
        iter: &mut super::helper::LexHelper<I>,
    ) -> Result<Self, AstError> {
        let (_, name) = next!(iter, TokenKind::Identifier(id) => id)?;
        let generics = match iter.peek()?.1 {
            TokenKind::Symbol(Symbol::Lt) => {
                iter.take_one();
                Type::parse_multi(iter, Symbol::Comma, Symbol::Gt)?
            }
            _ => Box::new([]),
        };
        Ok(Trait { name, generics })
    }
}
