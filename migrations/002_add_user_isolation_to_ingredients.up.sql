-- migrations/002_add_user_isolation_to_ingredients.up.sql
--
-- ⚠️  WARNING: This migration will DELETE ALL EXISTING DATA ⚠️
-- This is a destructive migration that will clear all ingredients, recipes,
-- and related data as requested by the user for a fresh start.
-- DO NOT run this in production without proper backup and approval.
--
-- Migration purpose: Add user isolation to ingredients table
-- - Add created_by field to track which user created each ingredient
-- - Add is_public field to allow sharing ingredients between users
-- - Add foreign key constraint with CASCADE delete (by design)
-- - Note: CASCADE delete means deleting a user will delete all their ingredients
--   This is intentional - user deletion confirmation will be implemented at API layer

START TRANSACTION;

-- Step 1: Clear existing data (user requested fresh start)
-- Using TRUNCATE for better performance on large datasets
TRUNCATE TABLE recipe_ingredients;
TRUNCATE TABLE recipes;
TRUNCATE TABLE user_pantries;
TRUNCATE TABLE ingredients;

-- Step 2: Add user association field
ALTER TABLE ingredients
ADD COLUMN created_by UUID NOT NULL COMMENT 'Ingredient creator user ID';

-- Step 3: Add public visibility flag
ALTER TABLE ingredients
ADD COLUMN is_public BOOLEAN DEFAULT FALSE COMMENT 'Whether ingredient is shared with other users';

-- Step 4: Add foreign key constraint
-- Note: ON DELETE CASCADE is intentional - when a user is deleted, all their ingredients are deleted
-- User deletion confirmation/transfer will be implemented at the application layer
ALTER TABLE ingredients
ADD CONSTRAINT fk_ingredients_user
FOREIGN KEY (created_by) REFERENCES users(id) ON DELETE CASCADE;

-- Step 5: Add indexes for query optimization
-- Index names prefixed with table name to avoid conflicts
CREATE INDEX idx_ingredients_created_by ON ingredients(created_by);
CREATE INDEX idx_ingredients_is_public ON ingredients(is_public);
-- Composite index optimized for queries filtering by both visibility and creator
CREATE INDEX idx_ingredients_public_visible ON ingredients(is_public, created_by);

-- Step 6: Add unique constraint (same user cannot have duplicate ingredient names)
ALTER TABLE ingredients
ADD CONSTRAINT uk_user_ingredient_name
UNIQUE KEY (created_by, name);

COMMIT;
