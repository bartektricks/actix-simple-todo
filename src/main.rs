use std::env;

use actix_web::{App, HttpServer, web};
use dotenv::dotenv;
use sea_orm::Database;

mod entities;
mod handlers;
mod state;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let db = Database::connect(database_url)
        .await
        .expect("Failed to connect to database");

    let state = web::Data::new(state::AppState::new(db.clone()));

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .service(handlers::get_todos)
            .service(handlers::create_todo)
            .service(handlers::update_todo)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
