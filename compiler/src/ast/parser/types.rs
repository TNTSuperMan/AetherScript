use crate::{
    ast::{
        AstError,
        parser::{Parser, parse_multi_tok},
        types::{GenericArg, ImprimitiveType, PrimitiveType, Trait, Type},
    },
    err,
    lexer::{Symbol, Token, TokenKind, WordSymbol},
    next_tok,
};

impl Parser for Type {
    fn parse<I: Iterator<Item = Token>>(
        iter: &mut std::iter::Peekable<I>,
    ) -> Result<Self, AstError> {
        let Token { at, kind } = iter.peek().ok_or_else(AstError::eof)?;
        match kind {
            TokenKind::WordSymbol(WordSymbol::Mut) => {
                iter.next();
                Ok(Type::Impritive {
                    mutable: true,
                    typ: ImprimitiveType::parse(iter)?,
                })
            }
            TokenKind::WordSymbol(w) => {
                let pt = match w {
                    WordSymbol::Smi => PrimitiveType::Smi,
                    WordSymbol::Float => PrimitiveType::Float,
                    WordSymbol::Bigint => PrimitiveType::Bigint,
                    WordSymbol::Str => PrimitiveType::Str,
                    WordSymbol::Bool => PrimitiveType::Bool,
                    WordSymbol::Unique => PrimitiveType::Unique,
                    WordSymbol::None => PrimitiveType::None,
                    _ => return err!(*at, "unknown word: {w:?} (while primitive type)"),
                };
                iter.next();
                Ok(Type::Primitive(pt))
            }
            TokenKind::Identifier(_)
            | TokenKind::Symbol(Symbol::OpenBracket | Symbol::OpenBrace) => Ok(Type::Impritive {
                mutable: false,
                typ: ImprimitiveType::parse(iter)?,
            }),
            t => err!(*at, "unknown or not implemented token: {t:?} (while type)"),
        }
    }
}

impl Parser for ImprimitiveType {
    fn parse<I: Iterator<Item = Token>>(
        iter: &mut std::iter::Peekable<I>,
    ) -> Result<Self, AstError> {
        let Token { at, kind } = iter.next().ok_or_else(AstError::eof)?;
        Ok(match kind {
            TokenKind::Symbol(Symbol::OpenBracket) => {
                let typ = Type::parse(iter)?;
                next_tok!(iter, TokenKind::Symbol(Symbol::CloseBracket) => {})?;
                ImprimitiveType::Array(Box::new(typ))
            }
            TokenKind::Symbol(Symbol::OpenParen) => {
                let elements =
                    parse_multi_tok(iter, Type::parse, Symbol::Comma, Symbol::CloseParen)?;
                ImprimitiveType::Tuple(elements)
            }
            TokenKind::Identifier(name) => {
                let generics = match iter.peek().ok_or_else(AstError::eof)?.kind {
                    TokenKind::Symbol(Symbol::Lt) => {
                        iter.next();
                        parse_multi_tok(iter, Type::parse, Symbol::Comma, Symbol::Gt)?
                    }
                    _ => Box::new([]),
                };
                ImprimitiveType::Identifier { name, generics }
            }
            t => return err!(at, "unknown token: {t:?} (while imprimitive type)"),
        })
    }
}

impl Parser for GenericArg {
    fn parse<I: Iterator<Item = Token>>(
        iter: &mut std::iter::Peekable<I>,
    ) -> Result<Self, AstError> {
        let (_, name) = next_tok!(iter, TokenKind::Identifier(id) => id)?;

        let base = match iter.peek().ok_or_else(AstError::eof)?.tuple() {
            (_, TokenKind::Symbol(Symbol::Colon)) => {
                iter.next();
                Some(Trait::parse(iter)?)
            }
            _ => None,
        };
        Ok(GenericArg { name, base })
    }
}

impl Parser for Trait {
    fn parse<I: Iterator<Item = Token>>(
        iter: &mut std::iter::Peekable<I>,
    ) -> Result<Self, AstError> {
        let (_, name) = next_tok!(iter, TokenKind::Identifier(id) => id)?;
        let generics = match iter.peek().ok_or_else(AstError::eof)?.kind {
            TokenKind::Symbol(Symbol::Lt) => {
                iter.next();
                parse_multi_tok(iter, Type::parse, Symbol::Comma, Symbol::Gt)?
            }
            _ => Box::new([]),
        };
        Ok(Trait { name, generics })
    }
}
