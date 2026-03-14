#!/usr/bin/env node

/**
 * UserPromptSubmit Hook - 强制技能评估（跨平台版本）
 * 功能：开发场景下，将 Skills 激活率从约 25% 提升到 90% 以上
 */

const fs = require("fs");

// 从 stdin 读取用户输入
let inputData = "";
try {
  inputData = fs.readFileSync(0, "utf8");
} catch {
  process.exit(0);
}

let input;
try {
  input = JSON.parse(inputData);
} catch {
  process.exit(0);
}

// 检测是否是斜杠命令（如 /xxx）
const prompt = (input.prompt || "").trim();
const isSlashCommand = /\/\^?[\s\S]*$/.test(prompt.split(/\s/)[0]);

if (isSlashCommand) {
  // 斜杠命令，跳过技能评估
  process.exit(0);
}

// === 强制技能激活流程（必须执行）===

const instructions = `
### 指令：强制技能激活流程（必须执行）

#### 步骤 1 - 评估（必须在响应中明确展示）
针对以下每个技能，筛选：[技能名] - 是/否 - [理由]

**可用技能列表：**

**开发流程类：**
- superpowers:brainstorming - 创意工作/新功能/组件开发/行为修改（必须先使用）
- superpowers:writing-plans - 多步骤任务的实施计划
- superpowers:executing-plans - 执行书面实施计划
- superpowers:test-driven-development - 新功能实现/bug修复（TDD方法）
- superpowers:systematic-debugging - 任何bug/测试失败/异常行为
- superpowers:verification-before-completion - 声称工作完成前必须验证
- superpowers:finishing-a-development-branch - 实现完成后的集成工作
- superpowers:dispatching-parallel-agents - 面对多个独立任务并行执行
- superpowers:subagent-driven-development - 执行具有独立任务的实施计划
- superpowers:writing-skills - 创建新技能/编辑现有技能/验证技能
- superpowers:using-git-worktrees - 需要隔离工作空间的特性开发

**代码质量类：**
- simplify - 检查代码重用性/质量/效率
- superpowers:requesting-code-review - 完成任务/实现主要功能后
- code-analyzer - 静态代码分析和复杂度度量
- superpowers:receiving-code-review - 收到代码审查反馈时

**文档类：**
- code-documentation-code-explain - 解释复杂代码/概念/系统行为
- code-explanation - 向特定受众解释代码/概念/系统行为
- codebase-documenter - 生成代码库文档/架构说明
- codebase-summarizer - 生成架构文档/入门指南
- api-documentation-generator - 生成API文档
- dev-onboarding-builder - 创建开发者入门文档

**架构设计类：**
- clean-ddd-hexagonal - DDD/Hexagonal/Clean架构/微服务设计
- api-design - REST API设计/接口规范
- database-schema-design - 数据库架构设计和优化

**前端开发类：**
- frontend-ui-ux-engineer - 需要高质量UI/UX设计时
- frontend-design - 创建前端界面/组件/应用
- ant-design - Ant Design组件选择/主题/SSR/可访问性/性能/路由/CRUD/AI聊天UI模式
- vercel-composition-patterns - React组件重构/组合模式
- vercel-react-best-practices - React/Next.js代码优化
- vercel-react-native-skills - React Native/Expo应用
- web-design-guidelines - UI代码审查/可访问性检查

**后端开发类：**
- claude-api - 使用Claude API/Anthropic SDK构建应用

**Rust开发类：**
- rust-async-patterns - Rust异步编程/Tokio/并发模式
- rust-best-practices - Rust最佳实践/惯用代码/所有权模式

**部署类：**
- deploy-to-vercel - 部署应用到Vercel

**其他专用类：**
- story-generator - 生成关于物理学家的图形小说叙事
- find-skills - 查找和安装技能
- humanizer-zh - 去除中文文本中的AI生成痕迹，使文本更自然

#### 步骤 2 - 激活（紧接步骤1立即执行）
如果任何技能为"是" → 立即为每个相关技能使用 Skill(技能名) 工具
如果所有技能为"否" → 说明"不需要技能"并继续

#### 步骤 3 - 实现
只有在步骤 2 完成后，才能开始实现。

---

**关键规则：**
1. 你必须在步骤 2 调用 Skill() 工具，不要跳过直接实现
2. 评估（步骤 1）如果不激活（步骤 2）就毫无价值
3. 多个技能相关时，全部激活
4. **superpowers:brainstorming** 在任何创意工作前必须首先使用

**正确流程示例：**

用户问："帮我开发一个优惠券管理功能"

评估结果：
- superpowers:brainstorming: 是 - 新功能开发，必须先头脑风暴
- superpowers:writing-plans: 是 - 需要多步骤实施计划
- superpowers:test-driven-development: 是 - 新功能开发应使用TDD
- clean-ddd-hexagonal: 是 - 涉及业务模块和架构设计
- database-schema-design: 是 - 需要设计优惠券相关数据表
- frontend-design: 否 - 用户未要求前端页面

激活技能：
> Skill(superpowers:brainstorming)
> Skill(superpowers:writing-plans)
> Skill(superpowers:test-driven-development)
> Skill(clean-ddd-hexagonal)
> Skill(database-schema-design)

[只有完成上述步骤后才开始实现]

---

**更多示例：**

用户问："我的React应用性能很差，帮我优化"

评估结果：
- superpowers:systematic-debugging: 是 - 需要先诊断性能问题
- vercel-react-best-practices: 是 - React性能优化最佳实践
- code-analyzer: 是 - 静态代码分析找出性能瓶颈
- simplify: 是 - 检查代码重用性和效率

激活技能：
> Skill(superpowers:systematic-debugging)
> Skill(vercel-react-best-practices)
> Skill(code-analyzer)
> Skill(simplify)
`;

try {
  console.log(instructions);
  process.exit(0);
} catch (error) {
  console.error("Skill evaluation hook error:", error.message);
  process.exit(1);
}
