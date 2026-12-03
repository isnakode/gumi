use thiserror::Error;

pub(super) type ParserResult<T> = Result<T, ParserError>;

#[derive(Error, Debug)]
pub enum ParserError {

    #[error("EOF")]
    EOF,
}
