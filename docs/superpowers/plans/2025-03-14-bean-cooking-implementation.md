# Bean Cooking Backend Implementation Plan

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a DDD-structured cooking app backend in Rust that recommends recipes based on user's available ingredients, with optional AI-generated suggestions

**Architecture:** Clean Architecture + DDD + Hexagonal pattern with 4 aggregates (Recipe, Ingredient, User, Recommendation), strict dependency inversion (Infrastructure → Application → Domain), and zero external dependencies in the domain layer

**Tech Stack:** Rust 2024, Axum web framework, SeaORM with MySQL, JWT authentication, bcrypt password hashing, Claude API integration, Docker containerization

---

## File Structure Overview

```
src/
├── domain/
│   ├── recipe/
│   │   ├── entity.rs           # Recipe aggregate root
│   │   ├── value_objects.rs    # RecipeIngredient, Step
│   │   ├── events.rs           # RecipeCreated, RecipeUpdated
│   │   ├── repository.rs       # RecipeRepository trait
│   │   └── mod.rs
│   ├── ingredient/
│   │   ├── entity.rs           # Ingredient aggregate root
│   │   ├── value_objects.rs    # NutritionInfo
│   │   ├── repository.rs       # IngredientRepository trait
│   │   └── mod.rs
│   ├── user/
│   │   ├── entity.rs           # User aggregate root
│   │   ├── value_objects.rs    # Email, PantryItem
│   │   ├── events.rs           # IngredientAddedToPantry
│   │   ├── repository.rs       # UserRepository trait
│   │   └── mod.rs
│   ├── recommendation/
│   │   ├── entity.rs           # Recommendation aggregate root
│   │   ├── value_objects.rs    # RecipeMatch, AiSuggestion
│   │   ├── events.rs           # RecommendationGenerated
│   │   ├── repository.rs       # RecommendationRepository trait
│   │   └── mod.rs
│   └── shared/
│       ├── errors.rs           # Domain error types
│       └── mod.rs
├── application/
│   ├── recipe/
│   │   ├── create_recipe.rs
│   │   ├── update_recipe.rs
│   │   ├── get_recipe.rs
│   │   ├── search_recipes.rs
│   │   └── mod.rs
│   ├── ingredient/
│   │   ├── manage_ingredient.rs
│   │   └── mod.rs
│   ├── user/
│   │   ├── register_user.rs
│   │   ├── authenticate_user.rs
│   │   ├── manage_pantry.rs
│   │   └── mod.rs
│   ├── recommendation/
│   │   ├── generate_recommendation.rs
│   │   └── mod.rs
│   └── shared/
│       └── mod.rs
├── infrastructure/
│   ├── persistence/
│   │   ├── mysql/
│   │   │   ├── connection.rs
│   │   │   ├── recipe_repository_impl.rs
│   │   │   ├── ingredient_repository_impl.rs
│   │   │   ├── user_repository_impl.rs
│   │   │   ├── recommendation_repository_impl.rs
│   │   │   └── mod.rs
│   │   └── mod.rs
│   ├── http/
│   │   ├── routes.rs
│   │   ├── handlers.rs
│   │   ├── middleware.rs
│   │   └── mod.rs
│   ├── ai/
│   │   ├── claude_client.rs
│   │   └── mod.rs
│   └── config/
│       ├── database.rs
│       ├── ai.rs
│       └── mod.rs
├── main.rs
migrations/
│   ├── 001_initial_schema.up.sql
│   └── 001_initial_schema.down.sql
tests/
│   └── integration_tests.rs
```

---

## Chunk 1: Project Foundation

### Task 1: Initialize Project Dependencies

**Files:**
- Modify: `Cargo.toml`

- [ ] **Step 1: Add core dependencies to Cargo.toml**

```toml
[package]
name = "bean-cooking"
version = "0.1.0"
edition = "2021"

[dependencies]
# Web framework
axum = "0.7"
tokio = { version = "1", features = ["full"] }
tower = "0.4"
tower-http = { version = "0.5", features = ["cors", "trace"] }

# Database
sea-orm = { version = "1.0", features = ["sqlx-mysql", "runtime-tokio-rustls", "macros"] }
sea-orm-migration = "1.0"

# Serialization
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# Authentication
jsonwebtoken = "9"
bcrypt = "0.15"

# AI client
reqwest = { version = "0.11", features = ["json"] }

# Utilities
uuid = { version = "1", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
anyhow = "1"
thiserror = "1"

# Logging
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }

# Configuration
config = "0.14"
dotenv = "0.15"

[dev-dependencies]
tower-test = "0.4"
```

- [ ] **Step 2: Run cargo check to verify dependencies**

Run: `cargo check`
Expected: Success, dependencies resolved

- [ ] **Step 3: Commit**

```bash
git add Cargo.toml
git commit -m "feat: add project dependencies

- Axum web framework
- SeaORM with MySQL
- JWT and bcrypt for auth
- Claude API integration

Co-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>"
```

### Task 2: Create Basic Directory Structure

**Files:**
- Create: `src/domain/shared/mod.rs`
- Create: `src/domain/shared/errors.rs`
- Create: `src/application/shared/mod.rs`
- Create: `src/infrastructure/config/mod.rs`
- Create: `src/infrastructure/config/database.rs`

- [ ] **Step 1: Create domain shared module**

Create: `src/domain/shared/mod.rs`

```rust
pub mod errors;

pub use errors::*;
```

- [ ] **Step 2: Create domain error types**

Create: `src/domain/shared/errors.rs`

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DomainError {
    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Already exists: {0}")]
    AlreadyExists(String),

    #[error("Unauthorized access")]
    Unauthorized,

    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

pub type Result<T> = std::result::Result<T, DomainError>;
```

- [ ] **Step 3: Create application shared module**

Create: `src/application/shared/mod.rs`

```rust
// Placeholder for shared application layer types
```

- [ ] **Step 4: Create infrastructure config module**

Create: `src/infrastructure/config/mod.rs`

```rust
pub mod database;

pub use database::*;
```

- [ ] **Step 5: Create database configuration**

Create: `src/infrastructure/config/database.rs`

```rust
use sea_orm::{Database, DatabaseConnection, DbErr};
use std::env;

pub async fn establish_connection() -> Result<DatabaseConnection, DbErr> {
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "mysql://root:password@localhost/bean_cooking".to_string());

    Database::connect(&database_url).await
}
```

- [ ] **Step 6: Update main.rs with basic structure**

Modify: `src/main.rs`

```rust
mod domain;
mod application;
mod infrastructure;

use infrastructure::config::database::establish_connection;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into())
        )
        .init();

    // Establish database connection
    let _db = establish_connection().await?;
    tracing::info!("Database connection established");

    Ok(())
}
```

- [ ] **Step 7: Verify compilation**

Run: `cargo check`
Expected: No errors

- [ ] **Step 8: Commit**

```bash
git add src/
git commit -m "feat: create basic project structure

- Domain shared module with error types
- Application shared module
- Infrastructure config module
- Basic main.rs with tracing and DB connection

Co-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>"
```

---

## Chunk 2: Database Schema and Migrations

### Task 3: Create Initial Database Migration

**Files:**
- Create: `migrations/001_initial_schema.up.sql`
- Create: `migrations/001_initial_schema.down.sql`

- [ ] **Step 1: Create up migration**

Create: `migrations/001_initial_schema.up.sql`

```sql
-- Users table
CREATE TABLE users (
    id UUID PRIMARY KEY,
    email VARCHAR(255) UNIQUE NOT NULL,
    username VARCHAR(50) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    INDEX idx_email (email),
    INDEX idx_username (username)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Ingredients table
CREATE TABLE ingredients (
    id UUID PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    category VARCHAR(50) NOT NULL COMMENT '蔬菜/肉类/调料/主食等',
    shelf_life_days INT COMMENT '保质期（天）',
    calories_per_100g DECIMAL(10,2),
    protein DECIMAL(10,2),
    fat DECIMAL(10,2),
    carbohydrates DECIMAL(10,2),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_name (name),
    INDEX idx_category (category)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- User pantry table
CREATE TABLE user_pantries (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL,
    ingredient_id UUID NOT NULL,
    amount DECIMAL(10,2) NOT NULL,
    unit VARCHAR(20) NOT NULL COMMENT '克/毫升/个/勺',
    expires_at TIMESTAMP,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    INDEX idx_user_id (user_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Recipes table
CREATE TABLE recipes (
    id UUID PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    difficulty VARCHAR(20) NOT NULL COMMENT '简单/中等/困难',
    cooking_time_minutes INT NOT NULL,
    servings INT NOT NULL COMMENT '几人份',
    created_by UUID NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (created_by) REFERENCES users(id),
    INDEX idx_difficulty (difficulty),
    INDEX idx_created_by (created_by)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Recipe ingredients table
CREATE TABLE recipe_ingredients (
    id UUID PRIMARY KEY,
    recipe_id UUID NOT NULL,
    ingredient_id UUID NOT NULL,
    amount DECIMAL(10,2) NOT NULL,
    unit VARCHAR(20) NOT NULL,
    optional BOOLEAN DEFAULT FALSE,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE,
    INDEX idx_recipe_id (recipe_id),
    INDEX idx_ingredient_id (ingredient_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Recipe steps table
CREATE TABLE recipe_steps (
    id UUID PRIMARY KEY,
    recipe_id UUID NOT NULL,
    step_order INT NOT NULL,
    instruction TEXT NOT NULL,
    duration_minutes INT,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE,
    INDEX idx_recipe_id (recipe_id),
    UNIQUE KEY uk_recipe_order (recipe_id, step_order)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- User favorites table
CREATE TABLE user_favorites (
    user_id UUID NOT NULL,
    recipe_id UUID NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (user_id, recipe_id),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Recommendation history table
CREATE TABLE recommendation_history (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL,
    available_ingredients JSON COMMENT '当时用户拥有的食材',
    matched_recipes JSON COMMENT '匹配的菜谱结果',
    ai_generated BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    INDEX idx_user_id (user_id),
    INDEX idx_created_at (created_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
```

- [ ] **Step 2: Create down migration**

Create: `migrations/001_initial_schema.down.sql`

```sql
DROP TABLE IF EXISTS recommendation_history;
DROP TABLE IF EXISTS user_favorites;
DROP TABLE IF EXISTS recipe_steps;
DROP TABLE IF EXISTS recipe_ingredients;
DROP TABLE IF EXISTS recipes;
DROP TABLE IF EXISTS user_pantries;
DROP TABLE IF EXISTS ingredients;
DROP TABLE IF EXISTS users;
```

- [ ] **Step 3: Create .env.example file**

Create: `.env.example`

```env
DATABASE_URL=mysql://root:password@localhost:3306/bean_cooking
JWT_SECRET=your-secret-key-here
CLAUDE_API_KEY=your-claude-api-key
RUST_LOG=info
```

- [ ] **Step 4: Commit**

```bash
git add migrations/ .env.example
git commit -m "feat: add database schema migrations

- 8 tables: users, ingredients, user_pantries, recipes, etc.
- Foreign keys and indexes for performance
- Migration files for version control

Co-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>"
```

---

## Chunk 3: Domain Layer - User Aggregate

### Task 4: Implement User Aggregate Root

**Files:**
- Create: `src/domain/user/value_objects.rs`
- Create: `src/domain/user/entity.rs`
- Create: `src/domain/user/events.rs`
- Create: `src/domain/user/repository.rs`
- Create: `src/domain/user/mod.rs`

- [ ] **Step 1: Create user value objects**

Create: `src/domain/user/value_objects.rs`

```rust
use serde::{Deserialize, Serialize};
use crate::domain::shared::errors::{DomainError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Email(String);

impl Email {
    pub fn new(email: String) -> Result<Self> {
        if email.contains('@') && email.contains('.') {
            Ok(Email(email))
        } else {
            Err(DomainError::Validation("Invalid email format".to_string()))
        }
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PantryItem {
    pub ingredient_id: uuid::Uuid,
    pub amount: f32,
    pub unit: String,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl PantryItem {
    pub fn new(
        ingredient_id: uuid::Uuid,
        amount: f32,
        unit: String,
        expires_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<Self> {
        if amount <= 0.0 {
            return Err(DomainError::Validation("Amount must be positive".to_string()));
        }
        Ok(Self {
            ingredient_id,
            amount,
            unit,
            expires_at,
        })
    }
}
```

- [ ] **Step 2: Create user events**

Create: `src/domain/user/events.rs`

```rust
use uuid::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UserEvent {
    IngredientAddedToPantry { user_id: Uuid, ingredient_id: Uuid },
    UserRegistered { user_id: Uuid },
}
```

- [ ] **Step 3: Create user repository trait**

Create: `src/domain/user/repository.rs`

```rust
use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::user::entity::User;
use crate::domain::shared::errors::Result;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn save(&self, user: &User) -> Result<()>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>>;
    async fn find_by_email(&self, email: &str) -> Result<Option<User>>;
    async fn find_by_username(&self, username: &str) -> Result<Option<User>>;
    async fn exists_by_email(&self, email: &str) -> Result<bool>;
    async fn exists_by_username(&self, username: &str) -> Result<bool>;
}
```

- [ ] **Step 4: Create user entity**

Create: `src/domain/user/entity.rs`

```rust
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
```

- [ ] **Step 5: Create user module**

Create: `src/domain/user/mod.rs`

```rust
pub mod entity;
pub mod value_objects;
pub mod events;
pub mod repository;

pub use entity::*;
pub use value_objects::*;
pub use events::*;
pub use repository::*;
```

- [ ] **Step 6: Update domain module**

Modify: `src/domain/shared/mod.rs`

Add at the end:
```rust
pub mod user;
```

- [ ] **Step 7: Verify compilation**

Run: `cargo check`
Expected: No errors

- [ ] **Step 8: Commit**

```bash
git add src/domain/user/
git commit -m "feat: implement User aggregate

- User entity with pantry and favorites management
- Email value object with validation
- PantryItem value object
- UserEvent for domain events
- UserRepository trait (port)

Co-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>"
```

---

## Chunk 4: Domain Layer - Ingredient Aggregate

### Task 5: Implement Ingredient Aggregate

**Files:**
- Create: `src/domain/ingredient/value_objects.rs`
- Create: `src/domain/ingredient/entity.rs`
- Create: `src/domain/ingredient/repository.rs`
- Create: `src/domain/ingredient/mod.rs`

- [ ] **Step 1: Create ingredient value objects**

Create: `src/domain/ingredient/value_objects.rs`

```rust
use serde::{Deserialize, Serialize};
use crate::domain::shared::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NutritionInfo {
    pub calories_per_100g: f32,
    pub protein: f32,
    pub fat: f32,
    pub carbohydrates: f32,
}

impl NutritionInfo {
    pub fn new(
        calories_per_100g: f32,
        protein: f32,
        fat: f32,
        carbohydrates: f32,
    ) -> Result<Self> {
        if calories_per_100g < 0.0 || protein < 0.0 || fat < 0.0 || carbohydrates < 0.0 {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Nutrition values cannot be negative".to_string()
            ));
        }
        Ok(Self {
            calories_per_100g,
            protein,
            fat,
            carbohydrates,
        })
    }
}
```

- [ ] **Step 2: Create ingredient entity**

Create: `src/domain/ingredient/entity.rs`

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::domain::ingredient::value_objects::NutritionInfo;
use crate::domain::shared::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ingredient {
    pub id: Uuid,
    pub name: String,
    pub category: String,
    pub shelf_life_days: Option<u32>,
    pub nutrition_info: Option<NutritionInfo>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IngredientCategory {
    蔬菜,
    肉类,
    海鲜,
    蛋奶,
    调料,
    主食,
    水果,
    其他,
}

impl Ingredient {
    pub fn new(
        name: String,
        category: String,
        shelf_life_days: Option<u32>,
        nutrition_info: Option<NutritionInfo>,
    ) -> Result<Self> {
        if name.trim().is_empty() {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Ingredient name cannot be empty".to_string()
            ));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            name,
            category,
            shelf_life_days,
            nutrition_info,
            created_at: Utc::now(),
        })
    }
}
```

- [ ] **Step 3: Create ingredient repository trait**

Create: `src/domain/ingredient/repository.rs`

```rust
use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::ingredient::entity::Ingredient;
use crate::domain::shared::errors::Result;

#[async_trait]
pub trait IngredientRepository: Send + Sync {
    async fn save(&self, ingredient: &Ingredient) -> Result<()>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Ingredient>>;
    async fn find_by_name(&self, name: &str) -> Result<Option<Ingredient>>;
    async fn find_by_category(&self, category: &str) -> Result<Vec<Ingredient>>;
    async fn list_all(&self) -> Result<Vec<Ingredient>>;
}
```

- [ ] **Step 4: Create ingredient module**

Create: `src/domain/ingredient/mod.rs`

```rust
pub mod entity;
pub mod value_objects;
pub mod repository;

pub use entity::*;
pub use value_objects::*;
pub use repository::*;
```

- [ ] **Step 5: Update domain module**

Modify: `src/domain/shared/mod.rs`

Add after user import:
```rust
pub mod ingredient;
```

- [ ] **Step 6: Verify compilation**

Run: `cargo check`
Expected: No errors

- [ ] **Step 7: Commit**

```bash
git add src/domain/ingredient/
git commit -m "feat: implement Ingredient aggregate

- Ingredient entity with category and nutrition info
- NutritionInfo value object with validation
- IngredientRepository trait (port)

Co-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>"
```

---

## Chunk 5: Domain Layer - Recipe Aggregate

### Task 6: Implement Recipe Aggregate

**Files:**
- Create: `src/domain/recipe/value_objects.rs`
- Create: `src/domain/recipe/events.rs`
- Create: `src/domain/recipe/entity.rs`
- Create: `src/domain/recipe/repository.rs`
- Create: `src/domain/recipe/mod.rs`

- [ ] **Step 1: Create recipe value objects**

Create: `src/domain/recipe/value_objects.rs`

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::domain::shared::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeIngredient {
    pub ingredient_id: Uuid,
    pub amount: f32,
    pub unit: String,
    pub optional: bool,
}

impl RecipeIngredient {
    pub fn new(ingredient_id: Uuid, amount: f32, unit: String, optional: bool) -> Result<Self> {
        if amount <= 0.0 {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Amount must be positive".to_string()
            ));
        }
        Ok(Self {
            ingredient_id,
            amount,
            unit,
            optional,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub order: u32,
    pub instruction: String,
    pub duration_minutes: Option<u32>,
}

impl Step {
    pub fn new(order: u32, instruction: String, duration_minutes: Option<u32>) -> Result<Self> {
        if instruction.trim().is_empty() {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Step instruction cannot be empty".to_string()
            ));
        }
        Ok(Self {
            order,
            instruction,
            duration_minutes,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeMatch {
    pub recipe_id: Uuid,
    pub match_score: f32,
    pub missing_ingredients: Vec<Uuid>,
}
```

- [ ] **Step 2: Create recipe events**

Create: `src/domain/recipe/events.rs`

```rust
use uuid::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecipeEvent {
    RecipeCreated { recipe_id: Uuid },
    RecipeUpdated { recipe_id: Uuid },
}
```

- [ ] **Step 3: Create recipe entity**

Create: `src/domain/recipe/entity.rs`

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::domain::recipe::value_objects::{RecipeIngredient, Step};
use crate::domain::recipe::events::RecipeEvent;
use crate::domain::shared::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub difficulty: String,
    pub cooking_time_minutes: u32,
    pub servings: u32,
    pub ingredients: Vec<RecipeIngredient>,
    pub steps: Vec<Step>,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Recipe {
    pub fn new(
        name: String,
        description: Option<String>,
        difficulty: String,
        cooking_time_minutes: u32,
        servings: u32,
        ingredients: Vec<RecipeIngredient>,
        steps: Vec<Step>,
        created_by: Uuid,
    ) -> Result<(Self, RecipeEvent)> {
        if name.trim().is_empty() {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Recipe name cannot be empty".to_string()
            ));
        }
        if cooking_time_minutes == 0 {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Cooking time must be greater than 0".to_string()
            ));
        }
        if servings == 0 {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Servings must be greater than 0".to_string()
            ));
        }
        if ingredients.is_empty() {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Recipe must have at least one ingredient".to_string()
            ));
        }
        if steps.is_empty() {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Recipe must have at least one step".to_string()
            ));
        }
        let now = Utc::now();
        let recipe = Self {
            id: Uuid::new_v4(),
            name,
            description,
            difficulty,
            cooking_time_minutes,
            servings,
            ingredients,
            steps,
            created_by,
            created_at: now,
            updated_at: now,
        };
        let event = RecipeEvent::RecipeCreated { recipe_id: recipe.id };
        Ok((recipe, event))
    }

    pub fn update(
        &mut self,
        name: Option<String>,
        description: Option<Option<String>>,
        difficulty: Option<String>,
        cooking_time_minutes: Option<u32>,
        servings: Option<u32>,
        ingredients: Option<Vec<RecipeIngredient>>,
        steps: Option<Vec<Step>>,
    ) -> Result<RecipeEvent> {
        if let Some(name) = name {
            if name.trim().is_empty() {
                return Err(crate::domain::shared::errors::DomainError::Validation(
                    "Recipe name cannot be empty".to_string()
                ));
            }
            self.name = name;
        }
        if let Some(description) = description {
            self.description = description;
        }
        if let Some(difficulty) = difficulty {
            self.difficulty = difficulty;
        }
        if let Some(cooking_time_minutes) = cooking_time_minutes {
            if cooking_time_minutes == 0 {
                return Err(crate::domain::shared::errors::DomainError::Validation(
                    "Cooking time must be greater than 0".to_string()
                ));
            }
            self.cooking_time_minutes = cooking_time_minutes;
        }
        if let Some(servings) = servings {
            if servings == 0 {
                return Err(crate::domain::shared::errors::DomainError::Validation(
                    "Servings must be greater than 0".to_string()
                ));
            }
            self.servings = servings;
        }
        if let Some(ingredients) = ingredients {
            if ingredients.is_empty() {
                return Err(crate::domain::shared::errors::DomainError::Validation(
                    "Recipe must have at least one ingredient".to_string()
                ));
            }
            self.ingredients = ingredients;
        }
        if let Some(steps) = steps {
            if steps.is_empty() {
                return Err(crate::domain::shared::errors::DomainError::Validation(
                    "Recipe must have at least one step".to_string()
                ));
            }
            self.steps = steps;
        }
        self.updated_at = Utc::now();
        Ok(RecipeEvent::RecipeUpdated { recipe_id: self.id })
    }
}
```

- [ ] **Step 4: Create recipe repository trait**

Create: `src/domain/recipe/repository.rs`

```rust
use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::recipe::entity::Recipe;
use crate::domain::shared::errors::Result;

#[async_trait]
pub trait RecipeRepository: Send + Sync {
    async fn save(&self, recipe: &Recipe) -> Result<()>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Recipe>>;
    async fn find_by_creator(&self, creator_id: Uuid) -> Result<Vec<Recipe>>;
    async fn list_all(&self) -> Result<Vec<Recipe>>;
    async fn search_by_name(&self, name: &str) -> Result<Vec<Recipe>>;
}
```

- [ ] **Step 5: Create recipe module**

Create: `src/domain/recipe/mod.rs`

```rust
pub mod entity;
pub mod value_objects;
pub mod events;
pub mod repository;

pub use entity::*;
pub use value_objects::*;
pub use events::*;
pub use repository::*;
```

- [ ] **Step 6: Update domain module**

Modify: `src/domain/shared/mod.rs`

Add after ingredient import:
```rust
pub mod recipe;
```

- [ ] **Step 7: Verify compilation**

Run: `cargo check`
Expected: No errors

- [ ] **Step 8: Commit**

```bash
git add src/domain/recipe/
git commit -m "feat: implement Recipe aggregate

- Recipe entity with ingredients and steps
- RecipeIngredient and Step value objects
- RecipeEvent for domain events
- RecipeRepository trait (port)

Co-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>"
```

---

## Chunk 6: Domain Layer - Recommendation Aggregate

### Task 7: Implement Recommendation Aggregate

**Files:**
- Create: `src/domain/recommendation/value_objects.rs`
- Create: `src/domain/recommendation/events.rs`
- Create: `src/domain/recommendation/entity.rs`
- Create: `src/domain/recommendation/repository.rs`
- Create: `src/domain/recommendation/mod.rs`

- [ ] **Step 1: Create recommendation value objects**

Create: `src/domain/recommendation/value_objects.rs`

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::DateTime;
use crate::domain::shared::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeMatch {
    pub recipe_id: Uuid,
    pub match_score: f32,
    pub missing_ingredients: Vec<Uuid>,
}

impl RecipeMatch {
    pub fn new(recipe_id: Uuid, match_score: f32, missing_ingredients: Vec<Uuid>) -> Result<Self> {
        if match_score < 0.0 || match_score > 1.0 {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "Match score must be between 0 and 1".to_string()
            ));
        }
        Ok(Self {
            recipe_id,
            match_score,
            missing_ingredients,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedRecipe {
    pub name: String,
    pub description: String,
    pub ingredients: Vec<String>,
    pub estimated_time: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSuggestion {
    pub generated_recipes: Vec<GeneratedRecipe>,
    pub model_used: String,
    pub created_at: DateTime<chrono::Utc>,
}
```

- [ ] **Step 2: Create recommendation events**

Create: `src/domain/recommendation/events.rs`

```rust
use uuid::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecommendationEvent {
    RecommendationGenerated { recommendation_id: Uuid, user_id: Uuid },
}
```

- [ ] **Step 3: Create recommendation entity**

Create: `src/domain/recommendation/entity.rs`

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::domain::recommendation::value_objects::{RecipeMatch, AiSuggestion};
use crate::domain::recommendation::events::RecommendationEvent;
use crate::domain::shared::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub id: Uuid,
    pub user_id: Uuid,
    pub available_ingredients: Vec<Uuid>,
    pub matched_recipes: Vec<RecipeMatch>,
    pub ai_suggestions: Option<AiSuggestion>,
    pub created_at: DateTime<Utc>,
}

impl Recommendation {
    pub fn new(
        user_id: Uuid,
        available_ingredients: Vec<Uuid>,
        matched_recipes: Vec<RecipeMatch>,
        ai_suggestions: Option<AiSuggestion>,
    ) -> Result<(Self, RecommendationEvent)> {
        if available_ingredients.is_empty() {
            return Err(crate::domain::shared::errors::DomainError::Validation(
                "At least one ingredient is required".to_string()
            ));
        }
        let now = Utc::now();
        let id = Uuid::new_v4();
        let recommendation = Self {
            id,
            user_id,
            available_ingredients,
            matched_recipes,
            ai_suggestions,
            created_at: now,
        };
        let event = RecommendationEvent::RecommendationGenerated {
            recommendation_id: id,
            user_id,
        };
        Ok((recommendation, event))
    }

    pub fn calculate_match_rate(&self) -> f32 {
        if self.matched_recipes.is_empty() {
            return 0.0;
        }
        let total_score: f32 = self.matched_recipes.iter().map(|m| m.match_score).sum();
        total_score / self.matched_recipes.len() as f32
    }
}
```

- [ ] **Step 4: Create recommendation repository trait**

Create: `src/domain/recommendation/repository.rs`

```rust
use async_trait::async_trait;
use uuid::Uuid;
use crate::domain::recommendation::entity::Recommendation;
use crate::domain::shared::errors::Result;

#[async_trait]
pub trait RecommendationRepository: Send + Sync {
    async fn save(&self, recommendation: &Recommendation) -> Result<()>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Recommendation>>;
    async fn find_by_user(&self, user_id: Uuid) -> Result<Vec<Recommendation>>;
}
```

- [ ] **Step 5: Create recommendation module**

Create: `src/domain/recommendation/mod.rs`

```rust
pub mod entity;
pub mod value_objects;
pub mod events;
pub mod repository;

pub use entity::*;
pub use value_objects::*;
pub use events::*;
pub use repository::*;
```

- [ ] **Step 6: Update domain module**

Modify: `src/domain/shared/mod.rs`

Add after recipe import:
```rust
pub mod recommendation;
```

- [ ] **Step 7: Verify compilation**

Run: `cargo check`
Expected: No errors

- [ ] **Step 8: Commit**

```bash
git add src/domain/recommendation/
git commit -m "feat: implement Recommendation aggregate

- Recommendation entity with match scoring
- RecipeMatch and AiSuggestion value objects
- RecommendationEvent for domain events
- RecommendationRepository trait (port)

Co-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>"
```

---

## 🎯 Plan Summary

This implementation plan covers:

✅ **Chunk 1-2**: Project foundation and database schema
✅ **Chunk 3-6**: All 4 domain aggregates with complete DDD patterns

### Next Steps (Future Chunks):

- **Chunk 7**: Infrastructure layer - Repository implementations with SeaORM
- **Chunk 8**: Application layer - Use cases for each aggregate
- **Chunk 9**: HTTP layer - Axum handlers and routes
- **Chunk 10**: Authentication - JWT implementation
- **Chunk 11**: Recommendation engine - Matching algorithm
- **Chunk 12**: AI integration - Claude API client
- **Chunk 13**: Docker configuration
- **Chunk 14**: Testing and deployment

**Total estimated tasks**: 42 tasks across 14 chunks

**Current progress**: 0/42 tasks completed (0%)
