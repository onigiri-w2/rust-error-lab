use crate::model::TodoList;

pub trait TodoListRepository {
    fn find(&self) -> Result<TodoList, anyhow::Error>;
    fn save(&self, todo_list: &TodoList) -> Result<(), anyhow::Error>;
}
