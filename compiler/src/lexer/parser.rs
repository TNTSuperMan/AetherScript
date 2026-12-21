use crate::{
    interner::IdentifierInterner,
    lexer::{
        Literal, Symbol, Token, TokenKind, WordSymbol,
        chars_while::CharsWhile,
        error::LexerError,
        num::{NumlikeTok, try_iter_to_num},
        str::parse_string,
    },
};
use std::iter::{Enumerate, Peekable};

fn is_identifier_char<const IS_FIRST: bool>(c: char) -> bool {
    (!IS_FIRST && c.is_ascii_digit()) || c.is_ascii_alphabetic() || c == '_'
}

fn try_into_word_symbol(s: &str) -> Option<WordSymbol> {
    Some(match s {
        "let" => WordSymbol::Let,
        "mut" => WordSymbol::Mut,
        "await" => WordSymbol::Await,
        "async" => WordSymbol::Async,
        "fn" => WordSymbol::Function,
        "return" => WordSymbol::Return,
        "struct" => WordSymbol::Struct,
        "enum" => WordSymbol::Enum,
        "impl" => WordSymbol::Impl,

        "while" => WordSymbol::While,
        "if" => WordSymbol::If,
        "else" => WordSymbol::Else,

        "smi" => WordSymbol::Smi,
        "float" => WordSymbol::Float,
        "bigint" => WordSymbol::Bigint,
        "str" => WordSymbol::Str,
        "bool" => WordSymbol::Bool,
        "unique" => WordSymbol::Unique,
        "none" => WordSymbol::None,
        _ => return None,
    })
}

fn try_into_symbol(c: char) -> Option<Symbol> {
    Some(match c {
        ';' => Symbol::Semi,
        ',' => Symbol::Comma,
        '.' => Symbol::Dot,
        '(' => Symbol::OpenParen,
        ')' => Symbol::CloseParen,
        '{' => Symbol::OpenBrace,
        '}' => Symbol::CloseBrace,
        '[' => Symbol::OpenBracket,
        ']' => Symbol::CloseBracket,
        '@' => Symbol::At,
        '#' => Symbol::Pound,
        '~' => Symbol::Tilde,
        '?' => Symbol::Question,
        ':' => Symbol::Colon,
        '$' => Symbol::Dollar,
        '=' => Symbol::Eq,
        '!' => Symbol::Bang,
        '<' => Symbol::Lt,
        '>' => Symbol::Gt,
        '+' => Symbol::Plus,
        '-' => Symbol::Minus,
        '*' => Symbol::Star,
        '/' => Symbol::Slash,
        '%' => Symbol::Percent,
        '|' => Symbol::Or,
        '&' => Symbol::And,
        '^' => Symbol::Caret,
        _ => return None,
    })
}

pub struct LexerParser<'a, I: Iterator<Item = char>> {
    iter: Peekable<Enumerate<I>>,
    ids: &'a mut IdentifierInterner,
}

impl<'a, I: Iterator<Item = char>> LexerParser<'a, I> {
    pub fn new<T: IntoIterator<Item = char, IntoIter = I>>(
        iter: T,
        interner: &'a mut IdentifierInterner,
    ) -> Self {
        LexerParser {
            iter: iter.into_iter().enumerate().peekable(),
            ids: interner,
        }
    }
}
impl<I: Iterator<Item = char>> Iterator for LexerParser<'_, I> {
    type Item = Result<Token, LexerError>;
    fn next(&mut self) -> Option<Self::Item> {
        while let Some((at, c)) = self.iter.next() {
            let kind = match c {
                c if c.is_whitespace() => continue,
                c if is_identifier_char::<true>(c) => {
                    let identifier = {
                        let mut str = String::from(c);
                        str.push_str(
                            CharsWhile::new(&mut self.iter, is_identifier_char::<false>)
                                .collect::<String>()
                                .as_str(),
                        );
                        str
                    };
                    if let Some(sym) = try_into_word_symbol(&identifier) {
                        TokenKind::WordSymbol(sym)
                    } else {
                        TokenKind::Identifier(self.ids.get_or_insert(identifier))
                    }
                }
                '"' => match parse_string(&mut self.iter) {
                    Ok(s) => TokenKind::Literal(Literal::String(s)),
                    Err(e) => return Some(Err(e)),
                },
                c if c.is_ascii_digit() || c == '-' || c == '+' => {
                    match try_iter_to_num(c, &mut self.iter) {
                        Ok(tok) => match tok {
                            NumlikeTok::Smi(i) => TokenKind::Literal(Literal::Smi(i)),
                            NumlikeTok::Float(f) => TokenKind::Literal(Literal::Float(f)),
                            NumlikeTok::Bigint(s) => TokenKind::Literal(Literal::BigInt(s)),
                            NumlikeTok::MinusSymbol => TokenKind::Symbol(Symbol::Minus),
                            NumlikeTok::PlusSymbol => TokenKind::Symbol(Symbol::Plus),
                        },
                        Err(e) => return Some(Err(e)),
                    }
                }
                '/' => match self.iter.peek().copied() {
                    Some((_, '*')) => {
                        // note: `/*/`でもヒットする
                        while let Some((_, c)) = self.iter.next() {
                            if c == '*' && self.iter.next().map(|(_, c)| c) == Some('/') {
                                break;
                            }
                        }
                        continue;
                    }
                    Some((_, '/')) => {
                        for (_, c) in self.iter.by_ref() {
                            if c == '\n' {
                                break;
                            }
                        }
                        continue;
                    }
                    _ => TokenKind::Symbol(Symbol::Slash),
                },
                c if let Some(sym) = try_into_symbol(c) => TokenKind::Symbol(sym),
                _ => {
                    return Some(Err(LexerError {
                        at,
                        message: format!("unknown char {c:?}").to_string(),
                    }));
                }
            };
            return Some(Ok(Token { kind, at }));
        }
        None
    }
}
