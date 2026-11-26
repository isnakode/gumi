use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParserError {
    #[error("unexpected token")]
    Unexpected,

    #[error("EOF")]
    EOF,
}
