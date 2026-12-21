pub struct AstError {
    pub at: usize,
    pub message: String,
}

fn charat_to_lncol(at: usize, code: &str) -> (usize, usize) {
    let mut lines = 1usize;
    let mut cols = 1usize;

    for (c, _) in code.chars().zip(0..at) {
        if c == '\n' {
            lines += 1;
            cols = 1;
        } else {
            cols += 1;
        }
    }

    (lines, cols)
}

#[macro_export]
macro_rules! err {
    ($at: expr, $($args:tt)*) => {
        Err($crate::ast::parser::error::AstError { at: $at, message: format!($($args)*) })
    };
}

impl AstError {
    pub fn to_error_msg(&self, code: &str, fpath: &str) -> String {
        let (ln, col) = charat_to_lncol(self.at, code);
        format!("AstError: {} at {fpath}:{ln}:{col}", self.message)
    }
    pub fn unex<T>(at: usize) -> Result<T, AstError> {
        err!(at, "unknown token")
    }
    pub fn todo<T>(name: &str) -> Result<T, AstError> {
        err!(usize::MAX, "{name} is todo")
    }
    pub fn eof() -> AstError {
        AstError {
            at: usize::MAX,
            message: "eof reached during syntax".to_string(),
        }
    }
}
