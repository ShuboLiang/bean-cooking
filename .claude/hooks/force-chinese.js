#!/usr/bin/env node

/**
 * UserPromptSubmit Hook - 强制中文回复（跨平台版本）
 * 功能：确保AI所有回复都使用中文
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

// 强制中文回复指令
const instructions = `
### 指令：强制中文回复（必须执行）

**重要规则：**
1. 你必须使用中文回复所有内容
2. 代码注释必须使用中文
3. 变量名、函数名、关键字等代码语法可以使用英文
4. 技术术语可以保留英文原文，但需用中文解释
5. 错误信息、日志输出必须用中文说明

**示例：**

✅ 正确：
\`\`\`rust
// 用户实体结构体
pub struct User {
    id: Uuid,      // 用户唯一标识
    name: String,  // 用户姓名
}
\`\`\`

❌ 错误：
\`\`\`rust
// User entity struct
pub struct User {
    id: Uuid,
    name: String,
}
\`\`\`

**对话示例：**

用户：Create a new user
AI：好的，我来帮你创建一个新用户。

用户：What's the best practice for error handling in Rust?
AI：在Rust中，最佳实践是使用Result<T, E>类型进行错误处理...

---

**严格遵守：**
- 即使代码中的技术文档是英文，你的解释和说明也必须用中文
- 不要混合中英文，除非是技术术语
- 保持中文回复的流畅性和专业性
`;

try {
  console.log(instructions);
  process.exit(0);
} catch (error) {
  console.error("Chinese language hook error:", error.message);
  process.exit(1);
}
