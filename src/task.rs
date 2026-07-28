use std::{collections::BTreeMap, fmt::{Display, Formatter}};
use crate::errors::Errors::{self, TitleError};

pub struct Tasks {
    tasks: BTreeMap<TaskId, Task>,
    counter: u32
}

pub struct Task {
    pub title: TaskTitle,
    pub id: TaskId,
    pub status: TaskStatus,
}

pub struct TaskDraft {
    pub title: TaskTitle,
    pub status: TaskStatus,
}

#[derive(Debug)]
pub struct TaskTitle(String);

#[derive(PartialOrd, Ord, PartialEq, Eq, Clone, Copy, Debug)]
pub struct TaskId(u32);


#[derive(Debug)]
pub enum TaskStatus {
    Done,
    New,
    InProgress
}

impl TryFrom<&str> for TaskTitle {
    type Error = Errors;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() || value.len() > 50 {
            Err(TitleError)
        } else {
            Ok(TaskTitle(value.to_string()))
        }
    }
} 
    
impl TryFrom<String> for TaskTitle {
    type Error = Errors;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.as_str().try_into()
    }
} 

impl TryFrom<&String> for TaskTitle {
    type Error = Errors;

    fn try_from(value: &String) -> Result<Self, Self::Error> {
        value.as_str().try_into()
    }
} 

pub fn new_task(text: &String) -> Result<TaskDraft, Errors> {
    let title = TaskTitle::try_from(text)?;
    Ok(TaskDraft {
        title, 
        status: TaskStatus::New
    })
    
}

impl Display for TaskStatus {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskStatus::New => write!(f, "New"),
            TaskStatus::InProgress => write!(f, "In Progress"),
            TaskStatus::Done => write!(f, "Done"),
        }
    }
}

impl Display for TaskId {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Display for TaskTitle {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Tasks {
    pub fn new() -> Self {
        Self {
            tasks: BTreeMap::new(),
            counter: 0,
        }
    }

    pub fn add(&mut self, task: TaskDraft) -> TaskId {
        let id = TaskId(self.counter);
        self.counter += 1;
        let task = Task {
            id,
            title: task.title,
            status: TaskStatus::New,
        };
        self.tasks.insert(id, task);
        id
    }

    pub fn list(&self) {
        for (id, (taskid, task)) in self.tasks.iter().enumerate() {
            println!("{}. ID: {} | {} | {}", id+1, taskid, task.title, task.status)
        }
    }   
}
