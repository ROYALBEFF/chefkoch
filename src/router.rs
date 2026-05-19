use super::db::model::*;
use super::db::schema::users::dsl as users_dsl;
use super::db::schema::recipes::dsl as recipes_dsl;
use super::state::AppState;
use axum::Router;
use axum::extract::{Json, Path, State};
use axum::http::StatusCode;
use diesel::prelude::*;
use diesel::result::QueryResult;
use std::sync::Arc;
use utoipa::openapi::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};
use tracing;
use axum_valid::Valid;

#[utoipa::path(
    get, path = "/user/{user_id}",
    responses((status = OK, body = User)),
    params(("user_id" = i32,))
)]
#[tracing::instrument(skip_all)]
async fn get_user(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<i32>,
) -> Result<Json<User>, StatusCode> {
    tracing::info!("Get user with id {}", user_id);
    let mut connection = state.connection_pool.lock().await.get().unwrap();
    let user: User = users_dsl::users
        .select(User::as_select())
        .filter(users_dsl::id.eq(user_id))
        .get_result(&mut connection)
        .map_err(|_| {
            tracing::warn!("User with id {} does not exist!", user_id);
            StatusCode::NOT_FOUND
        })?;

    Ok(Json(user))
}

#[utoipa::path(
    post, path = "/user", 
    request_body = InsertUser,
    responses((status = OK))
)]
#[tracing::instrument(skip_all)]
async fn add_user(State(state): State<Arc<AppState>>, Valid(Json(user)): Valid<Json<InsertUser>>) -> () {
    tracing::info!("Add user {}", user);
    let mut connection = state.connection_pool.lock().await.get().unwrap();
    let result: QueryResult<User> = (&user).insert_into(users_dsl::users).get_result(&mut connection);
    let _ = result.map_err(|_| {tracing::warn!("Inserting user {} failed!", user)});
}

#[utoipa::path(
    get, path = "/recipe/{recipe_id}",
    responses((status = OK, body = Recipe)),
    params(("recipe_id" = i32,))
)]
#[tracing::instrument(skip_all)]
async fn get_recipe(
    State(state): State<Arc<AppState>>, 
    Path(recipe_id): Path<i32>
) -> Result<Json<Recipe>, StatusCode> {
    tracing::info!("Get recipe with id {}", recipe_id);
    let mut connection = state.connection_pool.lock().await.get().unwrap();
    let recipe = recipes_dsl::recipes
        .select(Recipe::as_select())
        .filter(recipes_dsl::id.eq(recipe_id))
        .get_result(&mut connection)
        .map_err(|_| {
            tracing::warn!("Recipe with id {} does not exist!", recipe_id);
            StatusCode::NOT_FOUND
        })?;
    
    return Ok(Json(recipe));
}


#[utoipa::path(
    post, path = "/recipe", 
    request_body = InsertRecipe,
    responses((status = OK))
)]
#[tracing::instrument(skip_all)]
async fn add_recipe(State(state): State<Arc<AppState>>, Json(recipe): Json<InsertRecipe>) -> () {
    tracing::info!("Add recipe {}", recipe);
    let mut connection = state.connection_pool.lock().await.get().unwrap();
    let result: QueryResult<Recipe> = (&recipe).insert_into(recipes_dsl::recipes).get_result(&mut connection);
    let _ = result.map_err(|_| {tracing::warn!("Inserting recipe {} failed!", recipe)});
}

// IMPORTANT: Return type must be Router, not Router<AppState>!
pub fn create_router(state: Arc<AppState>) -> (Router, OpenApi) {
    let (router, api) = OpenApiRouter::new()
        .routes(routes!(get_user, add_user))
        .routes(routes!(get_recipe, add_recipe))
        .split_for_parts();

    let router = router.with_state(state);

    (router, api)
}
