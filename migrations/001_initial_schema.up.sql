-- Users table
CREATE TABLE users (
    id CHAR(36) CHARACTER SET ascii PRIMARY KEY,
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
    id CHAR(36) CHARACTER SET ascii PRIMARY KEY,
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
    id CHAR(36) CHARACTER SET ascii PRIMARY KEY,
    user_id CHAR(36) CHARACTER SET ascii NOT NULL,
    ingredient_id CHAR(36) CHARACTER SET ascii NOT NULL,
    amount DECIMAL(10,2) NOT NULL,
    unit VARCHAR(20) NOT NULL COMMENT '克/毫升/个/勺',
    expires_at TIMESTAMP,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    INDEX idx_user_id (user_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Recipes table
CREATE TABLE recipes (
    id CHAR(36) CHARACTER SET ascii PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    difficulty VARCHAR(20) NOT NULL COMMENT '简单/中等/困难',
    cooking_time_minutes INT NOT NULL,
    servings INT NOT NULL COMMENT '几人份',
    created_by CHAR(36) CHARACTER SET ascii NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (created_by) REFERENCES users(id),
    INDEX idx_difficulty (difficulty),
    INDEX idx_created_by (created_by)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Recipe ingredients table
CREATE TABLE recipe_ingredients (
    id CHAR(36) CHARACTER SET ascii PRIMARY KEY,
    recipe_id CHAR(36) CHARACTER SET ascii NOT NULL,
    ingredient_id CHAR(36) CHARACTER SET ascii NOT NULL,
    amount DECIMAL(10,2) NOT NULL,
    unit VARCHAR(20) NOT NULL,
    optional BOOLEAN DEFAULT FALSE,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE,
    INDEX idx_recipe_id (recipe_id),
    INDEX idx_ingredient_id (ingredient_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Recipe steps table
CREATE TABLE recipe_steps (
    id CHAR(36) CHARACTER SET ascii PRIMARY KEY,
    recipe_id CHAR(36) CHARACTER SET ascii NOT NULL,
    step_order INT NOT NULL,
    instruction TEXT NOT NULL,
    duration_minutes INT,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE,
    INDEX idx_recipe_id (recipe_id),
    UNIQUE KEY uk_recipe_order (recipe_id, step_order)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- User favorites table
CREATE TABLE user_favorites (
    user_id CHAR(36) CHARACTER SET ascii NOT NULL,
    recipe_id CHAR(36) CHARACTER SET ascii NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (user_id, recipe_id),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Recommendation history table
CREATE TABLE recommendation_history (
    id CHAR(36) CHARACTER SET ascii PRIMARY KEY,
    user_id CHAR(36) CHARACTER SET ascii NOT NULL,
    available_ingredients JSON COMMENT '当时用户拥有的食材',
    matched_recipes JSON COMMENT '匹配的菜谱结果',
    ai_generated BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    INDEX idx_user_id (user_id),
    INDEX idx_created_at (created_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
