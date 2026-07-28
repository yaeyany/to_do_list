use thiserror::Error;


#[derive(Error, Debug)]
pub enum Errors {
    #[error("Code 0. Failed to read input")]
    InputError,
    #[error("Code 1. Unknown command")]
    CommandError,
    #[error("Code 2. Invalid title")]
    TitleError
}