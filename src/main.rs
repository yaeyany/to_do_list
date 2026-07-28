use std::process::Command;

use crate::{commands::{Commands, execute_command, user_input, welcome}, errors::Errors, task::{Task, Tasks}};

mod task;
mod commands;
mod errors;

fn main() -> Result<(), Errors>{
    let mut tasks = Tasks::new();
    welcome();
    loop {
        let input = match user_input() {
            Ok(input) => input,
            Err(e) => {
                println!("{e}");
                continue;
            }
        };

        let command = match Commands::try_from(input) {
            Ok(command) => command,
            Err(e) => {
                println!("{e}");
                continue;
            }
        };

        if let Err(e) = execute_command(command, &mut tasks) {
            println!("{e}");
            continue;
        }
    }      
}