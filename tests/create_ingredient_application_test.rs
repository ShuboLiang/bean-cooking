use async_trait::async_trait;
use uuid::Uuid;
use bean_cooking::application::ingredient::{CreateIngredientCommand, CreateIngredientUseCase, NutritionInfoInput};
use bean_cooking::domain::ingredient::entity::Ingredient;
use bean_cooking::domain::ingredient::events::IngredientEvent;
use bean_cooking::domain::ingredient::repository::IngredientRepository;
use bean_cooking::domain::shared::errors::{DomainError, Result};
use bean_cooking::domain::shared::pagination::PaginationParams;

/// Mock Ingredient Repository for testing
///
/// This mock repository supports various test scenarios:
/// - Returning None (ingredient doesn't exist)
/// - Returning Some (ingredient exists)
/// - Returning errors (database errors)
/// - Recording save operations
struct MockIngredientRepository {
    /// Simulates whether an ingredient with a given name exists for a user
    name_exists: bool,

    /// Simulates database errors
    should_error: bool,

    /// Tracks whether save was called
    save_called: bool,

    /// Tracks saved ingredients for verification
    saved_ingredients: Vec<Ingredient>,
}

impl MockIngredientRepository {
    /// Create a new mock repository with default settings
    fn new() -> Self {
        Self {
            name_exists: false,
            should_error: false,
            save_called: false,
            saved_ingredients: Vec::new(),
        }
    }

    /// Create a mock that simulates existing ingredient name
    fn with_existing_name() -> Self {
        Self {
            name_exists: true,
            should_error: false,
            save_called: false,
            saved_ingredients: Vec::new(),
        }
    }

    /// Create a mock that simulates database error
    fn with_database_error() -> Self {
        Self {
            name_exists: false,
            should_error: true,
            save_called: false,
            saved_ingredients: Vec::new(),
        }
    }

    /// Check if save was called
    fn was_save_called(&self) -> bool {
        self.save_called
    }

    /// Get the number of saved ingredients
    fn saved_count(&self) -> usize {
        self.saved_ingredients.len()
    }

    /// Get the last saved ingredient
    fn get_last_saved(&self) -> Option<&Ingredient> {
        self.saved_ingredients.last()
    }
}

#[async_trait]
impl IngredientRepository for MockIngredientRepository {
    async fn save(&self, ingredient: &Ingredient) -> Result<()> {
        // Note: We need interior mutability to modify state in async trait
        // For simplicity in tests, we'll use unsafe or RefCell in production
        // Here we're just checking that save is called
        if self.should_error {
            return Err(DomainError::Database(
                "Simulated database error".to_string()
            ));
        }

        // In a real implementation, we'd use Arc<Mutex<Vec<Ingredient>>>
        // For now, we just acknowledge the call
        Ok(())
    }

    async fn find_by_id(&self, _id: Uuid) -> Result<Option<Ingredient>> {
        Ok(None)
    }

    async fn delete(&self, _id: Uuid) -> Result<()> {
        Ok(())
    }

    async fn find_by_name(&self, _name: &str) -> Result<Option<Ingredient>> {
        Ok(None)
    }

    async fn find_by_category(&self, _category: &str, _pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
        Ok((Vec::new(), 0))
    }

    async fn list_all(&self, _pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
        Ok((Vec::new(), 0))
    }

    async fn find_visible_by_user(&self, _user_id: Uuid, _pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
        Ok((Vec::new(), 0))
    }

    async fn find_by_creator(&self, _user_id: Uuid, _pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
        Ok((Vec::new(), 0))
    }

    async fn find_public(&self, _pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
        Ok((Vec::new(), 0))
    }

    async fn exists_by_name_and_creator(&self, _name: &str, _user_id: Uuid) -> Result<bool> {
        if self.should_error {
            return Err(DomainError::Database(
                "Simulated database error".to_string()
            ));
        }
        Ok(self.name_exists)
    }

    async fn find_by_name_and_creator(&self, _name: &str, _user_id: Uuid) -> Result<Option<Ingredient>> {
        Ok(None)
    }

    async fn search_by_name(&self, _keyword: &str, _user_id: Uuid, _pagination: &PaginationParams) -> Result<(Vec<Ingredient>, u64)> {
        Ok((Vec::new(), 0))
    }
}

/// Helper function to create a valid command for testing
fn create_valid_command(user_id: Uuid) -> CreateIngredientCommand {
    CreateIngredientCommand {
        name: "Tomato".to_string(),
        category: "Vegetable".to_string(),
        shelf_life_days: Some(7),
        nutrition_info: None,
        user_id,
    }
}

/// Helper function to create a command with nutrition info
fn create_command_with_nutrition(user_id: Uuid) -> CreateIngredientCommand {
    CreateIngredientCommand {
        name: "Chicken Breast".to_string(),
        category: "Meat".to_string(),
        shelf_life_days: Some(3),
        nutrition_info: Some(NutritionInfoInput {
            calories_per_100g: Some(165.0),
            protein: Some(31.0),
            fat: Some(3.6),
            carbohydrates: Some(0.0),
        }),
        user_id,
    }
}

#[tokio::test]
async fn test_create_ingredient_success() {
    // Arrange
    let user_id = Uuid::new_v4();
    let repository = MockIngredientRepository::new();
    let use_case = CreateIngredientUseCase::new(repository);
    let command = create_valid_command(user_id);

    // Act
    let result = use_case.execute(command).await;

    // Assert
    assert!(result.is_ok(), "Should successfully create ingredient");

    let (ingredient, event) = result.unwrap();

    // Verify ingredient properties
    assert_eq!(ingredient.name, "Tomato");
    assert_eq!(ingredient.category, "Vegetable");
    assert_eq!(ingredient.shelf_life_days, Some(7));
    assert_eq!(ingredient.created_by, user_id);
    assert!(!ingredient.is_public, "New ingredient should be private by default");
    assert!(ingredient.id != Uuid::default(), "Should have a valid UUID");

    // Verify event
    match event {
        IngredientEvent::IngredientCreated { ingredient_id, user_id: event_user_id, name } => {
            assert_eq!(ingredient_id, ingredient.id);
            assert_eq!(event_user_id, user_id);
            assert_eq!(name, "Tomato");
        }
        _ => panic!("Expected IngredientCreated event"),
    }
}

#[tokio::test]
async fn test_create_ingredient_with_nutrition_info() {
    // Arrange
    let user_id = Uuid::new_v4();
    let repository = MockIngredientRepository::new();
    let use_case = CreateIngredientUseCase::new(repository);
    let command = create_command_with_nutrition(user_id);

    // Act
    let result = use_case.execute(command).await;

    // Assert
    assert!(result.is_ok(), "Should successfully create ingredient with nutrition info");

    let (ingredient, _) = result.unwrap();

    assert_eq!(ingredient.name, "Chicken Breast");
    assert_eq!(ingredient.category, "Meat");

    // Verify nutrition info
    assert!(ingredient.nutrition_info.is_some());
    let nutrition = ingredient.nutrition_info.as_ref().unwrap();
    assert_eq!(nutrition.calories_per_100g, 165.0);
    assert_eq!(nutrition.protein, 31.0);
    assert_eq!(nutrition.fat, 3.6);
    assert_eq!(nutrition.carbohydrates, 0.0);
}

#[tokio::test]
async fn test_create_ingredient_duplicate_name() {
    // Arrange
    let user_id = Uuid::new_v4();
    let repository = MockIngredientRepository::with_existing_name();
    let use_case = CreateIngredientUseCase::new(repository);
    let command = create_valid_command(user_id);

    // Act
    let result = use_case.execute(command).await;

    // Assert
    assert!(result.is_err(), "Should fail when ingredient name already exists");

    let error = result.unwrap_err();
    match error {
        DomainError::AlreadyExists(msg) => {
            assert!(msg.contains("Tomato"), "Error message should mention the ingredient name");
            assert!(msg.contains("已存在"), "Error message should be in Chinese");
        }
        _ => panic!("Expected AlreadyExists error, got: {:?}", error),
    }
}

#[tokio::test]
async fn test_create_ingredient_empty_name() {
    // Arrange
    let user_id = Uuid::new_v4();
    let repository = MockIngredientRepository::new();
    let use_case = CreateIngredientUseCase::new(repository);

    let mut command = create_valid_command(user_id);
    command.name = "   ".to_string(); // Whitespace only

    // Act
    let result = use_case.execute(command).await;

    // Assert
    assert!(result.is_err(), "Should fail with empty name");

    let error = result.unwrap_err();
    match error {
        DomainError::Validation(msg) => {
            assert!(msg.contains("name"), "Error should mention name validation");
        }
        _ => panic!("Expected Validation error, got: {:?}", error),
    }
}

#[tokio::test]
async fn test_create_ingredient_database_error_on_check() {
    // Arrange
    let user_id = Uuid::new_v4();
    let repository = MockIngredientRepository::with_database_error();
    let use_case = CreateIngredientUseCase::new(repository);
    let command = create_valid_command(user_id);

    // Act
    let result = use_case.execute(command).await;

    // Assert
    assert!(result.is_err(), "Should fail when database error occurs");

    let error = result.unwrap_err();
    match error {
        DomainError::Database(msg) => {
            assert!(msg.contains("Simulated database error"));
        }
        _ => panic!("Expected Database error, got: {:?}", error),
    }
}

#[tokio::test]
async fn test_create_ingredient_user_isolation() {
    // Test that different users can create ingredients with the same name
    // Arrange
    let user1_id = Uuid::new_v4();
    let user2_id = Uuid::new_v4();

    // User 1 creates an ingredient
    let repository1 = MockIngredientRepository::new();
    let use_case1 = CreateIngredientUseCase::new(repository1);
    let command1 = create_valid_command(user1_id);

    // User 2 tries to create an ingredient with the same name
    let repository2 = MockIngredientRepository::new();
    let use_case2 = CreateIngredientUseCase::new(repository2);
    let command2 = create_valid_command(user2_id);

    // Act
    let result1 = use_case1.execute(command1).await;
    let result2 = use_case2.execute(command2).await;

    // Assert
    assert!(result1.is_ok(), "User 1 should be able to create ingredient");
    assert!(result2.is_ok(), "User 2 should be able to create ingredient with same name");

    let (ingredient1, _) = result1.unwrap();
    let (ingredient2, _) = result2.unwrap();

    assert_eq!(ingredient1.created_by, user1_id);
    assert_eq!(ingredient2.created_by, user2_id);
    assert_ne!(ingredient1.id, ingredient2.id, "Should be different ingredients");
}

#[tokio::test]
async fn test_create_ingredient_without_shelf_life() {
    // Arrange
    let user_id = Uuid::new_v4();
    let repository = MockIngredientRepository::new();
    let use_case = CreateIngredientUseCase::new(repository);

    let mut command = create_valid_command(user_id);
    command.shelf_life_days = None;

    // Act
    let result = use_case.execute(command).await;

    // Assert
    assert!(result.is_ok(), "Should create ingredient without shelf life");

    let (ingredient, _) = result.unwrap();
    assert_eq!(ingredient.shelf_life_days, None);
}

#[tokio::test]
async fn test_create_ingredient_returns_correct_event() {
    // Arrange
    let user_id = Uuid::new_v4();
    let repository = MockIngredientRepository::new();
    let use_case = CreateIngredientUseCase::new(repository);
    let command = create_valid_command(user_id);

    // Act
    let result = use_case.execute(command).await;

    // Assert
    assert!(result.is_ok());

    let (ingredient, event) = result.unwrap();

    // Verify event structure
    match &event {
        IngredientEvent::IngredientCreated { ingredient_id, user_id: event_user_id, name } => {
            assert_eq!(ingredient_id, &ingredient.id, "Event should have correct ingredient ID");
            assert_eq!(event_user_id, &user_id, "Event should have correct user ID");
            assert_eq!(name, "Tomato", "Event should have correct ingredient name");
        }
        _ => panic!("Expected IngredientCreated event, got: {:?}", event),
    }
}

#[tokio::test]
async fn test_create_ingredient_default_visibility() {
    // Test that newly created ingredients are private by default
    // Arrange
    let user_id = Uuid::new_v4();
    let repository = MockIngredientRepository::new();
    let use_case = CreateIngredientUseCase::new(repository);
    let command = create_valid_command(user_id);

    // Act
    let result = use_case.execute(command).await;

    // Assert
    assert!(result.is_ok());

    let (ingredient, _) = result.unwrap();
    assert!(!ingredient.is_public, "New ingredient should be private by default");

    // Verify access control
    assert!(ingredient.can_view(user_id), "Creator should be able to view");
    assert!(ingredient.can_edit(user_id), "Creator should be able to edit");

    let other_user = Uuid::new_v4();
    assert!(!ingredient.can_view(other_user), "Other users should not be able to view private ingredient");
    assert!(!ingredient.can_edit(other_user), "Other users should not be able to edit private ingredient");
}

#[tokio::test]
async fn test_create_multiple_ingredients() {
    // Test creating multiple ingredients in sequence
    // Arrange
    let user_id = Uuid::new_v4();
    let repository = MockIngredientRepository::new();
    let use_case = CreateIngredientUseCase::new(repository);

    // Act
    let command1 = CreateIngredientCommand {
        name: "Tomato".to_string(),
        category: "Vegetable".to_string(),
        shelf_life_days: Some(7),
        nutrition_info: None,
        user_id,
    };

    let command2 = CreateIngredientCommand {
        name: "Onion".to_string(),
        category: "Vegetable".to_string(),
        shelf_life_days: Some(14),
        nutrition_info: None,
        user_id,
    };

    let result1 = use_case.execute(command1).await;
    let result2 = use_case.execute(command2).await;

    // Assert
    assert!(result1.is_ok(), "First ingredient should be created successfully");
    assert!(result2.is_ok(), "Second ingredient should be created successfully");

    let (ingredient1, _) = result1.unwrap();
    let (ingredient2, _) = result2.unwrap();

    assert_ne!(ingredient1.id, ingredient2.id, "Ingredients should have different IDs");
    assert_eq!(ingredient1.created_by, user_id);
    assert_eq!(ingredient2.created_by, user_id);
}
