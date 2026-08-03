/* ===== app.js — 主界面逻辑 ===== */

var currentPage = 'ghost';

/* ---------- 打坐计时器 ---------- */
var timerState = 'idle'; /* idle | running | paused */
var timerSeconds = 0;
var timerIntervalId = null;

/* ---------- 在线时长 ---------- */
var uptimeSeconds = 0;
var uptimeIntervalId = null;

/* ---------- 置顶 ---------- */
var pinned = false;

/* ---------- 主题 ---------- */
var currentTheme = 'dark';

/* ===== 页面切换 ===== */
function switchPage(pageId) {
  currentPage = pageId;

  var items = document.querySelectorAll('.sidebar-item');
  for (var i = 0; i < items.length; i++) {
    if (items[i].getAttribute('data-page') === pageId) {
      items[i].classList.add('active');
    } else {
      items[i].classList.remove('active');
    }
  }

  var pages = document.querySelectorAll('.content-page');
  for (var i = 0; i < pages.length; i++) {
    if (pages[i].id === 'page-' + pageId) {
      pages[i].classList.add('active');
    } else {
      pages[i].classList.remove('active');
    }
  }

  /* 切到设置页时初始化/刷新密钥表单 */
  if (pageId === 'account' && typeof initSettingsPage === 'function') {
    initSettingsPage();
  }
}

/* ===== 打坐计时器 ===== */
var MEDITATION_SECONDS = 180; /* 3 分钟 */

function toggleTimer() {
  /* 重置并开始 3 分钟倒计时 */
  if (timerIntervalId) {
    clearInterval(timerIntervalId);
    timerIntervalId = null;
  }
  timerSeconds = MEDITATION_SECONDS;
  timerState = 'running';
  timerIntervalId = setInterval(function() {
    timerSeconds--;
    if (timerSeconds <= 0) {
      timerSeconds = 0;
      clearInterval(timerIntervalId);
      timerIntervalId = null;
      timerState = 'idle';
      updateTimerDisplay();
      var btn = document.getElementById('timerToggleBtn');
      if (btn) btn.textContent = '打坐';
      /* 倒计时结束，文字变红提示 */
      var display = document.getElementById('timerDisplay');
      if (display) display.style.color = '#e0504a';
      return;
    }
    updateTimerDisplay();
  }, 1000);
  updateTimerDisplay();
  var btn = document.getElementById('timerToggleBtn');
  if (btn) btn.textContent = '计时中';
  var display = document.getElementById('timerDisplay');
  if (display) display.style.color = '';
}

function resetTimer() {
  if (timerIntervalId) {
    clearInterval(timerIntervalId);
    timerIntervalId = null;
  }
  timerSeconds = 0;
  timerState = 'idle';
  document.getElementById('timerDisplay').textContent = '00:00';
  document.getElementById('timerDisplay').style.color = '';
  var btn = document.getElementById('timerToggleBtn');
  if (btn) btn.textContent = '打坐';
}

function updateTimerDisplay() {
  var mins = Math.floor(timerSeconds / 60);
  var secs = timerSeconds % 60;
  document.getElementById('timerDisplay').textContent = pad(mins) + ':' + pad(secs);
}

/* ===== 在线时长 ===== */
function startUptime() {
  uptimeIntervalId = setInterval(function() {
    uptimeSeconds++;
    var h = Math.floor(uptimeSeconds / 3600);
    var m = Math.floor((uptimeSeconds % 3600) / 60);
    var s = uptimeSeconds % 60;
    document.getElementById('uptimeDisplay').textContent =
      '在线 ' + pad(h) + ':' + pad(m) + ':' + pad(s);
  }, 1000);
}

/* ===== 置顶 ===== */
function togglePin() {
  pinned = !pinned;
  var btn = document.getElementById('pinBtn');
  if (pinned) {
    btn.classList.add('pinned');
  } else {
    btn.classList.remove('pinned');
  }
  try {
    bridge.set_always_on_top(pinned);
  } catch (e) {}
}

/* ===== 主题 ===== */
function toggleTheme() {
  if (currentTheme === 'dark') {
    setTheme('light');
  } else {
    setTheme('dark');
  }
  try {
    bridge.save_theme(currentTheme);
  } catch (e) {}
}

function setTheme(theme) {
  currentTheme = theme;
  if (theme === 'light') {
    document.documentElement.classList.add('light');
  } else {
    document.documentElement.classList.remove('light');
  }
}

/* ===== 窗口控制 ===== */
function minimizeTray() {
  try {
    bridge.minimize_to_tray();
  } catch (e) {}
}

function closeWindow() {
  try {
    bridge.close_window();
  } catch (e) {}
}

/* ===== 工具函数 ===== */
function pad(n) { return n < 10 ? '0' + n : '' + n; }

/* ===== 初始化 ===== */
function initApp() {
  console.log('[app] initApp called, isTauri=' + isTauri);
  bridge.get_theme().then(function(theme) {
    console.log('[app] theme=' + theme);
    setTheme(theme);
  }).catch(function(e) {
    console.error('[app] get_theme error: ' + e);
  });
  if (typeof initGhostPage === 'function') {
    initGhostPage();
  }
  if (typeof initFengyaoPage === 'function') {
    initFengyaoPage();
  }
}

if (isTauri) {
  document.addEventListener('DOMContentLoaded', initApp);
} else {
  window.addEventListener('pywebviewready', initApp);
}
startUptime();
