# 多按键冷却计时器 WebView2 重构 — 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 将 AHK 原生 Gui 界面重构为 Neutron.ahk (IE/Trident) HTML 界面，实现美观的倒计时窗口和历史记录功能。

**Architecture:** AHK v1.1 负责全局热键捕获、防抖和系统托盘；Neutron.ahk 内嵌 IE 引擎渲染 HTML/CSS/JS 界面；AHK 通过 `neutron.wnd` 调用 JS 函数更新界面，JS 通过 `ahk.functionName()` 调用 AHK 函数控制窗口行为。

**Tech Stack:** AutoHotkey v1.1 + Neutron.ahk + HTML/CSS/JS (IE Trident 引擎)

---

## File Structure

| File | Responsibility |
|------|---------------|
| `Neutron.ahk` | Neutron 库文件（从 GitHub 下载） |
| `timer.ahk` | AHK 主脚本：配置读取、热键注册、防抖、Neutron 窗口管理、系统托盘 |
| `ui/index.html` | 计时器窗口 HTML（内嵌 CSS + JS） |
| `config.ini` | 用户配置（不变） |

---

### Task 1: 下载 Neutron.ahk 库

**Files:**
- Create: `Neutron.ahk`

- [ ] **Step 1: 下载 Neutron.ahk**

从 https://github.com/G33kDude/Neutron.ahk 下载 `Neutron.ahk` 文件到项目根目录。该文件是单文件库，约 400 行，包含 `NeutronWindow` 类。

- [ ] **Step 2: 验证文件存在**

确认 `Neutron.ahk` 包含 `class NeutronWindow` 定义。

---

### Task 2: 创建 HTML 界面

**Files:**
- Create: `ui/index.html`

- [ ] **Step 1: 创建 ui 目录并编写 index.html**

创建 `ui/index.html`，包含完整的 HTML + CSS + JS。关键要求：

**CSS 部分：**
- body: 无 margin，背景色默认 `#C8E6C9`（绿色），`user-select: none`
- 计时器数字：24px 加粗，居中
- 技能名称：10px，居中
- 操作栏：置顶复选框 + 隐藏按钮，水平排列
- 历史记录区：顶部分割线，每条记录 10px 字号，格式 `HH:MM:SS  用时 MM:SS`
- 红色状态 class: `body.expired { background: #E57373 }`

**JS 部分：**
- 全局状态对象数组，每个计时器包含：`name`, `cooldownSecs`, `remainSecs`, `running`, `startTime`, `history[]`
- `initTimers(timersConfig)`: 接收 AHK 传入的配置数组，初始化状态，渲染窗口
- `onHotkey(timerIndex)`: 核心函数
  - 如果该计时器已在运行（非首次），计算用时并写入 history（最多保留5条）
  - 重置倒计时为冷却时间
  - 移除 `expired` class
  - 启动 1 秒间隔定时器
- `tick(timerIndex)`: 每秒减1，更新显示，归零时停止并添加 `expired` class
- `toggleOnTop(timerIndex)`: 调用 `ahk.setAlwaysOnTop(timerIndex)`
- `hideTimer(timerIndex)`: 调用 `ahk.hideWindow(timerIndex)`

```html
<!DOCTYPE html>
<html>
<head>
<meta http-equiv="X-UA-Compatible" content="IE=edge">
<style>
  * { margin: 0; padding: 0; box-sizing: border-box; }
  body {
    font-family: 'Microsoft YaHei', 'Segoe UI', sans-serif;
    background: #C8E6C9;
    padding: 10px 12px;
    user-select: none;
    overflow: hidden;
  }
  body.expired { background: #E57373; }
  .timer-block { margin-bottom: 6px; }
  .timer-time {
    font-size: 28px;
    font-weight: 700;
    text-align: center;
    line-height: 1.3;
    color: #1b5e20;
  }
  body.expired .timer-time { color: #b71c1c; }
  .timer-name {
    font-size: 11px;
    text-align: center;
    color: #333;
    margin-bottom: 4px;
  }
  .controls {
    display: block;
    text-align: center;
    margin-bottom: 6px;
  }
  .controls label { font-size: 10px; cursor: pointer; }
  .controls button {
    font-size: 10px;
    padding: 1px 8px;
    margin-left: 8px;
    border: 1px solid #999;
    background: #fff;
    border-radius: 3px;
    cursor: pointer;
  }
  .history {
    border-top: 1px solid rgba(0,0,0,0.15);
    padding-top: 4px;
    margin-top: 2px;
  }
  .history-item {
    font-size: 10px;
    color: #555;
    line-height: 1.6;
  }
  .no-history {
    font-size: 10px;
    color: #999;
  }
</style>
</head>
<body>
  <div class="timer-block">
    <div class="timer-time" id="timeDisplay">--:--</div>
    <div class="timer-name" id="nameDisplay"></div>
  </div>
  <div class="controls">
    <label><input type="checkbox" id="onTopCheck" checked onchange="toggleOnTop()"> 置顶</label>
    <button onclick="hideTimer()">隐藏</button>
  </div>
  <div class="history" id="historyArea">
    <div class="no-history">暂无记录</div>
  </div>

<script>
  var timerState = {
    name: '',
    cooldownSecs: 0,
    remainSecs: 0,
    running: false,
    startTime: null,
    intervalId: null,
    history: []
  };

  function initTimer(name, cooldownSecs) {
    timerState.name = name;
    timerState.cooldownSecs = cooldownSecs;
    document.getElementById('nameDisplay').innerText = name;
    document.title = name;
  }

  function onHotkey() {
    if (timerState.running && timerState.startTime) {
      var elapsed = Math.round((Date.now() - timerState.startTime) / 1000);
      var now = new Date();
      var timeStr = pad(now.getHours()) + ':' + pad(now.getMinutes()) + ':' + pad(now.getSeconds());
      var elapsedMin = Math.floor(elapsed / 60);
      var elapsedSec = elapsed % 60;
      var elapsedStr = pad(elapsedMin) + ':' + pad(elapsedSec);
      timerState.history.unshift({ time: timeStr, elapsed: elapsedStr });
      if (timerState.history.length > 5) timerState.history.pop();
      renderHistory();
    }

    timerState.remainSecs = timerState.cooldownSecs;
    timerState.running = true;
    timerState.startTime = Date.now();
    document.body.classList.remove('expired');

    if (timerState.intervalId) clearInterval(timerState.intervalId);
    timerState.intervalId = setInterval(function() { tick(); }, 1000);

    updateDisplay();
  }

  function tick() {
    timerState.remainSecs--;
    if (timerState.remainSecs <= 0) {
      timerState.remainSecs = 0;
      timerState.running = false;
      document.body.classList.add('expired');
      clearInterval(timerState.intervalId);
      timerState.intervalId = null;
    }
    updateDisplay();
  }

  function updateDisplay() {
    var mins = Math.floor(timerState.remainSecs / 60);
    var secs = timerState.remainSecs % 60;
    document.getElementById('timeDisplay').innerText = pad(mins) + ':' + pad(secs);
  }

  function renderHistory() {
    var area = document.getElementById('historyArea');
    if (timerState.history.length === 0) {
      area.innerHTML = '<div class="no-history">暂无记录</div>';
      return;
    }
    var html = '';
    for (var i = 0; i < timerState.history.length; i++) {
      var h = timerState.history[i];
      html += '<div class="history-item">' + h.time + '&nbsp;&nbsp;用时 ' + h.elapsed + '</div>';
    }
    area.innerHTML = html;
  }

  function pad(n) { return n < 10 ? '0' + n : '' + n; }

  function toggleOnTop() {
    var checked = document.getElementById('onTopCheck').checked;
    ahk.setAlwaysOnTop(checked);
  }

  function hideTimer() {
    ahk.hideWindow();
  }
</script>
</body>
</html>
```

- [ ] **Step 2: 验证 HTML 文件语法正确**

检查 `<meta http-equiv="X-UA-Compatible" content="IE=edge">` 存在以启用 IE 最高渲染模式。

---

### Task 3: 重写 timer.ahk 主脚本

**Files:**
- Rewrite: `timer.ahk`

- [ ] **Step 1: 编写完整的 timer.ahk**

核心逻辑：

1. **Include Neutron.ahk**
2. **配置读取**：从 config.ini 读取热键配置，存入全局数组
3. **防抖**：每个热键记录上次触发时间戳，1 秒内重复按下忽略
4. **窗口创建**：每个热键创建一个独立的 Neutron 窗口，加载 `ui/index.html`
5. **AHK→JS 通信**：
   - 窗口创建后调用 `neutron.wnd.initTimer(name, cooldownSecs)` 初始化
   - 热键触发时调用 `neutron.wnd.onHotkey()` 触发倒计时
6. **JS→AHK 通信**：
   - `setAlwaysOnTop(neutron, event, checked)` — 切换窗口置顶
   - `hideWindow(neutron, event)` — 隐藏窗口
7. **系统托盘菜单**：显示所有 / 隐藏所有 / 重新加载 / 退出
8. **多窗口错位**：每个窗口水平偏移 260px

```ahk
#NoEnv
#SingleInstance Force
SetWorkingDir %A_ScriptDir%
#Include Neutron.ahk

; ========== 全局变量 ==========
timerCount := 0
timerKeys := []
timerNames := []
timerSecs := []
timerNeutrons := []
timerHwnds := []
timerLastFire := []

; ========== 读取配置 ==========
LoadConfig()

; ========== 系统托盘 ==========
Menu, Tray, NoStandard
Menu, Tray, Add, 显示所有窗口, TrayShowAll
Menu, Tray, Add, 隐藏所有窗口, TrayHideAll
Menu, Tray, Add
Menu, Tray, Add, 重新加载配置, TrayReload
Menu, Tray, Add, 退出, TrayExit
Menu, Tray, Tip, 多按键冷却计时器

return

; ========== 加载配置 ==========
LoadConfig() {
    global timerCount, timerKeys, timerNames, timerSecs
    global timerNeutrons, timerHwnds, timerLastFire

    IniRead, section, config.ini, Timers
    if (section = "" || section = "ERROR") {
        MsgBox, 16, 错误, config.ini 中未找到 [Timers] 段
        ExitApp
    }

    Loop, Parse, section, `n
    {
        line := Trim(A_LoopField)
        if (line = "")
            continue

        pos := InStr(line, "=")
        if (pos = 0)
            continue

        key := Trim(SubStr(line, 1, pos - 1))
        val := Trim(SubStr(line, pos + 1))

        commaPos := InStr(val, ",")
        if (commaPos = 0)
            continue

        name := Trim(SubStr(val, 1, commaPos - 1))
        secs := Trim(SubStr(val, commaPos + 1))

        idx := timerCount + 1
        timerKeys[idx] := key
        timerNames[idx] := name
        timerSecs[idx] := secs
        timerNeutrons[idx] := ""
        timerHwnds[idx] := 0
        timerLastFire[idx] := 0
        timerCount := idx

        Hotkey, %key%, HandleHotkey
    }

    if (timerCount = 0) {
        MsgBox, 16, 错误, config.ini 中无有效热键配置
        ExitApp
    }
}

; ========== 热键处理（含防抖） ==========
HandleHotkey:
    hotkeyName := A_ThisHotkey
    idx := FindTimerIndex(hotkeyName)
    if (idx = 0)
        return

    now := A_TickCount
    if (timerLastFire[idx] > 0 && (now - timerLastFire[idx]) < 1000)
        return
    timerLastFire[idx] := now

    if (!timerNeutrons[idx])
        CreateTimerWindow(idx)

    timerNeutrons[idx].wnd.onHotkey()
return

; ========== 查找计时器索引 ==========
FindTimerIndex(key) {
    global timerCount, timerKeys
    Loop %timerCount% {
        if (timerKeys[A_Index] = key)
            return A_Index
    }
    return 0
}

; ========== 创建计时器窗口 ==========
CreateTimerWindow(idx) {
    global timerNeutrons, timerHwnds

    offsetX := ((idx - 1) * 260) + 100
    offsetY := 100

    neutron := new NeutronWindow()
    neutron.LoadFile("ui/index.html")
    neutron.Gui("+AlwaysOnTop +ToolWindow -Caption +Border")
    neutron.Show("w240 x" . offsetX . " y" . offsetY)

    neutron.wnd.initTimer(timerNames[idx], timerSecs[idx])

    timerNeutrons[idx] := neutron
    neutron.Gui(":+Hwndhwnd", hwnd)
    timerHwnds[idx] := hwnd
}

; ========== JS -> AHK: 置顶切换 ==========
setAlwaysOnTop(neutron, event, checked) {
    if (checked = "true")
        neutron.Gui("+AlwaysOnTop")
    else
        neutron.Gui("-AlwaysOnTop")
}

; ========== JS -> AHK: 隐藏窗口 ==========
hideWindow(neutron, event) {
    neutron.Hide()
}

; ========== 系统托盘菜单 ==========
TrayShowAll:
    Loop %timerCount% {
        if (timerNeutrons[A_Index])
            timerNeutrons[A_Index].Show()
    }
return

TrayHideAll:
    Loop %timerCount% {
        if (timerNeutrons[A_Index])
            timerNeutrons[A_Index].Hide()
    }
return

TrayReload:
    Reload
return

TrayExit:
    ExitApp
return
```

- [ ] **Step 2: 验证脚本无语法错误**

在编辑器中检查 AHK 语法，确保所有标签和函数定义正确。

---

### Task 4: 测试验证

- [ ] **Step 1: 准备测试环境**

确认已安装 AutoHotkey v1.1，确认 `Neutron.ahk` 和 `ui/index.html` 文件就位。

- [ ] **Step 2: 启动测试**

双击 `timer.ahk` 运行，验证：
- 程序启动后出现在系统托盘
- 按 F8 弹出打坐计时器窗口，显示 02:00 并开始倒计时
- 窗口背景为绿色，显示技能名称
- 倒计时归零后背景变红

- [ ] **Step 3: 测试历史记录**

- 等 5 秒后再次按 F8，窗口重置为 02:00
- 检查历史记录区显示 `HH:MM:SS  用时 00:05`
- 再按几次 F8，确认最多显示 5 条记录

- [ ] **Step 4: 测试防抖**

- 快速连续按 F8 三次（1 秒内），确认只触发一次重置

- [ ] **Step 5: 测试多窗口**

- 按 F8、F9、Ctrl+Alt+1 各出现独立窗口
- 窗口水平错开不重叠
- 各自独立倒计时

- [ ] **Step 6: 测试窗口操作**

- 拖动窗口到新位置
- 取消置顶复选框，窗口不再置顶
- 点击隐藏按钮，窗口消失
- 托盘右键"显示所有窗口"，窗口重新出现

- [ ] **Step 7: 测试托盘菜单**

- "隐藏所有窗口"隐藏所有
- "重新加载配置"重启程序
- "退出"关闭程序

---

### Task 5: 提交代码

- [ ] **Step 1: Git 提交**

```bash
git add Neutron.ahk timer.ahk ui/index.html
git commit -m "feat: 重构为 Neutron.ahk HTML 界面，添加历史记录和防抖"
```
