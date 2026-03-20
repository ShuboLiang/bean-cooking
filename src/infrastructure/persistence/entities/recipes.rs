use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "recipes")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub difficulty: String,
    pub cooking_time_minutes: i32,
    pub servings: i32,
    pub created_by: String,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::Users",
        from = "Column::CreatedBy",
        to = "super::users::Column::Id"
    )]
    Users,
    #[sea_orm(has_many = "super::RecipeIngredients")]
    RecipeIngredients,
    #[sea_orm(has_many = "super::RecipeSteps")]
    RecipeSteps,
    #[sea_orm(has_many = "super::UserFavorites")]
    UserFavorites,
}

impl Related<super::Users> for Entity {
    fn to() -> RelationDef {
        Relation::Users.def()
    }
}

impl Related<super::RecipeIngredients> for Entity {
    fn to() -> RelationDef {
        Relation::RecipeIngredients.def()
    }
}

impl Related<super::RecipeSteps> for Entity {
    fn to() -> RelationDef {
        Relation::RecipeSteps.def()
    }
}

impl Related<super::UserFavorites> for Entity {
    fn to() -> RelationDef {
        Relation::UserFavorites.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
