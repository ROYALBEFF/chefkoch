use diesel::prelude::*;
use diesel::r2d2::*;
use tokio::sync::Mutex;

#[derive(Debug)]
pub struct AppState {
    pub connection_pool: Mutex<Pool<ConnectionManager<PgConnection>>>,
}
