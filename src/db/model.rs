//! This module provides structs for working with data from the database.

use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use std::fmt::Display;
use regex::Regex;
use thiserror::Error;
use validator::{Validate, ValidationError};

pub struct Email(pub String);

#[derive(Error, Debug, Deserialize, Serialize)]
pub enum UserError {
    #[error("{mail} is not valid email!")]
    InvalidEmail{mail: String}
}

/// The `User` struct corresponds to database entries in the `users` table.
/// This struct cannot be used for insert queries. For this use the [`InsertUser`] struct.
#[derive(Deserialize, Serialize, Identifiable, Queryable, Selectable)]
#[diesel(table_name = super::schema::users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[derive(utoipa::ToSchema)]
pub struct User {
    pub id: i32,
    pub name: String,
    /// User password for signing in. At the moment the password is stored in the database as is. This is very bad!
    pub password: String,
    /// Actually you could put anything inside here, since there is no regular expression checking the string.
    pub mail: String,
    #[schema(value_type = String, format = DateTime)]
    pub registered_at: OffsetDateTime,
}

/// The `InsertUser` struct is used to insert new users into the `users` table.
#[derive(Insertable, Deserialize, Serialize, Debug, utoipa::ToSchema)]
#[diesel(table_name = super::schema::users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[derive(Validate)]
pub struct InsertUser {
    pub name: String,
    pub password: String,
    #[validate(custom(function = "validate_email"))]
    pub mail: String,
}

fn validate_email(mail: &String) -> Result<(), ValidationError> {
    let mail_regex = Regex::new(r".*@.*").unwrap();
    match mail_regex.is_match(mail.as_str()) {
        true => {
            Ok(())
        },
        false => {
            // Using a formatted string here is not possible
            // Formatting the string would give a borrow / view on the original String,
            // whichs lifespan is too short for the ValidationError
            Err(ValidationError::new("Invalid email"))
        } 
    }
}

impl Display for InsertUser {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "User(name: {}, mail: {})", self.name, self.mail)
    }
}

/// The `Recipe` struct corresponds to a database entry in the `recipes` table.
#[derive(Deserialize, Serialize, Identifiable, Queryable, Selectable, Associations)]
#[diesel(belongs_to(User))]
#[diesel(table_name = super::schema::recipes)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[derive(utoipa::ToSchema)]
pub struct Recipe {
    /// Recipe id
    pub id: i32,
    /// User id of the authoring user
    pub user_id: i32,
    /// Recipe title
    pub title: String,
    /// List of incredients
    pub incredients: String,
    /// Recipe description
    pub description: String,
    /// Datetime when this recipe was authored
    #[schema(value_type = String, format = DateTime)]
    pub authored_at: OffsetDateTime,
}

/// The `InsertRecipe` struct is used to insert new recipes into the `recipes` table.
#[derive(Insertable, Deserialize, Serialize)]
#[diesel(table_name = super::schema::recipes)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[derive(utoipa::ToSchema)]
#[derive(Debug)]
pub struct InsertRecipe {
    pub user_id: i32,
    pub title: String,
    pub incredients: String,
    pub description: String,
}

impl Display for InsertRecipe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Recipe(title: {}, user_id: {})", self.title, self.user_id)
    }
}