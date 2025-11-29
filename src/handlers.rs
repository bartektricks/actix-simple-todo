use actix_web::{HttpResponse, Responder, get, post, put, web};
use sea_orm::{ActiveModelTrait, ActiveValue, EntityTrait, IntoActiveModel};
use serde::Deserialize;

use crate::entities::prelude::Todo;
use crate::entities::todo::ActiveModel as TodoActiveModel;
use crate::state;

#[get("/todos")]
pub async fn get_todos(state: web::Data<state::AppState>) -> impl Responder {
    let todos = Todo::find().all(&state.db).await;

    match todos {
        Ok(val) => HttpResponse::Ok().json(val),
        Err(_) => HttpResponse::InternalServerError().json("Internal server error"),
    }
}

#[derive(Deserialize)]
struct CreateTodo {
    name: String,
    description: Option<String>,
}

#[post("/todos")]
pub async fn create_todo(
    state: web::Data<state::AppState>,
    body: web::Json<CreateTodo>,
) -> impl Responder {
    let new_todo = TodoActiveModel {
        name: ActiveValue::Set(body.name.clone()),
        description: ActiveValue::Set(body.description.clone().unwrap_or_default()),
        ..Default::default()
    };

    let todo = new_todo.insert(&state.db).await;

    match todo {
        Ok(val) => HttpResponse::Ok().json(val),
        Err(_) => HttpResponse::InternalServerError().json("Internal server error"),
    }
}

#[derive(Deserialize)]
struct UpdateTodo {
    name: Option<String>,
    description: Option<String>,
    completed: Option<bool>,
}

#[put("/todos/{id}")]
pub async fn update_todo(
    state: web::Data<state::AppState>,
    path: web::Path<i32>,
    body: web::Json<UpdateTodo>,
) -> impl Responder {
    let found_todo = match Todo::find_by_id(*path).one(&state.db).await {
        Ok(Some(todo)) => todo,
        Ok(None) => return HttpResponse::NotFound().json("Todo not found"),
        Err(_) => return HttpResponse::InternalServerError().json("Internal server error"),
    };

    let mut todo_model = found_todo.into_active_model();

    if let Some(ref name) = body.name { todo_model.name = ActiveValue::Set(name.clone()) }

    if let Some(ref description) = body.description { todo_model.description = ActiveValue::Set(description.clone()) }

    if let Some(completed) = body.completed { todo_model.completed = ActiveValue::Set(completed) }

    let updated_todo = todo_model.update(&state.db).await;

    match updated_todo {
        Ok(val) => HttpResponse::Ok().json(val),
        Err(_) => HttpResponse::InternalServerError().json("Internal server error"),
    }
}
