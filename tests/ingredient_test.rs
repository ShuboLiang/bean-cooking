use bean_cooking::domain::ingredient::entity::Ingredient;
use bean_cooking::domain::shared::errors::DomainError;
use uuid::Uuid;

#[test]
fn test_ingredient_creation_success() {
    let user_id = Uuid::new_v4();
    let ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        Some(21),
        None,
        user_id,
    ).unwrap();

    assert_eq!(ingredient.name, "鸡蛋");
    assert_eq!(ingredient.created_by, user_id);
    assert_eq!(ingredient.is_public, false);  // 默认私有
}

#[test]
fn test_ingredient_empty_name_fails() {
    let user_id = Uuid::new_v4();
    let result = Ingredient::new(
        "".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        user_id,
    );

    assert!(result.is_err());
    match result {
        Err(DomainError::Validation(msg)) => {
            assert!(msg.contains("不能为空") || msg.contains("empty"));
        }
        _ => panic!("Expected Validation error"),
    }
}

#[test]
fn test_make_public() {
    let user_id = Uuid::new_v4();
    let mut ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        user_id,
    ).unwrap();

    assert_eq!(ingredient.is_public, false);

    ingredient.make_public();
    assert_eq!(ingredient.is_public, true);
}

#[test]
fn test_make_private() {
    let user_id = Uuid::new_v4();
    let mut ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        user_id,
    ).unwrap();

    ingredient.make_public();
    assert_eq!(ingredient.is_public, true);

    ingredient.make_private();
    assert_eq!(ingredient.is_public, false);
}

#[test]
fn test_toggle_visibility() {
    let user_id = Uuid::new_v4();
    let mut ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        user_id,
    ).unwrap();

    assert_eq!(ingredient.is_public, false);

    let is_public = ingredient.toggle_visibility();
    assert_eq!(is_public, true);
    assert_eq!(ingredient.is_public, true);

    let is_public = ingredient.toggle_visibility();
    assert_eq!(is_public, false);
    assert_eq!(ingredient.is_public, false);
}

#[test]
fn test_can_view_owner() {
    let user_id = Uuid::new_v4();
    let ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        user_id,
    ).unwrap();

    // 所有者可以查看
    assert!(ingredient.can_view(user_id));
}

#[test]
fn test_can_view_public_ingredient() {
    let owner_id = Uuid::new_v4();
    let other_user_id = Uuid::new_v4();
    let mut ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        owner_id,
    ).unwrap();

    ingredient.make_public();

    // 其他用户可以查看公开食材
    assert!(ingredient.can_view(other_user_id));
}

#[test]
fn test_cannot_view_private_ingredient() {
    let owner_id = Uuid::new_v4();
    let other_user_id = Uuid::new_v4();
    let ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        owner_id,
    ).unwrap();

    // 其他用户不能查看私有食材
    assert!(!ingredient.can_view(other_user_id));
}

#[test]
fn test_only_owner_can_edit() {
    let owner_id = Uuid::new_v4();
    let other_user_id = Uuid::new_v4();
    let mut ingredient = Ingredient::new(
        "鸡蛋".to_string(),
        "蛋奶".to_string(),
        None,
        None,
        owner_id,
    ).unwrap();

    ingredient.make_public();

    // 即使公开,也只有所有者可以编辑
    assert!(ingredient.can_edit(owner_id));
    assert!(!ingredient.can_edit(other_user_id));
}