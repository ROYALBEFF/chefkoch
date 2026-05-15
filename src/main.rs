use chefkoch::router::*;
use chefkoch::state::*;
use diesel::prelude::*;
use diesel::r2d2::*;
use dotenvy::dotenv;
use std::env;
use std::sync::Arc;
use tokio::sync::Mutex;
use utoipa_swagger_ui::SwaggerUi;
use std::fs::{OpenOptions, create_dir};

#[tokio::main]
async fn main() {
    dotenv().ok();
    let app_path = &env::home_dir().unwrap().join(".chefkoch");
    if !app_path.exists() {
        create_dir(&app_path).unwrap();
    }

    let log_path = app_path.join("chefkoch.log");
    let log_file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(log_path)
        .unwrap();

    // construct a subscriber that prints formatted traces to stdout
    let subscriber = tracing_subscriber::fmt()
        .with_thread_ids(true)
        .with_thread_names(true)
        .with_target(true)
        .with_writer(log_file)
        .finish();

    // use that subscriber to process traces emitted after this point
    tracing::subscriber::set_global_default(subscriber).expect("Unable to set global tracing subscriber!");

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let connection_manager = ConnectionManager::<PgConnection>::new(database_url);

    let connection_pool = Pool::builder()
        .build(connection_manager)
        .expect("Failed to create connection pool");

    let state = AppState {
        connection_pool: Mutex::new(connection_pool),
    };
    let (app, api) = create_router(Arc::new(state));
    let app = app.merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", api));
    
    tracing::info!("Starting server... Listening on 0.0.0.0:3000!");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
