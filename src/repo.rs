use crate::model::TodoList;

pub trait TodoListRepository {
    fn find(&self) -> TodoList;
    fn save(&self, todo_list: &TodoList);
}
