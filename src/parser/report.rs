use thiserror::Error;

#[derive(Error, Debug)]
pub enum Report {
    #[error("nama functionnya mana?")]
    MissingFuncName,

    #[error("butuh {expected} tapi nemu {found}")]
    Unexpected { found: String, expected: String },
}
