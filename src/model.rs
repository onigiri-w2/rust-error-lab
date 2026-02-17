#[derive(Debug)]
pub struct Todo {
    id: TodoId,
    title: TodoTitle,
    completed: bool,
}
impl Todo {
    pub fn new(id: TodoId, title: TodoTitle) -> Self {
        Todo {
            id,
            title,
            completed: false,
        }
    }
    pub fn rename(&self, new_title: TodoTitle) -> Self {
        Todo {
            id: self.id.clone(),
            title: new_title,
            completed: self.completed,
        }
    }
    pub fn reconstruct(id: TodoId, title: TodoTitle, completed: bool) -> Self {
        Todo {
            id,
            title,
            completed,
        }
    }
    pub fn mark_completed(&self) -> Result<Self, anyhow::Error> {
        if self.completed {
            anyhow::bail!("Todo is already completed");
        }
        Ok(Todo {
            id: self.id.clone(),
            title: self.title.clone(),
            completed: true,
        })
    }
    pub fn id(&self) -> &TodoId {
        &self.id
    }
    pub fn title(&self) -> &TodoTitle {
        &self.title
    }
    pub fn is_completed(&self) -> bool {
        self.completed
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TodoId {
    id: String,
}
impl TodoId {
    const ID_LENGTH: usize = 4;
    pub fn new() -> Self {
        let id = uuid::Uuid::new_v4().to_string()[..Self::ID_LENGTH].to_string();
        TodoId { id }
    }
    pub fn reconstruct(id: String) -> Result<Self, anyhow::Error> {
        Self::validate(&id)?;
        Ok(TodoId { id })
    }
    fn validate(id: &str) -> Result<(), anyhow::Error> {
        if id.len() != Self::ID_LENGTH {
            anyhow::bail!("ID must be exactly {} characters long", Self::ID_LENGTH);
        }
        Ok(())
    }
    pub fn value(&self) -> &str {
        &self.id
    }
}

const MAX_TITLE_LENGTH: usize = 10;
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TodoTitle {
    title: String,
}
impl TodoTitle {
    pub fn new(title: String) -> Result<Self, anyhow::Error> {
        Self::validate(&title)?;
        Ok(TodoTitle { title })
    }
    fn validate(title: &str) -> Result<(), anyhow::Error> {
        if title.trim().is_empty() {
            anyhow::bail!("Title cannot be empty");
        }
        if title.len() > MAX_TITLE_LENGTH {
            anyhow::bail!(
                "Title cannot be longer than {} characters",
                MAX_TITLE_LENGTH
            );
        }
        Ok(())
    }
    pub fn value(&self) -> &str {
        &self.title
    }
}
#[derive(Debug)]
pub struct TodoList {
    todos: Vec<Todo>,
}
impl TodoList {
    pub fn new() -> Self {
        TodoList { todos: Vec::new() }
    }

    pub fn todos(&self) -> &[Todo] {
        &self.todos
    }

    pub fn add_todo(&mut self, todo: Todo) -> Result<(), anyhow::Error> {
        let mut snapshot: Vec<&Todo> = self.todos.iter().collect();
        snapshot.push(&todo);
        Self::check_duplicate(&snapshot)?;
        self.todos.push(todo);
        Ok(())
    }

    pub fn save_todo(&mut self, updated: Todo) -> Result<(), anyhow::Error> {
        let mut snapshot: Vec<&Todo> = self.todos.iter().filter(|t| t.id != updated.id).collect();
        snapshot.push(&updated);
        Self::check_duplicate(&snapshot)?;
        if let Some(pos) = self.todos.iter().position(|t| t.id == updated.id) {
            self.todos[pos] = updated;
        } else {
            self.todos.push(updated);
        }
        Ok(())
    }

    pub fn find_by_id(&self, id: &TodoId) -> Option<&Todo> {
        self.todos.iter().find(|t| t.id == *id)
    }

    pub fn reconstruct(todos: Vec<Todo>) -> Result<Self, anyhow::Error> {
        let mut list = TodoList { todos: Vec::new() };
        for todo in todos {
            list.add_todo(todo)?;
        }
        Ok(list)
    }

    fn check_duplicate(todos: &[&Todo]) -> Result<(), anyhow::Error> {
        let mut seen_ids = std::collections::HashSet::new();
        let mut seen_titles = std::collections::HashSet::new();
        for todo in todos {
            if !seen_ids.insert(&todo.id) {
                anyhow::bail!("Duplicate ID found: {}", todo.id.value());
            }
            if !seen_titles.insert(&todo.title) {
                anyhow::bail!("Duplicate title found: {}", todo.title.value());
            }
        }
        Ok(())
    }
}
