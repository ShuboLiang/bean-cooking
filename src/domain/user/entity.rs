use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::domain::user::value_objects::{Email, PantryItem};
use crate::domain::user::events::UserEvent;
use crate::domain::shared::errors::{DomainError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub email: Email,
    pub username: String,
    pub password_hash: String,
    pub pantry: Vec<PantryItem>,
    pub favorite_recipes: Vec<Uuid>,
    pub created_at: DateTime<Utc>,
}

impl User {
    pub fn new(
        email: String,
        username: String,
        password_hash: String,
    ) -> Result<(Self, UserEvent)> {
        let email = Email::new(email)?;
        let user = Self {
            id: Uuid::new_v4(),
            email,
            username,
            password_hash,
            pantry: Vec::new(),
            favorite_recipes: Vec::new(),
            created_at: Utc::now(),
        };
        let event = UserEvent::UserRegistered { user_id: user.id };
        Ok((user, event))
    }

    pub fn add_to_pantry(&mut self, item: PantryItem) -> Result<UserEvent> {
        // Check if ingredient already exists in pantry
        if let Some(existing) = self.pantry.iter_mut().find(|p| p.ingredient_id == item.ingredient_id) {
            existing.amount += item.amount;
        } else {
            self.pantry.push(item);
        }
        Ok(UserEvent::IngredientAddedToPantry {
            user_id: self.id,
            ingredient_id: self.pantry.last().unwrap().ingredient_id,
        })
    }

    pub fn remove_from_pantry(&mut self, ingredient_id: Uuid) -> Result<()> {
        if let Some(pos) = self.pantry.iter().position(|p| p.ingredient_id == ingredient_id) {
            self.pantry.remove(pos);
            Ok(())
        } else {
            Err(DomainError::NotFound("Ingredient not found in pantry".to_string()))
        }
    }

    pub fn add_favorite_recipe(&mut self, recipe_id: Uuid) -> Result<()> {
        if self.favorite_recipes.contains(&recipe_id) {
            return Err(DomainError::AlreadyExists("Recipe already in favorites".to_string()));
        }
        self.favorite_recipes.push(recipe_id);
        Ok(())
    }

    pub fn remove_favorite_recipe(&mut self, recipe_id: Uuid) -> Result<()> {
        if let Some(pos) = self.favorite_recipes.iter().position(|&id| id == recipe_id) {
            self.favorite_recipes.remove(pos);
            Ok(())
        } else {
            Err(DomainError::NotFound("Recipe not in favorites".to_string()))
        }
    }

    pub fn verify_password(&self, password: &str) -> bool {
        bcrypt::verify(password, &self.password_hash).unwrap_or(false)
    }
}
