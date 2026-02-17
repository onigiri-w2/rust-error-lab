use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::{io, path::PathBuf};

use crate::{
    model::{Todo, TodoId, TodoList, TodoTitle},
    repo::TodoListRepository,
};

#[derive(Debug, Serialize, Deserialize)]
struct TodoRaw {
    id: String,
    title: String,
    completed: bool,
}
impl From<&Todo> for TodoRaw {
    fn from(todo: &Todo) -> Self {
        TodoRaw {
            id: todo.id().value().to_string(),
            title: todo.title().value().to_string(),
            completed: todo.is_completed(),
        }
    }
}

#[derive(Debug)]
pub struct FileRepository {
    path: PathBuf,
}
impl FileRepository {
    pub fn new(path: PathBuf) -> Self {
        FileRepository { path }
    }

    fn read_file(&self) -> Result<Option<String>, anyhow::Error> {
        match std::fs::read_to_string(&self.path) {
            Ok(content) => Ok(Some(content)),
            Err(e) => {
                match e.kind() {
                    io::ErrorKind::NotFound => Ok(None),
                    _ => Err(anyhow::anyhow!(e)
                        .context(format!("failed to read {}", self.path.display()))),
                }
            }
        }
    }

    fn parse_json(&self, content: &str) -> Result<Vec<TodoRaw>, anyhow::Error> {
        serde_json::from_str(content)
            .with_context(|| format!("failed to parse JSON from {}", self.path.display()))
    }

    fn to_domain(&self, raw: Vec<TodoRaw>) -> Result<TodoList, anyhow::Error> {
        let todos = raw
            .into_iter()
            .map(Self::raw_to_todo)
            .collect::<Result<Vec<Todo>, anyhow::Error>>()?;
        TodoList::reconstruct(todos)
            .with_context(|| "failed to reconstruct TodoList from raw data".to_string())
    }
    fn raw_to_todo(r: TodoRaw) -> Result<Todo, anyhow::Error> {
        let id = TodoId::reconstruct(r.id.clone())
            .with_context(|| format!("failed to reconstruct TodoId from '{}'", r.id))?;
        let title = TodoTitle::new(r.title.clone())
            .with_context(|| format!("failed to reconstruct TodoTitle from '{}'", r.title))?;
        Ok(Todo::reconstruct(id, title, r.completed))
    }

    fn write_file(&self, content: &str) -> Result<(), anyhow::Error> {
        std::fs::write(&self.path, content)
            .with_context(|| format!("failed to write to {}", self.path.display()))
    }
}

impl TodoListRepository for FileRepository {
    fn find(&self) -> Result<TodoList, anyhow::Error> {
        let content = match self.read_file()? {
            Some(c) => c,
            None => return Ok(TodoList::new()),
        };
        let raw = self.parse_json(&content)?;
        let list = self.to_domain(raw)?;
        Ok(list)
    }
    fn save(&self, todo_list: &TodoList) -> Result<(), anyhow::Error> {
        let raw: Vec<TodoRaw> = todo_list.todos().iter().map(TodoRaw::from).collect();
        let json = serde_json::to_string_pretty(&raw)
            .with_context(|| "failed to serialize TodoList to JSON".to_string())?;
        self.write_file(&json)?;
        Ok(())
    }
}
