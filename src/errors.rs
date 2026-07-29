use colored::Colorize;
use thiserror::Error;


#[derive(Error, Debug)]
pub enum Errors {
    #[error("Code 0. Failed to read input.")]
    InputError,
    #[error("Code 1. Unknown command.")]
    CommandError,
    #[error("Code 2. Invalid title.")]
    TitleError
}

pub fn handle_error(e: Errors) {
    println!("{e}");
    helper();
}

pub fn helper() {
    println!("Write {} to create a new task or {} to view all available options.",
    "\"n\"".bold(),
    "\"h\"".bold(),);
}