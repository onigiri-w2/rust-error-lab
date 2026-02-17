use anyhow::Context;

use crate::model::{Todo, TodoId, TodoList, TodoTitle};
use crate::repo::TodoListRepository;

pub struct AddTodoUseCase<'a, R: TodoListRepository> {
    repo: &'a R,
}
impl<'a, R: TodoListRepository> AddTodoUseCase<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        AddTodoUseCase { repo }
    }

    pub fn execute(&self, title: String) -> Result<(), anyhow::Error> {
        let mut list = self.repo.find().context("failed to load todo list")?;
        let id = TodoId::new();
        let title = TodoTitle::new(title).context("invalid title")?;
        let todo = Todo::new(id, title);
        list.add_todo(todo).context("failed to add todo to list")?;
        self.repo.save(&list).context("failed to save todo list")?;
        Ok(())
    }
}

pub struct ListTodoUseCase<'a, R: TodoListRepository> {
    repo: &'a R,
}
impl<'a, R: TodoListRepository> ListTodoUseCase<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        ListTodoUseCase { repo }
    }

    pub fn execute(&self) -> Result<TodoList, anyhow::Error> {
        let list = self.repo.find().context("failed to load todo list")?;
        Ok(list)
    }
}

pub struct CompleteTodoUseCase<'a, R: TodoListRepository> {
    repo: &'a R,
}
impl<'a, R: TodoListRepository> CompleteTodoUseCase<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        CompleteTodoUseCase { repo }
    }
    pub fn execute(&self, id: String) -> Result<(), anyhow::Error> {
        let mut list = self.repo.find().context("failed to load todo list")?;
        let id = TodoId::reconstruct(id).context("invalid id")?;
        let todo = list
            .find_by_id(&id)
            .ok_or_else(|| anyhow::anyhow!("todo not found: {}", id.value()))?;
        let new_todo = todo
            .mark_completed()
            .context("failed to mark todo as completed")?;
        list.save_todo(new_todo)
            .context("failed to update todo in list")?;
        self.repo.save(&list)?;
        Ok(())
    }
}

pub struct RenameTodoUseCase<'a, R: TodoListRepository> {
    repo: &'a R,
}
impl<'a, R: TodoListRepository> RenameTodoUseCase<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        RenameTodoUseCase { repo }
    }
    pub fn execute(&self, id: String, new_title: String) -> Result<(), anyhow::Error> {
        let mut list = self.repo.find().context("failed to load todo list")?;
        let id = TodoId::reconstruct(id).context("invalid id")?;
        let todo = list
            .find_by_id(&id)
            .ok_or_else(|| anyhow::anyhow!("todo not found: {}", id.value()))?;
        let new_title = TodoTitle::new(new_title).context("invalid title")?;
        let new_todo = todo.rename(new_title);
        list.save_todo(new_todo)
            .context("failed to update todo in list")?;
        self.repo.save(&list).context("failed to save todo list")?;
        Ok(())
    }
}
