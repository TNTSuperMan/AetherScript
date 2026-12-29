use crate::{
    ast::AstError,
    err,
    lexer::{Symbol, Token, TokenKind},
};
use std::iter::Peekable;

pub trait LexIter: Iterator<Item = Token> {}
impl<T: Iterator<Item = Token>> LexIter for T {}

fn eof() -> AstError {
    AstError {
        at: usize::MAX,
        message: "unexpected eof".to_string(),
    }
}

pub struct LexHelper<I: LexIter> {
    iter: Peekable<I>,
}
impl<I: LexIter> LexHelper<I> {
    pub fn new(iter: impl IntoIterator<IntoIter = I>) -> LexHelper<I> {
        LexHelper {
            iter: iter.into_iter().peekable(),
        }
    }
    pub fn is_end(&mut self) -> bool {
        self.iter.peek().is_none()
    }
    pub fn peek(&mut self) -> Result<(usize, &TokenKind), AstError> {
        match self.iter.peek() {
            Some(tok) => Ok(tok.tuple()),
            None => Err(eof()),
        }
    }
    pub fn next(&mut self) -> Result<(usize, TokenKind), AstError> {
        match self.iter.next() {
            Some(Token { kind, at }) => Ok((at, kind)),
            None => Err(eof()),
        }
    }
    pub fn take_one(&mut self) {
        self.iter.next();
    }
}

pub trait Parser: Sized {
    fn parse<I: LexIter>(iter: &mut LexHelper<I>) -> Result<Self, AstError>;
    fn parse_multi<I: LexIter>(
        iter: &mut LexHelper<I>,
        sep: Symbol,
        end: Symbol,
    ) -> Result<Box<[Self]>, AstError> {
        let sep = TokenKind::Symbol(sep);
        let end = TokenKind::Symbol(end);
        let mut toks = vec![];

        if *iter.peek()?.1 == end {
            iter.take_one();
            Ok(toks.into_boxed_slice())
        } else {
            loop {
                toks.push(Self::parse(iter)?);
                let (at, sep_tok) = iter.next()?;
                if sep_tok == sep {
                    continue;
                }
                if sep_tok == end {
                    break Ok(toks.into_boxed_slice());
                }
                break err!(at, "unknown token: {sep_tok:?} (during multi tok)");
            }
        }
    }
}

#[macro_export]
macro_rules! next {
    ($iter: expr, $($pat: pat => $expr: expr),+) => {
        $crate::next!(
            @ $iter,
            format!("{} token expected", stringify!($($pat)or+)),
            $($pat => $expr),+
        )
    };
    (@ $iter: expr, $errmsg: expr, $($pat: pat => $expr: expr),+) => {
        $iter.next().and_then(|(at, kind)| match kind {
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
