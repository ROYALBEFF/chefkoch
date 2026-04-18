use super::db::model::*;
use super::db::schema::users::dsl::*;
use super::state::AppState;
use axum::Router;
use axum::extract::{Json, Path, State};
use axum::http::StatusCode;
use diesel::prelude::*;
use std::sync::Arc;
use utoipa::openapi::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};

#[utoipa::path(
    get, path = "/user/{userid}",
    responses((status = OK, body = User)),
    params(("user_id" = i32,))
)]
async fn get_user(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<i32>,
) -> Result<Json<User>, StatusCode> {
    let mut connection = state.connection_pool.lock().await.get().unwrap();
    let user: User = users
        .select(User::as_select())
        .filter(id.eq(user_id))
        .get_result(&mut connection)
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(user))
}

#[utoipa::path(
    post, path = "/user", 
    request_body = InsertUser,
    responses((status = OK))
)]
async fn add_user(State(state): State<Arc<AppState>>, Json(user): Json<InsertUser>) -> () {
    let mut connection = state.connection_pool.lock().await.get().unwrap();
    let _: User = user
        .insert_into(users)
        .get_result(&mut connection)
        .expect("Inserting user failed!");
}

// IMPORTANT: Return type must be Router, not Router<AppState>!
pub fn create_router(state: Arc<AppState>) -> (Router, OpenApi) {
    let (router, api) = OpenApiRouter::new()
        .routes(routes!(get_user, add_user))
        .split_for_parts();

    let router = router.with_state(state);

    (router, api)
}
