use bean_cooking::domain::user::value_objects::{Email, PantryItem};
use bean_cooking::domain::user::entity::User;
use uuid::Uuid;

#[test]
fn test_add_to_pantry_new_item() {
    // Create a valid user
    let mut user = User::new(
        "test@example.com".to_string(),
        "Test User".to_string(),
        "hashed_password".to_string()
    ).expect("Valid user").0;  // Extract User from tuple

    // Add a new item to empty pantry
    let ingredient_id = Uuid::new_v4();
    let pantry_item = PantryItem::new(
        ingredient_id,
        1.5,
        "kg".to_string(),
        None
    ).expect("Valid pantry item");

    let result = user.add_to_pantry(pantry_item);

    assert!(result.is_ok(), "Should successfully add new pantry item");
    assert_eq!(user.pantry.len(), 1, "Pantry should have 1 item");
    assert_eq!(user.pantry[0].ingredient_id, ingredient_id, "Ingredient ID should match");
}

#[test]
fn test_add_to_pantry_existing_item_updates_amount() {
    // Create a user with an item already in pantry
    let ingredient_id = Uuid::new_v4();

    let mut user = User::new(
        "test@example.com".to_string(),
        "Test User".to_string(),
        "hashed_password".to_string()
    ).expect("Valid user").0;  // Extract User from tuple

    // Add initial item
    let pantry_item = PantryItem::new(
        ingredient_id,
        1.0,
        "kg".to_string(),
        None
    ).expect("Valid pantry item");
    user.add_to_pantry(pantry_item).expect("Should add initial item");

    // Add same ingredient again with additional amount
    let pantry_item2 = PantryItem::new(
        ingredient_id,
        0.5,
        "kg".to_string(),
        None
    ).expect("Valid pantry item");
    user.add_to_pantry(pantry_item2).expect("Should update existing item");

    assert_eq!(user.pantry.len(), 1, "Pantry should still have 1 item");
    assert_eq!(user.pantry[0].amount, 1.5, "Amount should be updated to 1.5");
}

#[test]
fn test_add_to_pantry_multiple_items() {
    let mut user = User::new(
        "test@example.com".to_string(),
        "Test User".to_string(),
        "hashed_password".to_string()
    ).expect("Valid user").0;  // Extract User from tuple

    // Add multiple different ingredients
    for i in 0..5 {
        let ingredient_id = Uuid::new_v4();
        let pantry_item = PantryItem::new(
            ingredient_id,
            1.0,
            "unit".to_string(),
            None
        ).expect("Valid pantry item");
        user.add_to_pantry(pantry_item).expect("Should add item");
    }

    assert_eq!(user.pantry.len(), 5, "Pantry should have 5 items");
}

#[test]
fn test_add_to_pantry_event_includes_ingredient_id() {
    let mut user = User::new(
        "test@example.com".to_string(),
        "Test User".to_string(),
        "hashed_password".to_string()
    ).expect("Valid user");

    let user_id = user.0.id;  // Extract user_id from User

    let ingredient_id = Uuid::new_v4();
    let pantry_item = PantryItem::new(
        ingredient_id,
        1.0,
        "kg".to_string(),
        None
    ).expect("Valid pantry item");

    let result = user.0.add_to_pantry(pantry_item);

    assert!(result.is_ok(), "Should successfully add pantry item");

    let event = result.unwrap();
    match event {
        bean_cooking::domain::user::events::UserEvent::IngredientAddedToPantry { user_id: event_user_id, ingredient_id: event_ingredient_id } => {
            assert_eq!(event_user_id, user_id, "Event should include correct user ID");
            assert_eq!(event_ingredient_id, ingredient_id, "Event should include correct ingredient ID");
        },
        _ => panic!("Expected IngredientAddedToPantry event"),
    }
}

