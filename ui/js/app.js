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
}

/* ===== 打坐计时器 ===== */
function toggleTimer() {
  var btn = document.getElementById('timerToggleBtn');

  if (timerState === 'idle') {
    /* 开始 */
    timerState = 'running';
    timerIntervalId = setInterval(function() {
      timerSeconds++;
      updateTimerDisplay();
    }, 1000);
    btn.textContent = '暂停';
  } else if (timerState === 'running') {
    /* 暂停 */
    timerState = 'paused';
    clearInterval(timerIntervalId);
    timerIntervalId = null;
    btn.textContent = '继续';
  } else if (timerState === 'paused') {
    /* 继续 */
    timerState = 'running';
    timerIntervalId = setInterval(function() {
      timerSeconds++;
      updateTimerDisplay();
    }, 1000);
    btn.textContent = '暂停';
  }
}

function resetTimer() {
  timerState = 'idle';
  if (timerIntervalId) {
    clearInterval(timerIntervalId);
    timerIntervalId = null;
  }
  timerSeconds = 0;
  updateTimerDisplay();
  document.getElementById('timerToggleBtn').textContent = '开始';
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
    pywebview.api.set_always_on_top(pinned);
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
    pywebview.api.save_theme(currentTheme);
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
    pywebview.api.minimize_to_tray();
  } catch (e) {}
}

function closeWindow() {
  try {
    pywebview.api.close_window();
  } catch (e) {}
}

/* ===== 工具函数 ===== */
function pad(n) { return n < 10 ? '0' + n : '' + n; }

/* ===== 初始化 ===== */
window.addEventListener('pywebviewready', function() {
  try {
    pywebview.api.get_theme().then(function(theme) {
      setTheme(theme);
    });
  } catch (e) {}

  /* 初始化抓鬼页面 */
  if (typeof initGhostPage === 'function') {
    initGhostPage();
  }
});

/* 页面加载后启动在线计时 */
startUptime();
