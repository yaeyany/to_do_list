use std::io::{self};
use colored::Colorize;
use serde::{Deserialize, Serialize};

#[derive(Serialize,Deserialize)]
struct Task {
    text: String,
    id: i32,
    done: bool,
}

impl Task {
    pub fn new(text: String, id: i32) -> Task {
        Task { text, id, done: false}
    }
}

impl Task {
    pub fn toggle(&mut self) {
        self.done = !self.done
    }
}

fn main() {
    let mut tasks: Vec<Task> = Vec::new();
    let mut task_no: i32 = 1;
    println!("Hello, welcome to your to do list. Write: {} for help","\"h\"".bold());

    loop {
        
        println!("Currently you have {} tasks.", tasks.len().to_string().bold().underline());

        let mut user_input = String::new();

        io::stdin()
        .read_line(&mut user_input)
        .expect("Error code 1");

        let query = user_input.trim().to_lowercase();

        match query.as_str() {
            "a"|"add" => {                
                println!("Please choose a name for your task: ");
                loop {
                    let mut task_name_tmp = String::new();
                    let mut name_conf = String::new();

                    io::stdin().read_line(&mut task_name_tmp).expect("Error code 2");
                
                    println!("Please confirm your task name {} or {} :\n{}","\"y\"".bold().green() , "\"n\"".bold().red(), task_name_tmp.trim().bold());

                    io::stdin().read_line(&mut name_conf).expect("Error code 3");

                    let conf = name_conf.trim().to_lowercase();

                    match conf.as_str() {
                        "y"|"yes" => {
                            let task = Task::new(format!("{}", task_name_tmp.trim()), task_no);
                            tasks.push(task);
                            task_no +=1;
                            println!("{}", "New task created".green());
                            break;
                        }
                        "n"|"no" => {
                            println!("Then please choose a new one: ");
                        }
                        "q"|"quit"|"exit"|"cancel" => {
                            println!("Canceled");
                            break;
                        }
                        _ => {
                            println!("{}", "Unknown command".red());
                            break;
                        }
                    }
                }                 
            }
            "l"|"list" => {
                println!("Sure, here are your tasks:");
                for i in 0..tasks.len() {
                    if tasks[i].done == true {
                        println!("{} : {} {}", tasks[i].id.to_string().bold(), tasks[i].text.strikethrough(), "V".green())
                    } else {
                        println!("{} : {} {}", tasks[i].id.to_string().bold(), tasks[i].text, "X".red());
                    }
                }
            }
            "q"|"quit"|"exit"|"cancel" => {
                println!("Thank you for using this to do list");
                break;
            }
            "h"|"help" => {
                println!("{} - add more\n{} - done/undone\n{} - help\n{} - show the tasks\n{} - quit", "\"a\"".bold(), "\"d\"".bold(), "\"h\"".bold(), "\"l\"".bold(), "\"q\"".bold())
            }
            "d"|"done" => {
                println!("Please choose task {} or {} to mark as done", "id".bold(), "name".bold());
                for i in 0..tasks.len() {
                    if tasks[i].done == true {
                        println!("{} : {} {}", tasks[i].id.to_string().bold(), tasks[i].text.strikethrough(), "V".green())
                    } else {
                        println!("{} : {} {}", tasks[i].id.to_string().bold(), tasks[i].text, "X".red());
                    }
                }
                loop {
                    let mut toggle_query = String::new();
                    io::stdin().read_line(&mut toggle_query).expect("Error code 4");
                    let toggle_q_trim = toggle_query.trim().to_lowercase();
                    
                    match toggle_q_trim.as_str() {
                        "q"|"quit"|"exit"|"cancel" => {
                            break;
                        }
                        _ => {
                            if let Ok(id) = toggle_q_trim.parse::<i32>() {
                                if let Some(query_id) = tasks.iter_mut().find(|t| t.id == id) {
                                    query_id.toggle();
                                    println!("{} is now marked as {}", query_id.text, "done".green());
                                    break;
                                }
                            } else {
                                if let Some(query_text) = tasks.iter_mut().find(|t| t.text.to_lowercase() == toggle_q_trim) {
                                    query_text.toggle();
                                    println!("{} is now marked as {}", query_text.text, "done".green());
                                    break;
                                } else {
                                    println!("{}", "Failed to find such a task".red());
                                    break;
                                }
                            }

                        }    
                    }                          
                }                
            }
            _ => {
                print!("Please try again.\nWrite: {} for help\n", "\"h\"".bold())
            }
        }
    }      
}
