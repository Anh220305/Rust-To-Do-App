use crate::models::{Todo, CreateTodo, UpdateTodo};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use uuid::Uuid;

pub type TodoStore = Arc<RwLock<HashMap<Uuid, Todo>>>;

pub fn create_store() -> TodoStore {
    Arc::new(RwLock::new(HashMap::new()))
}

pub fn add_todo(store: &TodoStore, create_todo: CreateTodo) -> Result<Todo, String> {
    let todo = Todo::new(create_todo.title, create_todo.description);
    let mut todos = store.write().map_err(|_| "Failed to acquire write lock")?;
    todos.insert(todo.id, todo.clone());
    Ok(todo)
}

pub fn get_all_todos(store: &TodoStore) -> Result<Vec<Todo>, String> {
    let todos = store.read().map_err(|_| "Failed to acquire read lock")?;
    Ok(todos.values().cloned().collect())
}

pub fn get_todo(store: &TodoStore, id: Uuid) -> Result<Option<Todo>, String> {
    let todos = store.read().map_err(|_| "Failed to acquire read lock")?;
    Ok(todos.get(&id).cloned())
}

pub fn update_todo(store: &TodoStore, id: Uuid, update: UpdateTodo) -> Result<Option<Todo>, String> {
    let mut todos = store.write().map_err(|_| "Failed to acquire write lock")?;
    
    if let Some(todo) = todos.get_mut(&id) {
        if let Some(title) = update.title {
            todo.title = title;
        }
        if let Some(description) = update.description {
            todo.description = Some(description);
        }
        if let Some(completed) = update.completed {
            todo.completed = completed;
        }
        Ok(Some(todo.clone()))
    } else {
        Ok(None)
    }
}

pub fn delete_todo(store: &TodoStore, id: Uuid) -> Result<bool, String> {
    let mut todos = store.write().map_err(|_| "Failed to acquire write lock")?;
    Ok(todos.remove(&id).is_some())
} 