use colored::Colorize;
use std::io;

use crate::{commands::CommandOutcome::Continue, errors::{Errors::{self, CommandError, InputError}, helper}, task::{Tasks, new_task}};

pub enum Commands {
    NewTask,
    ListTasks,
    EditTask,
    Help,
    Quit,
}

pub enum CommandOutcome {
    Continue,
    Quit,
}

pub fn welcome() {
    println!("Hello, welcome to your to do list.");
    helper();
}

pub fn user_input() -> Result<String, Errors>{
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return Err(InputError);
    }
    Ok(input.trim().to_string())
}

impl TryFrom<&str> for Commands {
    type Error = Errors;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        match input.trim().to_lowercase().as_str() {
            "1"|"n"|"new" => Ok(Commands::NewTask),
            "2"|"l"|"list" => Ok(Commands::ListTasks),
            "3"|"e"|"edit" => Ok(Commands::EditTask),
            "4"|"h"|"help" => Ok(Commands::Help),
            "5"|"q"|"quit" => Ok(Commands::Quit),
            _ => Err(CommandError),
        }
    }
}

impl TryFrom<String> for Commands {
    type Error = Errors;

    fn try_from(input: String) -> Result<Self, Self::Error> {
        input.as_str().try_into()
    }
}

pub fn execute_command(command: Commands, tasks: &mut Tasks) -> Result<CommandOutcome, Errors>{
    match command {
        Commands::NewTask => {
            println!("Name your task. Must not be empty or longer than 50 characters.");
            let input = user_input()?;
            tasks.add(new_task(&input)?);
            println!("Task \"{}\" created", &input);
            Ok(Continue)
        }
        Commands::ListTasks => {
            tasks.list();
            Ok(Continue)
        },
        Commands::EditTask => todo!(),
        Commands::Help => {
            println!("{} - create a new task\n{} - list all tasks\n{} - edit a task\n{} - show this help\n{} - quit",
            "\"n\"".bold(),
            "\"l\"".bold(),
            "\"e\"".bold(),
            "\"h\"".bold(),
            "\"q\"".bold(),
            );
            Ok(Continue)
        }
        Commands::Quit => {
            println!("Wish to quit? Y to quit, N to go back.");
            let input = user_input()?;
            match input.trim().to_lowercase().as_str() {
                "y" => {
                    println!("Thank you for using this To-Do List!");
                    Ok(CommandOutcome::Quit)
                },
                "n" => {
                    helper();
                    Ok(CommandOutcome::Continue)
                },
                _ => {
                    helper();
                    Err(CommandError)
                },
            }
        },
    }
}
