#!/usr/bin/env node

/**
 * ConversationResponse Hook - 播放提示音（跨平台版本）
 * 功能：对话完成时播放提示音提醒用户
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

// 从 stdin 读取输入（钩子系统可能会提供数据）
let inputData = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", (chunk) => {
  hasInput = true;
  inputData += chunk;
});

process.stdin.on("end", () => {
  clearTimeout(inputTimer);
  // 不需要处理输入数据，直接播放声音
  playNotificationSound();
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