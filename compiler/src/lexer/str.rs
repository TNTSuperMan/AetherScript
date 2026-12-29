use crate::lexer::error::LexerError;
use std::iter::{Enumerate, Peekable};

pub fn parse_string(
    iter: &mut Peekable<Enumerate<impl Iterator<Item = char>>>,
) -> Result<String, LexerError> {
    let mut str = String::new();

    while let Some((_, c)) = iter.next() {
        match c {
            '"' => return Ok(str),
            '\\' => {
                let Some((at, esc)) = iter.next() else {
                    break;
                };
                let ch = match esc {
                    '0' => '\0',
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    '"' => '"',
                    '\\' => '\\',
                    _ => {
                        return Err(LexerError {
                            at,
                            message: format!("unknown string escape sequence: {esc}"),
                        });
                    }
                };
                str.push(ch);
            }
            _ => str.push(c),
        }
    }

    Err(LexerError {
        at: usize::MAX,
        message: "eof reached during string".to_string(),
    })
}
