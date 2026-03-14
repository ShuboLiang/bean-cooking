use uuid::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecipeEvent {
    RecipeCreated { recipe_id: Uuid },
    RecipeUpdated { recipe_id: Uuid },
}