use crate::model::{Todo, TodoId, TodoList, TodoTitle};
use crate::repo::TodoListRepository;

pub struct AddTodoUseCase<'a, R: TodoListRepository> {
    repo: &'a R,
}
impl<'a, R: TodoListRepository> AddTodoUseCase<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        AddTodoUseCase { repo }
    }

    pub fn execute(&self, title: String) {
        let mut list = self.repo.find();
        let id = TodoId::new();
        let title = TodoTitle::new(title);
        let todo = Todo::new(id, title);
        list.add_todo(todo);
        self.repo.save(&list);
    }
}

pub struct ListTodoUseCase<'a, R: TodoListRepository> {
    repo: &'a R,
}
impl<'a, R: TodoListRepository> ListTodoUseCase<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        ListTodoUseCase { repo }
    }

    pub fn execute(&self) -> TodoList {
        let list = self.repo.find();
        list
    }
}

pub struct CompleteTodoUseCase<'a, R: TodoListRepository> {
    repo: &'a R,
}
impl<'a, R: TodoListRepository> CompleteTodoUseCase<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        CompleteTodoUseCase { repo }
    }
    pub fn execute(&self, id: String) {
        let mut list = self.repo.find();
        let id = TodoId::reconstruct(id);
        let todo = list
            .find_by_id(&id)
            .expect(&format!("todo not found: {}", id.value()));
        let new_todo = todo.mark_completed();
        list.save_todo(new_todo);
        self.repo.save(&list);
    }
}

pub struct RenameTodoUseCase<'a, R: TodoListRepository> {
    repo: &'a R,
}
impl<'a, R: TodoListRepository> RenameTodoUseCase<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        RenameTodoUseCase { repo }
    }
    pub fn execute(&self, id: String, new_title: String) {
        let mut list = self.repo.find();
        let id = TodoId::reconstruct(id);
        let todo = list
            .find_by_id(&id)
            .expect(&format!("todo not found: {}", id.value()));
        let new_title = TodoTitle::new(new_title);
        let new_todo = todo.rename(new_title);
        list.save_todo(new_todo);
        self.repo.save(&list);
    }
}
