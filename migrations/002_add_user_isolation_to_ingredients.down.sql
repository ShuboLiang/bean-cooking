-- migrations/002_add_user_isolation_to_ingredients.down.sql
--
-- ⚠️  WARNING: This migration will DELETE USER ISOLATION DATA ⚠️
-- Running this rollback will:
-- - Remove all ingredient ownership (created_by column)
-- - Remove all visibility settings (is_public column)
-- This data cannot be recovered unless you have a backup.
--
-- DOWN migration to rollback user isolation changes
-- This reverses the UP migration by removing constraints, indexes, and columns

START TRANSACTION;

-- Step 1: Drop unique constraint
ALTER TABLE ingredients DROP CONSTRAINT uk_user_ingredient_name;

-- Step 2: Drop indexes
DROP INDEX idx_ingredients_public_visible ON ingredients;
DROP INDEX idx_ingredients_is_public ON ingredients;
DROP INDEX idx_ingredients_created_by ON ingredients;

-- Step 3: Drop foreign key constraint
ALTER TABLE ingredients DROP CONSTRAINT fk_ingredients_user;

-- Step 4: Drop added columns
ALTER TABLE ingredients DROP COLUMN is_public;
ALTER TABLE ingredients DROP COLUMN created_by;

COMMIT;
