use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    pub email: String,
    pub username: String,
    pub password_hash: String,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::UserPantries")]
    UserPantries,
    #[sea_orm(has_many = "super::Recipes")]
    Recipes,
    #[sea_orm(has_many = "super::UserFavorites")]
    UserFavorites,
    #[sea_orm(has_many = "super::RecommendationHistory")]
    RecommendationHistory,
}

impl Related<super::UserPantries> for Entity {
    fn to() -> RelationDef {
        Relation::UserPantries.def()
    }
}

impl Related<super::Recipes> for Entity {
    fn to() -> RelationDef {
        Relation::Recipes.def()
    }
}

impl Related<super::UserFavorites> for Entity {
    fn to() -> RelationDef {
        Relation::UserFavorites.def()
    }
}

impl Related<super::RecommendationHistory> for Entity {
    fn to() -> RelationDef {
        Relation::RecommendationHistory.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
