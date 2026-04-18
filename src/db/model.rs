use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Deserialize, Serialize, Identifiable, Queryable, Selectable)]
#[diesel(table_name = super::schema::users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[derive(utoipa::ToSchema)]
pub struct User {
    pub id: i32,
    pub name: String,
    pub password: String,
    pub mail: String,
    #[schema(value_type = String, format = DateTime)]
    pub registered_at: OffsetDateTime,
}

#[derive(Insertable, Deserialize, Serialize)]
#[diesel(table_name = super::schema::users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[derive(utoipa::ToSchema)]
pub struct InsertUser {
    pub name: String,
    pub password: String,
    pub mail: String,
}

#[derive(Identifiable, Queryable, Selectable, Associations)]
#[diesel(belongs_to(User))]
#[diesel(table_name = super::schema::recipes)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Recipe {
    pub id: i32,
    pub user_id: i32,
    pub title: String,
    pub incredients: String,
    pub description: String,
    pub authored_at: OffsetDateTime,
}

#[derive(Insertable)]
#[diesel(table_name = super::schema::recipes)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct InsertRecipe {
    pub user_id: i32,
    pub title: String,
    pub incredients: String,
    pub description: String,
}
