use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "ingredients")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    pub name: String,
    /// 存储分类的字符串表示（如："蔬菜", "肉类" 等）
    pub category: String,
    pub shelf_life_days: Option<i32>,
    pub calories_per_100g: Option<Decimal>,
    pub protein: Option<Decimal>,
    pub fat: Option<Decimal>,
    pub carbohydrates: Option<Decimal>,
    pub created_at: DateTimeUtc,
    pub created_by: String,
    pub is_public: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::Users",
        from = "Column::CreatedBy",
        to = "super::users::Column::Id"
    )]
    Users,
    #[sea_orm(has_many = "super::UserPantries")]
    UserPantries,
    #[sea_orm(has_many = "super::RecipeIngredients")]
    RecipeIngredients,
}

impl Related<super::Users> for Entity {
    fn to() -> RelationDef {
        Relation::Users.def()
    }
}

impl Related<super::UserPantries> for Entity {
    fn to() -> RelationDef {
        Relation::UserPantries.def()
    }
}

impl Related<super::RecipeIngredients> for Entity {
    fn to() -> RelationDef {
        Relation::RecipeIngredients.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
