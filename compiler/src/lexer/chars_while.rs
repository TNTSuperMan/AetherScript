use std::{
    iter::{Enumerate, Peekable},
    str::Chars,
};

pub struct CharsWhile<'i, I: Iterator<Item = char>, F: FnMut(char) -> bool> {
    iter: &'i mut Peekable<Enumerate<I>>,
    f: F,
}
impl<'i, I: Iterator<Item = char>, F: FnMut(char) -> bool> CharsWhile<'i, I, F> {
    pub fn new(iter: &'i mut Peekable<Enumerate<I>>, f: F) -> Self {
        Self { iter, f }
    }
}

impl<I: Iterator<Item = char>, F: FnMut(char) -> bool> Iterator for CharsWhile<'_, I, F> {
    type Item = char;
    fn next(&mut self) -> Option<char> {
        self.iter.next_if(|(_, c)| (self.f)(*c)).map(|(_, c)| c)
    }
}
