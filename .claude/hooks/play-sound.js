#!/usr/bin/env node

/**
 * ConversationResponse Hook - 播放提示音（跨平台版本）
 * 功能：在以下情况播放提示音提醒用户
 * 1. Claude 请求用户输入/选择时
 * 2. 会话完成时
 * 3. 对话完成时
 */

const { exec } = require("child_process");
const platform = process.platform;

// 设置超时，如果没有 stdin 输入就直接播放声音
let hasInput = false;
let inputTimer = setTimeout(() => {
  if (!hasInput) {
    playNotificationSound();
  }
}, 100);

// 从 stdin 读取输入（钩子系统提供的 JSON 数据）
let inputData = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", (chunk) => {
  hasInput = true;
  inputData += chunk;
});

process.stdin.on("end", () => {
  clearTimeout(inputTimer);

  try {
    // 解析输入数据
    const data = inputData.trim() ? JSON.parse(inputData) : {};

    // 检查是否应该播放声音的情况
    const shouldPlaySound =
      // 情况1: Claude 请求用户输入或选择 (存在 ask_user_question)
      (data.ask_user_question || data.requires_user_input) ||
      // 情况2: 会话或对话完成 (conversation_complete 字段为 true)
      (data.conversation_complete === true || data.response_complete === true || data.done === true) ||
      // 情况3: 没有任何特定标记但有内容（默认在对话结束时播放）
      (!data.ask_user_question && inputData.trim().length > 0);

    if (shouldPlaySound) {
      playNotificationSound();
    } else {
      // 不需要播放声音，直接退出
      process.exit(0);
    }
  } catch (error) {
    // JSON 解析失败，默认播放声音（向后兼容）
    playNotificationSound();
  }
});

function playNotificationSound() {
  let command;

  if (platform === "win32") {
    // Windows: 使用 PowerShell 播放系统提示音
    command =
      'powershell -c "(New-Object Media.SoundPlayer \'C:\\\\Windows\\\\Media\\\\notify.wav\').PlaySync()"';
  } else if (platform === "darwin") {
    // macOS: 使用 afplay 播放系统声音
    command = "afplay /System/Library/Sounds/Glass.aiff";
  } else if (platform === "linux") {
    // Linux: 尝试使用 paplay (PulseAudio) 或 aplay (ALSA)
    command =
      "which paplay >/dev/null 2>&1 && paplay /usr/share/sounds/freedesktop/stereo/complete.oga || aplay /usr/share/sounds/alsa/Front_Center.wav 2>/dev/null || echo ''";
  } else {
    // 不支持的平台，静默退出
    process.exit(0);
  }

  exec(command, (error) => {
    if (error) {
      // 静默失败，不打断对话流程
      // console.error('Sound playback failed:', error.message);
    }
    process.exit(0);
  });
}