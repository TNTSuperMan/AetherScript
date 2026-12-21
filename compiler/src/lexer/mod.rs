use crate::{
    interner::{IdentifierId, IdentifierInterner},
    lexer::error::LexerError,
};
pub use parser::LexerParser;

mod chars_while;
mod error;
mod num;
mod parser;
mod str;

pub fn parse_to_lexer(
    code: &str,
    interner: &mut IdentifierInterner,
) -> Result<Vec<Token>, LexerError> {
    parser::LexerParser::new(code.chars(), interner).collect()
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub at: usize,
}
impl Token {
    pub fn tuple(&self) -> (usize, &TokenKind) {
        (self.at, &self.kind)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Space,
    Identifier(IdentifierId),
    Literal(Literal),
    WordSymbol(WordSymbol),
    Symbol(Symbol),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    String(String),
    Smi(i32),
    Float(f64),
    BigInt(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum WordSymbol {
    Let,
    Mut,
    Await,
    Async,
    Function,
    Return,
    Struct,
    Enum,
    Impl,

    If,
    Else,
    While,

    Smi,
    Float,
    Bigint,
    Str,
    Bool,
    Unique,
    None,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Symbol {
    Semi,         // ;
    Comma,        // ,
    Dot,          // .
    OpenParen,    // (
    CloseParen,   // )
    OpenBrace,    // {
    CloseBrace,   // }
    OpenBracket,  // [
    CloseBracket, // ]
    At,           // @
    Pound,        // #
    Tilde,        // ~
    Question,     // ?
    Colon,        // :
    Dollar,       // $
    Eq,           // =
    Bang,         // !
    Lt,           // <
    Gt,           // >
    Plus,         // +
    Minus,        // -
    Star,         // *
    Slash,        // /
    Percent,      // %
    Or,           // |
    And,          // &
    Caret,        // ^
}
