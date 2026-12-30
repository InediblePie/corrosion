pub mod lexer;
pub mod token;

#[cfg(test)]
mod tests;

use std::error;
use std::fmt;

#[derive(Debug, Clone)]
pub struct LexerError {
    message: String,
    line: i32,
    line_len: i32,
    line_str: String,
}

impl fmt::Display for LexerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Error [{}] in line {}:{} -> [{}]",
            self.message, self.line, self.line_len, self.line_str
        )?;
        Ok(())
    }
}

impl error::Error for LexerError {}
