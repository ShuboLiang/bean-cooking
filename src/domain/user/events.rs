use uuid::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UserEvent {
    IngredientAddedToPantry { user_id: Uuid, ingredient_id: Uuid },
    UserRegistered { user_id: Uuid },
}
