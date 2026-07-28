use colored::Colorize;
use std::io;

use crate::{errors::Errors::{self, CommandError, InputError}, task::{Tasks, new_task}};

pub enum Commands {
    NewTask,
    ListTasks,
    EditTask,
    Help,
    Quit,
}

pub fn welcome() {
    println!("Hello, welcome to your to do list. Write: {} for help","\"h\"".bold());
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
            _ => Err(CommandError)
        }
    }
}

impl TryFrom<String> for Commands {
    type Error = Errors;

    fn try_from(input: String) -> Result<Self, Self::Error> {
        input.as_str().try_into()
    }
}

pub fn execute_command(command: Commands, tasks: &mut Tasks) -> Result<(), Errors>{
    match command {
        Commands::NewTask => {
            println!("Name your task. Must not be empty or longer than 50 characters");
            let input = user_input()?;
            tasks.add(new_task(&input)?);
            println!("Task \"{}\" created", &input);
            Ok(())
        }
        Commands::ListTasks => {
            tasks.list();
            Ok(())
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
            Ok(())
        }
        Commands::Quit => todo!(),
    }
}
