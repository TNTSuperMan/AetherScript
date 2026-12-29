use crate::{
    interner::IdentifierInterner,
    lexer::{LexerError, LexerParser, Token},
};

pub struct LexerStream<'a, I: Iterator<Item = char>> {
    state: Result<LexerParser<'a, I>, LexerError>,
}
impl<'a, I: Iterator<Item = char>> LexerStream<'a, I> {
    pub fn new(
        iter: impl IntoIterator<IntoIter = I>,
        interner: &'a mut IdentifierInterner,
    ) -> LexerStream<'a, I> {
        LexerStream {
            state: Ok(LexerParser::new(iter, interner)),
        }
    }
    pub fn into_result(self) -> Result<(), LexerError> {
        self.state.map(|_| ())
    }
}
impl<I: Iterator<Item = char>> Iterator for LexerStream<'_, I> {
    type Item = Token;
    fn next(&mut self) -> Option<Self::Item> {
        match self.state.as_mut() {
            Ok(parser) => match parser.next().transpose() {
                Ok(tok) => tok,
                Err(err) => {
                    self.state = Err(err);
                    None
                }
            },
            Err(..) => None,
        }
    }
}
