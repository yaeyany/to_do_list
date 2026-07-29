use crate::{commands::{CommandOutcome, Commands, execute_command, user_input, welcome}, errors::{Errors, handle_error}, task::Tasks};

mod task;
mod commands;
mod errors;

fn main() -> Result<(), Errors>{
    let mut tasks = Tasks::new();
    welcome();
    loop {
        match command_cycle(&mut tasks) {
            Ok(CommandOutcome::Continue) => {}
            Ok(CommandOutcome::Quit) => break Ok(()),
            Err(e) => handle_error(e),
        }
    }      
}

fn command_cycle(tasks: &mut Tasks) -> Result<CommandOutcome, Errors>{
    let input = user_input()?;
    let command = Commands::try_from(input)?;
    execute_command(command, tasks)
} 