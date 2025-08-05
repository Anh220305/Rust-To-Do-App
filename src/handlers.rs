use axum::{
    extract::{Path, State, Form},
    response::{Html, Redirect},
    http::StatusCode,
};
use askama::Template;
use uuid::Uuid;
use std::str::FromStr;

use crate::models::{Todo, CreateTodo, UpdateTodo};
use crate::store::{TodoStore, get_all_todos, add_todo, update_todo, delete_todo};

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    todos: Vec<Todo>,
}

pub async fn index(State(store): State<TodoStore>) -> Result<Html<String>, StatusCode> {
    match get_all_todos(&store) {
        Ok(todos) => {
            let template = IndexTemplate { todos };
            match template.render() {
                Ok(html) => Ok(Html(html)),
                Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
            }
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[derive(serde::Deserialize)]
pub struct TodoForm {
    title: String,
    description: Option<String>,
}

pub async fn create_todo(
    State(store): State<TodoStore>,
    Form(form): Form<TodoForm>,
) -> Result<Redirect, StatusCode> {
    let description = if form.description.as_ref().map_or(true, |s| s.trim().is_empty()) {
        None
    } else {
        form.description
    };

    let create_todo = CreateTodo {
        title: form.title,
        description,
    };

    match add_todo(&store, create_todo) {
        Ok(_) => Ok(Redirect::to("/")),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn toggle_todo(
    State(store): State<TodoStore>,
    Path(id): Path<String>,
) -> Result<Redirect, StatusCode> {
    let uuid = Uuid::from_str(&id).map_err(|_| StatusCode::BAD_REQUEST)?;

    // First get the current todo to determine its completion status
    match crate::store::get_todo(&store, uuid) {
        Ok(Some(todo)) => {
            let toggle_update = UpdateTodo {
                title: None,
                description: None,
                completed: Some(!todo.completed),
            };
            
            match update_todo(&store, uuid, toggle_update) {
                Ok(Some(_)) => Ok(Redirect::to("/")),
                Ok(None) => Err(StatusCode::NOT_FOUND),
                Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
            }
        }
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn delete_todo_handler(
    State(store): State<TodoStore>,
    Path(id): Path<String>,
) -> Result<Redirect, StatusCode> {
    let uuid = Uuid::from_str(&id).map_err(|_| StatusCode::BAD_REQUEST)?;
    
    match delete_todo(&store, uuid) {
        Ok(true) => Ok(Redirect::to("/")),
        Ok(false) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
} 