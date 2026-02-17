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

    fn read_file(&self) -> Option<String> {
        match std::fs::read_to_string(&self.path) {
            Ok(content) => Some(content),
            Err(e) => match e.kind() {
                io::ErrorKind::NotFound => None,
                _ => panic!("read file: {}", e),
            },
        }
    }

    fn parse_json(&self, content: &str) -> Vec<TodoRaw> {
        serde_json::from_str(content).unwrap_or_else(|e| panic!("deserialize JSON: {}", e))
    }

    fn to_domain(&self, raw: Vec<TodoRaw>) -> TodoList {
        let todos = raw
            .into_iter()
            .map(Self::raw_to_todo)
            .collect::<Vec<Todo>>();
        TodoList::reconstruct(todos)
    }
    fn raw_to_todo(r: TodoRaw) -> Todo {
        let id = TodoId::reconstruct(r.id);
        let title = TodoTitle::new(r.title);
        Todo::reconstruct(id, title, r.completed)
    }

    fn write_file(&self, content: &str) {
        std::fs::write(&self.path, content).unwrap_or_else(|e| panic!("write file: {}", e));
    }
}

impl TodoListRepository for FileRepository {
    fn find(&self) -> TodoList {
        let content = match self.read_file() {
            Some(c) => c,
            None => return TodoList::new(),
        };
        let raw = self.parse_json(&content);
        let list = self.to_domain(raw);
        list
    }
    fn save(&self, todo_list: &TodoList) {
        let raw: Vec<TodoRaw> = todo_list.todos().iter().map(TodoRaw::from).collect();
        let json =
            serde_json::to_string_pretty(&raw).unwrap_or_else(|e| panic!("serialize JSON: {}", e));
        self.write_file(&json);
    }
}
