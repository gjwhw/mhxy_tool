/* ===== fengyao.js — 封妖页面：时辰状态盘 + 没妖标识 + 每日次数计数 ===== */

/* ---------- 常量（依据官网「游戏时辰」原文） ----------
 * 每个时辰 = 现实 150 秒（2分30秒），从服务器/本机整点开始刷新。
 * 顺序：子→丑→寅→卯→辰→巳→午→未→申→酉→戌→亥，循环往复。
 * 没妖（清场）时辰：子、辰、申（索引 0、4、8）—— 攻略一致说法，用户已确认。
 * 白天：辰巳午未申酉（4-9）；黑夜：戌亥子丑寅卯。
 */
var FENGYAO_SHICHEN = ['子', '丑', '寅', '卯', '辰', '巳', '午', '未', '申', '酉', '戌', '亥'];
var FENGYAO_CLEAR_INDEXES = [0, 4, 8];   /* 子辰申：清场没妖 */
var FENGYAO_DAY_INDEXES = [4, 5, 6, 7, 8, 9];
var FENGYAO_PERIOD_SEC = 150;            /* 每时辰 150 秒 */
var FENGYAO_DAILY_MAX = 10;              /* 每日封妖上限 */
var FENGYAO_GONGJI_PER_DEMON = 2;        /* 每只耗三界功绩 */

var fengyaoInited = false;
var fengyaoTickId = null;

/* ===== 初始化 ===== */
function initFengyaoPage() {
  if (fengyaoInited) return;
  fengyaoInited = true;

  var styleEl = document.createElement('style');
  styleEl.textContent = fengyaoStyles();
  document.head.appendChild(styleEl);

  var container = document.getElementById('fengyaoContent');
  if (container) container.innerHTML = fengyaoHtml();

  renderShichenGrid();
  updateFengyaoCount();

  tickFengyao();
  fengyaoTickId = setInterval(tickFengyao, 1000);
}

/* ===== 核心算法：由日期算出时辰状态 ===== */
function computeShichen(date) {
  /* 当前小时内偏移秒数：分*60+秒，范围 0..3600 */
  var t = date.getMinutes() * 60 + date.getSeconds();
  var index = Math.floor(t / FENGYAO_PERIOD_SEC);   /* 0..11（整点起每150秒一档，恰好12档=1800秒=30分钟，再循环一次） */
  /* 注：一小时=3600秒=两个12时辰循环，所以 index 取模 12 后即为当前时辰 */
  index = index % 12;

  var name = FENGYAO_SHICHEN[index];
  var isDay = FENGYAO_DAY_INDEXES.indexOf(index) >= 0;
  var hasDemon = FENGYAO_CLEAR_INDEXES.indexOf(index) < 0;

  /* 当前时辰剩余秒数 */
  var offsetInPeriod = t % FENGYAO_PERIOD_SEC;
  var remainSec = FENGYAO_PERIOD_SEC - offsetInPeriod;

  /* 距下一个清场时辰（子/辰/申）到来的秒数：往后看最近一个清场索引 */
  var nextClearSec = timeToNextIndex(index, offsetInPeriod, FENGYAO_CLEAR_INDEXES);

  /* 距下一个"有妖"时刻：若当前没妖，=当前清场时辰结束；若有妖，用于"还能封多久"显示 */
  var nextDemonSec;
  if (!hasDemon) {
    /* 当前在清场时辰，刷怪(有妖)时刻 = 本时辰结束 */
    nextDemonSec = remainSec;
  } else {
    /* 当前有妖，下次进入清场时间即 nextClearSec（有妖持续到清场前） */
    nextDemonSec = nextClearSec;
  }

  return {
    index: index,
    name: name,
    isDay: isDay,
    hasDemon: hasDemon,
    remainSec: remainSec,
    nextClearSec: nextClearSec,
    nextDemonSec: nextDemonSec
  };
}

/* 从当前 (index, offsetInPeriod) 出发，走到下一个属于 targetIndexes 的时辰开始的秒数 */
function timeToNextIndex(curIndex, offsetInPeriod, targetIndexes) {
  /* 当前时辰剩余秒数先走完 */
  var best = null;
  for (var step = 1; step <= 12; step++) {
    var idx = (curIndex + step) % 12;
    if (targetIndexes.indexOf(idx) >= 0) {
      /* step 个完整时辰 - 当前已走过的偏移 */
      best = step * FENGYAO_PERIOD_SEC - offsetInPeriod;
      break;
    }
  }
  return best !== null ? best : FENGYAO_PERIOD_SEC - offsetInPeriod;
}

/* ===== 每秒刷新 ===== */
function tickFengyao() {
  var s = computeShichen(new Date());

  var nameEl = document.getElementById('fengyaoName');
  if (nameEl) {
    nameEl.textContent = s.name + ' 时';
  }
  var dayEl = document.getElementById('fengyaoDayNight');
  if (dayEl) {
    dayEl.textContent = s.isDay ? '☀ 白天' : '🌙 黑夜';
  }

  var statusEl = document.getElementById('fengyaoStatus');
  var countEl = document.getElementById('fengyaoCountdown');
  if (statusEl && countEl) {
    if (s.hasDemon) {
      statusEl.textContent = '✅ 有妖 · 可封印';
      statusEl.className = 'fengyao-status has-demon';
      countEl.textContent = '距清场还有  ' + fmtSec(s.nextClearSec);
      countEl.className = 'fengyao-countdown demon';
    } else {
      statusEl.textContent = '⛔ 清场中 · 没妖';
      statusEl.className = 'fengyao-status no-demon';
      countEl.textContent = '距刷怪(有妖)还有  ' + fmtSec(s.nextDemonSec);
      countEl.className = 'fengyao-countdown clear';
    }
  }

  /* 高亮当前时辰格 */
  var cells = document.querySelectorAll('.fengyao-shichen-cell');
  for (var i = 0; i < cells.length; i++) {
    if (parseInt(cells[i].getAttribute('data-index'), 10) === s.index) {
      cells[i].classList.add('current');
    } else {
      cells[i].classList.remove('current');
    }
  }
}

/* ===== 十二时辰表渲染 ===== */
function renderShichenGrid() {
  var grid = document.getElementById('fengyaoGrid');
  if (!grid) return;
  var html = '';
  for (var i = 0; i < 12; i++) {
    var isClear = FENGYAO_CLEAR_INDEXES.indexOf(i) >= 0;
    var cls = 'fengyao-shichen-cell' + (isClear ? ' clear' : '');
    html += '<div class="' + cls + '" data-index="' + i + '">'
      + '<span class="fengyao-shichen-name">' + FENGYAO_SHICHEN[i] + '</span>'
      + '<span class="fengyao-shichen-tag">' + (isClear ? '没妖' : '有妖') + '</span>'
      + '</div>';
  }
  grid.innerHTML = html;
}

/* ===== 每日封妖次数计数（localStorage，按日期归零） ===== */
function todayKey() {
  var d = new Date();
  return d.getFullYear() + '-' + pad2(d.getMonth() + 1) + '-' + pad2(d.getDate());
}

function loadFengyaoCount() {
  try {
    var raw = localStorage.getItem('fengyao_count_' + todayKey());
    return raw ? parseInt(raw, 10) || 0 : 0;
  } catch (e) {
    return 0;
  }
}

function saveFengyaoCount(n) {
  try {
    localStorage.setItem('fengyao_count_' + todayKey(), String(n));
  } catch (e) {}
}

function fengyaoAdd() {
  var n = loadFengyaoCount();
  if (n >= FENGYAO_DAILY_MAX) return;
  saveFengyaoCount(n + 1);
  updateFengyaoCount();
}

function fengyaoSub() {
  var n = loadFengyaoCount();
  if (n <= 0) return;
  saveFengyaoCount(n - 1);
  updateFengyaoCount();
}

function fengyaoResetCount() {
  saveFengyaoCount(0);
  updateFengyaoCount();
}

function updateFengyaoCount() {
  var n = loadFengyaoCount();
  var numEl = document.getElementById('fengyaoNum');
  var maxEl = document.getElementById('fengyaoMax');
  var gongjiEl = document.getElementById('fengyaoGongji');
  if (numEl) {
    numEl.textContent = n;
    numEl.className = (n >= FENGYAO_DAILY_MAX) ? 'fengyao-count-num full' : 'fengyao-count-num';
  }
  if (maxEl) maxEl.textContent = ' / ' + FENGYAO_DAILY_MAX;
  if (gongjiEl) gongjiEl.textContent = '消耗三界功绩 ' + (n * FENGYAO_GONGJI_PER_DEMON) + ' 点';
}

/* ===== HTML 结构 ===== */
function fengyaoHtml() {
  return ''
    + '<div class="fengyao-wrap">'
    /* 时辰大字 */
    + '  <div class="fengyao-hero">'
    + '    <div class="fengyao-name" id="fengyaoName">—</div>'
    + '    <div class="fengyao-daynight" id="fengyaoDayNight"></div>'
    + '  </div>'
    /* 状态条 + 倒计时 */
    + '  <div class="fengyao-status-box">'
    + '    <div class="fengyao-status" id="fengyaoStatus">—</div>'
    + '    <div class="fengyao-countdown" id="fengyaoCountdown"></div>'
    + '  </div>'
    /* 次数计数 */
    + '  <div class="fengyao-count-row">'
    + '    <span class="fengyao-count-label">今日封妖</span>'
    + '    <button class="fengyao-step-btn" onclick="fengyaoSub()">−</button>'
    + '    <span class="fengyao-count-num" id="fengyaoNum">0</span>'
    + '    <button class="fengyao-step-btn" onclick="fengyaoAdd()">+</button>'
    + '    <span class="fengyao-count-max" id="fengyaoMax"> / 10</span>'
    + '    <button class="fengyao-reset-btn" onclick="fengyaoResetCount()">重置</button>'
    + '  </div>'
    + '  <div class="fengyao-gongji" id="fengyaoGongji">消耗三界功绩 0 点</div>'
    /* 十二时辰表 */
    + '  <div class="fengyao-section-title">十二时辰表</div>'
    + '  <div class="fengyao-grid" id="fengyaoGrid"></div>'
    /* 提示 */
    + '  <div class="fengyao-tip">小提示：妖怪约每 10 分钟刷新一次，子 / 辰 / 申 时辰开始时清场没妖。</div>'
    + '</div>';
}

/* ===== 样式 ===== */
function fengyaoStyles() {
  return ''
    + '.fengyao-wrap { padding: 16px; display: flex; flex-direction: column; gap: 12px; height: 100%; box-sizing: border-box; }'

    + '.fengyao-hero {'
    + '  text-align: center; padding: 16px 0 8px;'
    + '  background: var(--bg-panel); border: 1px solid var(--border); border-radius: 6px;'
    + '}'
    + '.fengyao-name {'
    + '  font-size: 40px; font-weight: 700; color: var(--gold-bright);'
    + '  letter-spacing: 8px; line-height: 1.1;'
    + '}'
    + '.fengyao-daynight { font-size: 13px; color: var(--text-dim); margin-top: 6px; }'

    + '.fengyao-status-box {'
    + '  padding: 12px; border-radius: 6px; text-align: center;'
    + '  border: 1px solid var(--border);'
    + '}'
    + '.fengyao-status { font-size: 18px; font-weight: 700; }'
    + '.fengyao-status.has-demon { color: #4caf50; }'
    + '.fengyao-status.no-demon { color: #e0504a; }'
    + '.fengyao-countdown { font-size: 13px; color: var(--text-dim); margin-top: 6px; font-variant-numeric: tabular-nums; }'
    + '.fengyao-countdown.demon { color: #4caf50; }'
    + '.fengyao-countdown.clear { color: #e0504a; }'

    + '.fengyao-count-row {'
    + '  display: flex; align-items: center; justify-content: center; gap: 10px;'
    + '  padding: 10px; background: var(--bg-panel); border: 1px solid var(--border); border-radius: 6px;'
    + '}'
    + '.fengyao-count-label { font-size: 13px; color: var(--text-dim); }'
    + '.fengyao-count-num { font-size: 22px; font-weight: 700; color: var(--gold-bright); min-width: 28px; text-align: center; font-variant-numeric: tabular-nums; }'
    + '.fengyao-count-num.full { color: #e0504a; }'
    + '.fengyao-count-max { font-size: 13px; color: var(--text-dim); }'
    + '.fengyao-step-btn {'
    + '  width: 28px; height: 28px; font-size: 16px; font-weight: 700;'
    + '  background: var(--btn-primary-bg); border: 1px solid var(--btn-primary-border);'
    + '  color: var(--gold); border-radius: 4px; cursor: pointer; line-height: 1;'
    + '}'
    + '.fengyao-step-btn:hover { background: var(--btn-hover-bg); }'
    + '.fengyao-reset-btn {'
    + '  margin-left: 6px; padding: 4px 10px; font-size: 12px;'
    + '  background: var(--btn-bg); border: 1px solid var(--btn-border);'
    + '  color: var(--text-dim); border-radius: 4px; cursor: pointer;'
    + '}'
    + '.fengyao-reset-btn:hover { color: var(--text); border-color: var(--border-hover); }'
    + '.fengyao-gongji { text-align: center; font-size: 12px; color: var(--text-faint); margin-top: -4px; }'

    + '.fengyao-section-title { font-size: 12px; color: var(--text-dim); margin-top: 4px; }'
    + '.fengyao-grid { display: grid; grid-template-columns: repeat(6, 1fr); gap: 6px; }'
    + '.fengyao-shichen-cell {'
    + '  display: flex; flex-direction: column; align-items: center; gap: 2px;'
    + '  padding: 8px 0; border-radius: 4px; border: 1px solid transparent;'
    + '  background: rgba(76,175,80,0.10); /* 有妖 绿 */'
    + '}'
    + '.fengyao-shichen-cell.clear { background: rgba(224,80,74,0.12); /* 没妖 红 */ }'
    + '.fengyao-shichen-cell.current {'
    + '  border-color: var(--gold-bright); box-shadow: 0 0 0 1px var(--gold-bright) inset;'
    + '}'
    + '.fengyao-shichen-name { font-size: 16px; font-weight: 700; color: var(--text); }'
    + '.fengyao-shichen-tag { font-size: 10px; color: var(--text-faint); }'

    + '.fengyao-tip { font-size: 11px; color: var(--text-faint); text-align: center; margin-top: 4px; line-height: 1.5; }';
}

/* ===== 工具函数 ===== */
function fmtSec(sec) {
  var m = Math.floor(sec / 60);
  var s = sec % 60;
  return pad2(m) + ':' + pad2(s);
}

function pad2(n) { return n < 10 ? '0' + n : '' + n; }
