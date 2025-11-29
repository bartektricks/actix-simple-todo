use actix_web::{HttpResponse, Responder, get, web};
use sea_orm::EntityTrait;

use crate::entities::prelude::Todo;
use crate::state;

#[get("/todos")]
pub async fn get_todos(state: web::Data<state::AppState>) -> impl Responder {
    let todos = Todo::find().all(&state.db).await;

    match todos {
        Ok(val) => HttpResponse::Ok().json(val),
        Err(_) => HttpResponse::InternalServerError().json("Internal server error"),
    }
}
