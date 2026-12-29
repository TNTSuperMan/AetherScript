use crate::interner::IdentifierInterner;

mod ast;
mod entry;
mod interner;
mod lexer;

#[test]
fn ast_parse_testcode() {
    let code = include_str!("./test.axs");
    let mut interner = IdentifierInterner::new();
    let parser = lexer::LexerParser::new(code.chars(), &mut interner);
    ast::parse(parser.map(|tok| tok.unwrap())).unwrap_or_else(|err| {
        let msg = err.to_error_msg(code, "./test.axs");
        panic!("{msg}")
    });
}

fn main() {
    let mut interner = IdentifierInterner::new();

    let args_own: Vec<String> = std::env::args().collect();
    let args: Vec<&str> = args_own.iter().skip(1).map(|s| s.as_str()).collect();
    match args.as_slice() {
        ["ast", path] => match entry::load_to_mod(path, &mut interner) {
            Ok(ast) => {
                println!("{ast:?}")
            }
            Err(err) => {
                eprintln!("{err}")
            }
        },
        ["lex", path] => {
            let code = std::fs::read_to_string(path).unwrap();
            match lexer::parse_to_lexer(&code, &mut interner) {
                Ok(lex) => {
                    println!("{lex:?}")
                }
                Err(err) => {
                    eprintln!("{}", err.to_error_msg(&code, path))
                }
            }
        }
        _ => {}
    }
}
