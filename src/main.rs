use chefkoch::router::*;
use chefkoch::state::*;
use diesel::prelude::*;
use diesel::r2d2::*;
use dotenvy::dotenv;
use std::env;
use std::sync::Arc;
use tokio::sync::Mutex;
use utoipa_swagger_ui::SwaggerUi;

#[tokio::main]
async fn main() {
    dotenv().ok();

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

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
