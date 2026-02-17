use crate::model::{
    Todo, TodoId, TodoList, TodoListError, TodoMarkCmpletedError, TodoTitle, TodoTitleError,
};
use crate::repo::TodoListRepository;
use anyhow::Context;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AddTodoError {
    #[error("title is empty")]
    EmptyTitle,
    #[error("title is too long (max {0} characters)")]
    TooLongTitle(usize),
    #[error("duplicate title")]
    DuplicateTitle,
    #[error("unexpected: {0}")]
    Unexpected(#[source] anyhow::Error),
}
pub struct AddTodoUseCase<'a, R: TodoListRepository> {
    repo: &'a R,
}
impl<'a, R: TodoListRepository> AddTodoUseCase<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        AddTodoUseCase { repo }
    }

    pub fn execute(&self, title: String) -> Result<(), AddTodoError> {
        let mut list = self
            .repo
            .find()
            .with_context(|| "failed to load todo list".to_string())
            .map_err(AddTodoError::Unexpected)?;
        let id = TodoId::new();
        let title = TodoTitle::new(title).map_err(|e| match e {
            TodoTitleError::EmptyTitle => AddTodoError::EmptyTitle,
            TodoTitleError::TooLong(max) => AddTodoError::TooLongTitle(max),
        })?;
        let todo = Todo::new(id, title);
        list.add_todo(todo).map_err(|e| match e {
            TodoListError::DuplicateId => AddTodoError::Unexpected(
                anyhow::anyhow!(e).context("failed to add todo to todolist"),
            ),
            TodoListError::DuplicateTitle => AddTodoError::DuplicateTitle,
        })?;
        self.repo.save(&list).map_err(AddTodoError::Unexpected)?;
        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum ListTodoError {
    #[error("{0}")]
    Unexpected(#[source] anyhow::Error),
}
pub struct ListTodoUseCase<'a, R: TodoListRepository> {
    repo: &'a R,
}
impl<'a, R: TodoListRepository> ListTodoUseCase<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        ListTodoUseCase { repo }
    }

    pub fn execute(&self) -> Result<TodoList, ListTodoError> {
        let list = self.repo.find().map_err(ListTodoError::Unexpected)?;
        Ok(list)
    }
}

#[derive(Debug, Error)]
pub enum CompleteTodoError {
    #[error("invalid id")]
    InvalidId,
    #[error("todo not found: {0}")]
    NotFound(String),
    #[error("todo is already completed")]
    AlreadyCompleted,
    #[error("unexpected: {0}")]
    Unexpected(#[source] anyhow::Error),
}

pub struct CompleteTodoUseCase<'a, R: TodoListRepository> {
    repo: &'a R,
}
impl<'a, R: TodoListRepository> CompleteTodoUseCase<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        CompleteTodoUseCase { repo }
    }
    pub fn execute(&self, id: String) -> Result<(), CompleteTodoError> {
        let mut list = self
            .repo
            .find()
            .with_context(|| "failed to load todo list".to_string())
            .map_err(CompleteTodoError::Unexpected)?;
        let id = TodoId::reconstruct(id).map_err(|_| CompleteTodoError::InvalidId)?;
        let todo = list
            .find_by_id(&id)
            .ok_or_else(|| CompleteTodoError::NotFound(id.value().to_string()))?;
        let new_todo = todo.mark_completed().map_err(|e| match e {
            TodoMarkCmpletedError::AlreadyCompleted => CompleteTodoError::AlreadyCompleted,
        })?;
        list.save_todo(new_todo).map_err(|e| {
            CompleteTodoError::Unexpected(
                anyhow::anyhow!(e).context("failed to save todo to todolist"),
            )
        })?;
        self.repo
            .save(&list)
            .map_err(CompleteTodoError::Unexpected)?;
        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum RenameTodoError {
    #[error("invalid id")]
    InvalidId,
    #[error("todo not found: {0}")]
    NotFound(String),
    #[error("title is empty")]
    EmptyTitle,
    #[error("title is too long (max {0} characters)")]
    TooLongTitle(usize),
    #[error("duplicate title")]
    DuplicateTitle,
    #[error("unexpected: {0}")]
    Unexpected(#[source] anyhow::Error),
}
pub struct RenameTodoUseCase<'a, R: TodoListRepository> {
    repo: &'a R,
}
impl<'a, R: TodoListRepository> RenameTodoUseCase<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        RenameTodoUseCase { repo }
    }
    pub fn execute(&self, id: String, new_title: String) -> Result<(), RenameTodoError> {
        let mut list = self
            .repo
            .find()
            .with_context(|| "failed to load todo list".to_string())
            .map_err(RenameTodoError::Unexpected)?;
        let id = TodoId::reconstruct(id).map_err(|_| RenameTodoError::InvalidId)?;
        let todo = list
            .find_by_id(&id)
            .ok_or_else(|| RenameTodoError::NotFound(id.value().to_string()))?;
        let new_title = TodoTitle::new(new_title).map_err(|e| match e {
            TodoTitleError::EmptyTitle => RenameTodoError::EmptyTitle,
            TodoTitleError::TooLong(max) => RenameTodoError::TooLongTitle(max),
        })?;
        let new_todo = todo.rename(new_title);
        list.save_todo(new_todo).map_err(|e| match e {
            TodoListError::DuplicateId => RenameTodoError::Unexpected(
                anyhow::anyhow!(e).context("failed to save todo to todolist"),
            ),
            TodoListError::DuplicateTitle => RenameTodoError::DuplicateTitle,
        })?;
        self.repo
            .save(&list)
            .with_context(|| "failed to save todo list".to_string())
            .map_err(RenameTodoError::Unexpected)?;
        Ok(())
    }
}
