-- migrations/002_add_user_isolation_to_ingredients.up.sql

-- 步骤1: 清空现有数据(用户要求重新开始)
DELETE FROM recipe_ingredients;
DELETE FROM recipes;
DELETE FROM user_pantries;
DELETE FROM ingredients;

-- 步骤2: 添加用户关联字段
ALTER TABLE ingredients
ADD COLUMN created_by UUID NOT NULL COMMENT '食材创建者ID';

-- 步骤3: 添加公开标识字段
ALTER TABLE ingredients
ADD COLUMN is_public BOOLEAN DEFAULT FALSE COMMENT '是否公开给其他用户';

-- 步骤4: 添加外键约束
ALTER TABLE ingredients
ADD CONSTRAINT fk_ingredients_user
FOREIGN KEY (created_by) REFERENCES users(id) ON DELETE CASCADE;

-- 步骤5: 添加索引(查询优化)
CREATE INDEX idx_ingredients_created_by ON ingredients(created_by);
CREATE INDEX idx_ingredients_is_public ON ingredients(is_public);
CREATE INDEX idx_ingredients_public_visible ON ingredients(is_public, created_by);

-- 步骤6: 添加唯一约束(同一用户不能有重名食材)
ALTER TABLE ingredients
ADD CONSTRAINT uk_user_ingredient_name
UNIQUE KEY (created_by, name);
