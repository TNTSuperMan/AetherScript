use crate::{ast, interner::IdentifierInterner};

mod lex;

pub fn load_to_mod(path: &str, interner: &mut IdentifierInterner) -> Result<ast::Module, String> {
    let source = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read source(`{path}`): {e}"))?;
    let mut lex_stream = lex::LexerStream::new(source.chars(), interner);
    let ast_res = ast::parse(&mut lex_stream);
    lex_stream
        .into_result()
        .map_err(|e| e.to_error_msg(&source, path))?;
    ast_res.map_err(|e| e.to_error_msg(&source, path))
}
