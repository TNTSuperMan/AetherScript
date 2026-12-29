#![allow(unused)]

use crate::{
    ast::parse,
    interner::IdentifierInterner,
    lexer::{LexerParser, parse_to_lexer},
};
use std::{io::stdin, process};

mod ast;
mod interner;
mod lexer;

#[test]
fn ast_parse_testcode() {
    let code = include_str!("./test.axs");
    let mut interner = IdentifierInterner::new();
    let parser = LexerParser::new(code.chars(), &mut interner);
    let ast = ast::parse(parser.map(|tok| tok.unwrap())).unwrap_or_else(|err| {
        let msg = err.to_error_msg(code, "./test.axs");
        panic!("{msg}")
    });
}

fn main() {
    println!("parser playground; input code:");

    let mut interner = IdentifierInterner::new();

    for line in stdin()
        .lines()
        .map(|l| l.unwrap_or_else(|_| process::exit(0)))
    {
        match parse_to_lexer(line.as_str(), &mut interner) {
            Ok(lex) => {
                println!("lex: {lex:?}");
                match parse(lex) {
                    Ok(ast) => {
                        println!("ast: {ast:?}");
                    }
                    Err(e) => {
                        eprintln!("{}", e.to_error_msg(&line, "{playground}"))
                    }
                }
            }
            Err(e) => eprintln!("{}", e.to_error_msg(&line, "{playground}")),
        }
    }
}
