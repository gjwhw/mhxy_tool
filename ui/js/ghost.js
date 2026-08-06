/* ===== ghost.js — 抓鬼页面：Canvas 地图绘制 & 坐标交互 ===== */

/* ---------- 状态 ---------- */
var ghostType = 'small';       /* 'small' | 'big' */
var currentMapId = null;       /* 当前选中地图 ID */
var mapList = [];              /* 当前类型的地图列表 */
var mapImage = null;           /* 已加载的地图 Image 对象 */
var mapMaxX = 0;               /* 地图最大 X 坐标 */
var mapMaxY = 0;               /* 地图最大 Y 坐标 */
var lastRangeData = null;      /* 上次 calculate_range 返回的数据 */
var ghostInited = false;       /* 是否已初始化 */
var lastGhostIndex = null;    /* 最近一次OCR识别的鬼序号 */
var datangView = null;         /* 大唐境外局部视图段：'left'|'mid'|'right'|null（null=非大唐/整图） */

/* ===== 初始化 ===== */
function initGhostPage() {
  if (ghostInited) return;
  ghostInited = true;

  /* 注入样式 */
  var styleEl = document.createElement('style');
  styleEl.textContent = ghostStyles();
  document.head.appendChild(styleEl);

  /* 生成 HTML */
  var container = document.getElementById('ghostContent');
  container.innerHTML = ghostHtml();

  /* 绑定 Ctrl+V */
  document.addEventListener('keydown', function(e) {
    if (e.ctrlKey && e.key === 'v') {
      pasteImage();
    }
  });

  /* 窗口 resize 重绘 */
  window.addEventListener('resize', function() {
    if (lastRangeData) {
      drawMap(lastRangeData);
    } else if (currentMapId && mapImage) {
      drawMap(null);
    }
  });

  /* 加载地图列表 */
  loadMapList();
}

/* ===== HTML 结构 ===== */
function ghostHtml() {
  return ''
    + '<div class="ghost-toolbar">'
    + '  <div class="ghost-type-group">'
    + '    <button class="ghost-type-btn active" id="ghostSmallBtn" onclick="setGhostType(\'small\')">小鬼</button>'
    + '    <button class="ghost-type-btn" id="ghostBigBtn" onclick="setGhostType(\'big\')">大鬼</button>'
    + '  </div>'
    + '  <select class="ghost-map-select" id="ghostMapSelect" onchange="onMapSelectChange()"></select>'
    + '  <div class="ghost-sep"></div>'
    + '  <div class="ghost-coord-group">'
    + '    <label class="ghost-label">X</label>'
    + '    <input type="number" class="ghost-input" id="ghostInputX" min="0" max="999">'
    + '    <label class="ghost-label">Y</label>'
    + '    <input type="number" class="ghost-input" id="ghostInputY" min="0" max="999">'
    + '  </div>'
    + '  <button class="ghost-action-btn" onclick="takeScreenshot()">截图</button>'
    + '  <button class="ghost-action-btn secondary" onclick="locate()">定位</button>'
    + '  <button class="ghost-action-btn secondary" onclick="pasteImage()">粘贴</button>'
    + '  <button class="ghost-action-btn secondary" onclick="debugScreenshot()">调试</button>'
    + '</div>'
    + '<div id="ghostHint" style="text-align:center;padding:4px 0;min-height:32px;display:flex;align-items:center;justify-content:center;gap:6px;transition:color 0.3s;"></div>'
    + '<div id="datangSegBtns" style="display:none;justify-content:center;gap:0;padding:2px 0;border-bottom:1px solid var(--border);flex-shrink:0;">'
    + '  <span style="font-size:11px;color:var(--text-dim);margin-right:8px;align-self:center;">大唐境外</span>'
    + '  <button class="datang-seg-btn" data-seg="left" onclick="switchDatangSeg(\'left\')">西（0-300）</button>'
    + '  <button class="datang-seg-btn" data-seg="mid" onclick="switchDatangSeg(\'mid\')">中（200-450）</button>'
    + '  <button class="datang-seg-btn" data-seg="right" onclick="switchDatangSeg(\'right\')">东（350-638）</button>'
    + '</div>'
    + '<div id="debugScreenshot" style="display:none;position:fixed;top:50px;left:50px;z-index:9999;background:#fff;padding:10px;border:2px solid red;max-width:90%;max-height:80%;overflow:auto;">'
    + '  <button onclick="document.getElementById(\'debugScreenshot\').style.display=\'none\'">关闭</button>'
    + '  <img id="debugImg" style="max-width:100%;max-height:70vh;">'
    + '</div>'
    + '<div class="ghost-map-wrapper">'
    + '  <canvas id="ghostCanvas"></canvas>'
    + '</div>';
}

/* ===== 样式 ===== */
function ghostStyles() {
  return ''
    + '.ghost-toolbar {'
    + '  display: flex;'
    + '  align-items: center;'
    + '  gap: 8px;'
    + '  padding: 8px 12px;'
    + '  background: var(--bg-panel);'
    + '  border-bottom: 1px solid var(--border);'
    + '  flex-shrink: 0;'
    + '  flex-wrap: wrap;'
    + '}'

    + '.ghost-type-group {'
    + '  display: flex;'
    + '  gap: 0;'
    + '  border: 1px solid var(--btn-border);'
    + '  border-radius: 4px;'
    + '  overflow: hidden;'
    + '}'

    + '.ghost-type-btn {'
    + '  padding: 4px 14px;'
    + '  font-size: 12px;'
    + '  background: var(--btn-bg);'
    + '  color: var(--text-dim);'
    + '  border: none;'
    + '  cursor: pointer;'
    + '  transition: all 0.2s;'
    + '}'
    + '.ghost-type-btn:hover {'
    + '  background: var(--btn-hover-bg);'
    + '  color: var(--text);'
    + '}'
    + '.ghost-type-btn.active {'
    + '  background: var(--btn-primary-bg);'
    + '  color: var(--gold);'
    + '  border-color: var(--btn-primary-border);'
    + '}'

    + '.ghost-sep {'
    + '  width: 1px;'
    + '  height: 20px;'
    + '  background: var(--border);'
    + '  flex-shrink: 0;'
    + '}'

    + '.ghost-map-select {'
    + '  padding: 3px 8px;'
    + '  font-size: 12px;'
    + '  background: var(--input-bg);'
    + '  border: 1px solid var(--input-border);'
    + '  color: var(--text);'
    + '  border-radius: 3px;'
    + '  outline: none;'
    + '  cursor: pointer;'
    + '  max-width: 120px;'
    + '}'

    + '.ghost-coord-group {'
    + '  display: flex;'
    + '  align-items: center;'
    + '  gap: 4px;'
    + '}'

    + '.ghost-label {'
    + '  font-size: 12px;'
    + '  color: var(--text-dim);'
    + '  font-weight: 700;'
    + '}'

    + '.ghost-input {'
    + '  width: 60px;'
    + '  padding: 3px 6px;'
    + '  font-size: 12px;'
    + '  background: var(--input-bg);'
    + '  border: 1px solid var(--input-border);'
    + '  color: var(--text);'
    + '  border-radius: 3px;'
    + '  text-align: center;'
    + '  font-variant-numeric: tabular-nums;'
    + '  outline: none;'
    + '  transition: border-color 0.2s;'
    + '}'
    + '.ghost-input:focus {'
    + '  border-color: var(--input-focus);'
    + '}'

    + '.ghost-action-btn {'
    + '  padding: 4px 12px;'
    + '  font-size: 12px;'
    + '  background: var(--btn-primary-bg);'
    + '  border: 1px solid var(--btn-primary-border);'
    + '  color: var(--gold);'
    + '  border-radius: 3px;'
    + '  cursor: pointer;'
    + '  transition: all 0.2s;'
    + '  white-space: nowrap;'
    + '}'
    + '.ghost-action-btn:hover {'
    + '  background: var(--btn-hover-bg);'
    + '}'
    + '.ghost-action-btn:active {'
    + '  transform: scale(0.96);'
    + '}'
    + '.ghost-action-btn.secondary {'
    + '  background: var(--btn-bg);'
    + '  border-color: var(--btn-border);'
    + '  color: var(--text-dim);'
    + '}'
    + '.ghost-action-btn.secondary:hover {'
    + '  background: var(--btn-hover-bg);'
    + '  color: var(--text);'
    + '}'

    + '.ghost-map-wrapper {'
    + '  flex: 1;'
    + '  display: flex;'
    + '  align-items: center;'
    + '  justify-content: center;'
    + '  padding: 6px;'
    + '  overflow: hidden;'
    + '  position: relative;'
    + '  min-height: 0;'
    + '}'

    + '#ghostCanvas {'
    + '  border-radius: 4px;'
    + '  box-shadow: var(--shadow);'
    + '  cursor: crosshair;'
    + '  display: block;'
    + '}'

    + '.datang-seg-btn {'
    + '  padding: 3px 10px;'
    + '  font-size: 11px;'
    + '  background: var(--btn-bg);'
    + '  color: var(--text-dim);'
    + '  border: 1px solid var(--btn-border);'
    + '  cursor: pointer;'
    + '  transition: all 0.2s;'
    + '}'
    + '.datang-seg-btn + .datang-seg-btn {'
    + '  border-left: none;'
    + '}'
    + '.datang-seg-btn:hover {'
    + '  color: var(--gold);'
    + '  background: var(--bg-hover);'
    + '}'
    + '.datang-seg-btn.active {'
    + '  color: var(--gold-bright);'
    + '  background: var(--bg-active);'
    + '  border-color: var(--gold-dim);'
    + '}';
}

/* ===== 大鬼/小鬼切换 ===== */
function setGhostType(type) {
  ghostType = type;

  var smallBtn = document.getElementById('ghostSmallBtn');
  var bigBtn = document.getElementById('ghostBigBtn');
  if (type === 'small') {
    smallBtn.classList.add('active');
    bigBtn.classList.remove('active');
  } else {
    bigBtn.classList.add('active');
    smallBtn.classList.remove('active');
  }

  currentMapId = null;
  mapImage = null;
  lastRangeData = null;
  clearCanvas();
  loadMapList();
}

/* ===== 加载地图列表 ===== */
function loadMapList() {
  console.log('[ghost] loadMapList called, ghostType=' + ghostType);
  try {
    bridge.get_maps(ghostType).then(function(jsonStr) {
      console.log('[ghost] get_maps result: ' + (jsonStr ? jsonStr.substring(0, 100) : 'null'));
      mapList = JSON.parse(jsonStr);
      renderMapTabs();
      /* 自动选中第一个地图 */
      if (mapList.length > 0 && !currentMapId) {
        selectMap(mapList[0].id);
      }
    }).catch(function(e) {
      console.error('[ghost] get_maps error: ' + e);
    });
  } catch (e) {
    console.error('[ghost] get_maps exception: ' + e);
    mapList = [];
    renderMapTabs();
  }
}

/* ===== 渲染地图下拉选择 ===== */
function renderMapTabs() {
  var selectEl = document.getElementById('ghostMapSelect');
  if (!selectEl) return;
  var html = '';
  for (var i = 0; i < mapList.length; i++) {
    var m = mapList[i];
    var selected = m.id === currentMapId ? ' selected' : '';
    html += '<option value="' + m.id + '"' + selected + '>' + m.name + '</option>';
  }
  selectEl.innerHTML = html;
}

/* ===== 下拉选择变更 ===== */
function onMapSelectChange() {
  var selectEl = document.getElementById('ghostMapSelect');
  if (!selectEl) return;
  selectMap(selectEl.value);
}

/* ===== 选择地图 ===== */
function selectMap(mapId) {
  currentMapId = mapId;
  lastRangeData = null;

  /* 大唐境外超宽图默认看左段，其他地图整图显示 */
  datangView = (mapId === 'datang') ? 'left' : null;

  /* 更新下拉框选中 */
  var selectEl = document.getElementById('ghostMapSelect');
  if (selectEl) selectEl.value = mapId;

  /* 更新地图元数据 */
  for (var i = 0; i < mapList.length; i++) {
    if (mapList[i].id === mapId) {
      mapMaxX = mapList[i].maxX;
      mapMaxY = mapList[i].maxY;
      break;
    }
  }

  updateDatangSegButtons();
  loadMapImage();
}

/* ===== 大唐境外三段切换按钮 ===== */
function updateDatangSegButtons() {
  var container = document.getElementById('datangSegBtns');
  if (!container) return;
  if (currentMapId === 'datang') {
    container.style.display = 'flex';
    ['left', 'mid', 'right'].forEach(function(seg) {
      var btn = container.querySelector('[data-seg="' + seg + '"]');
      if (btn) {
        if (seg === datangView) btn.classList.add('active');
        else btn.classList.remove('active');
      }
    });
  } else {
    container.style.display = 'none';
  }
}

/* 切换大唐境外段视图 */
function switchDatangSeg(seg) {
  if (seg !== 'left' && seg !== 'mid' && seg !== 'right') return;
  datangView = seg;
  updateDatangSegButtons();
  drawMap(lastRangeData);
}

/* ===== 加载地图图片 ===== */
function loadMapImage() {
  if (!currentMapId) return;
  try {
    bridge.get_map_image(currentMapId).then(function(dataUrl) {
      if (!dataUrl || dataUrl === 'null') {
        mapImage = null;
        drawMap(null);
        return;
      }
      var img = new Image();
      img.onload = function() {
        mapImage = img;
        drawMap(null);
      };
      img.onerror = function() {
        mapImage = null;
        drawMap(null);
      };
      img.src = dataUrl;
    });
  } catch (e) {
    mapImage = null;
    drawMap(null);
  }
}

/* ===== 定位 ===== */
function locate() {
  var xInput = document.getElementById('ghostInputX');
  var yInput = document.getElementById('ghostInputY');
  var x = parseInt(xInput.value, 10);
  var y = parseInt(yInput.value, 10);

  if (isNaN(x) || isNaN(y)) {
    return;
  }
  if (!currentMapId) {
    return;
  }

  /* 查找当前地图的坐标范围 */
  var mapInfo = null;
  for (var i = 0; i < mapList.length; i++) {
    if (mapList[i].id === currentMapId) {
      mapInfo = mapList[i];
      break;
    }
  }
  if (!mapInfo) return;

  try {
    bridge.calculate_range(currentMapId, x, y, ghostType).then(function(jsonStr) {
      var data = JSON.parse(jsonStr);
      lastRangeData = data;
      /* 大唐境外：根据假坐标自动跳到所在段（用户手动选段后定位也会跳，确保结果可见）*/
      if (currentMapId === 'datang' && data.center && data.center.x !== undefined) {
        var fxView = data.center.x;
        var newSeg = fxView < 250 ? 'left' : (fxView <= 400 ? 'mid' : 'right');
        if (newSeg !== datangView) {
          datangView = newSeg;
          updateDatangSegButtons();
        }
      }
      drawMap(data);
      /* 更新提示 */
      var hint = document.getElementById('ghostHint');
      if (hint) {
        var search = data.search || {};
        var indexHtml = '';
        if (lastGhostIndex !== null) {
          indexHtml = '<span style="font-size:22px;font-weight:900;color:var(--gold-bright);text-shadow:0 0 8px rgba(255,215,0,0.5),0 2px 4px rgba(0,0,0,0.5);">' + lastGhostIndex + '</span>' +
            '<span style="font-size:12px;color:var(--text-dim);margin-right:8px;">/10</span>';
        }
        hint.innerHTML = indexHtml +
          '<span style="font-size:11px;color:var(--text-dim);">(' + x + ', ' + y + ') ' + mapInfo.name + '</span>';
        /* 数字弹跳动画 */
        var numEl = hint.querySelector('span');
        if (numEl) {
          numEl.style.transition = 'transform 0.15s ease';
          numEl.style.transform = 'scale(1.5)';
          setTimeout(function() { numEl.style.transform = 'scale(1)'; }, 150);
        }
        lastGhostIndex = null; /* 重置 */
      }
    });
  } catch (e) {}
}

/* ===== 截图 ===== */
function takeScreenshot() {
  console.log('[takeScreenshot] called, bridge=', typeof bridge);
  try {
    if (typeof bridge === 'undefined') {
      console.error('[takeScreenshot] bridge is undefined!');
      return;
    }
    if (typeof bridge.take_screenshot === 'undefined') {
      console.error('[takeScreenshot] bridge.take_screenshot is undefined!');
      return;
    }
    var hint = document.getElementById('ghostHint');
    if (hint) {
      hint.textContent = '⏳ 截图中...';
      hint.style.color = '';
    }
    bridge.take_screenshot().then(function(result) {
      console.log('[takeScreenshot] result:', result);
      if (result && result !== 'null') {
        var data;
        if (typeof result === 'string') {
          data = JSON.parse(result);
        } else {
          data = result;
        }
        if (data) {
          if (hint) hint.textContent = '✅ 识别成功';
          if (hint) hint.style.color = '#4caf50';
          applyOcrResult(data);
          return;
        }
      }
      if (hint) {
        hint.textContent = '⚠️ 未识别到坐标，请重试或尝试粘贴';
        hint.style.color = '#e0504a';
      }
    }).catch(function(e) {
      console.error('[takeScreenshot] error:', e);
      if (hint) {
        hint.textContent = '❌ 截图失败: ' + e;
        hint.style.color = '#e0504a';
      }
    });
  } catch (e) {
    console.error('[takeScreenshot] exception:', e);
  }
}

/* ===== 调试：截图并显示图片 ===== */
function debugScreenshot() {
  console.log('[debugScreenshot] called');
  bridge.debug_screenshot().then(function(b64) {
    console.log('[debugScreenshot] got base64, length:', b64 ? b64.length : 'null');
    if (b64) {
      var container = document.getElementById('debugScreenshot');
      var img = document.getElementById('debugImg');
      if (img && container) {
        img.src = 'data:image/png;base64,' + b64;
        container.style.display = 'block';
      }
    }
  }).catch(function(e) {
    console.error('[debugScreenshot] error:', e);
  });
}

/* ===== 粘贴 ===== */
function pasteImage() {
  try {
    bridge.ocr_from_clipboard().then(function(jsonStr) {
      var result;
      if (typeof jsonStr === 'string') {
        result = JSON.parse(jsonStr);
      } else {
        result = jsonStr;
      }
      if (result) {
        applyOcrResult(result);
      }
    });
  } catch (e) {}
}

/* ===== 应用 OCR 结果 ===== */
function applyOcrResult(result) {
  if (!result) return;

  /* 提取鬼序号 */
  if (result.ghost_index != null && result.ghost_index > 0) {
    lastGhostIndex = result.ghost_index;
    console.log('[applyOcrResult] ghost_index:', result.ghost_index);
  }

  /* 如果识别到了地图 ID，先切换地图 */
  if (result.map_id) {
    /* 判断 map_id 属于小鬼还是大鬼，必要时切换鬼类型 */
    var foundInSmall = false;
    var foundInBig = false;
    for (var i = 0; i < mapList.length; i++) {
      if (mapList[i].id === result.map_id) {
        if (ghostType === 'small') foundInSmall = true;
        else foundInBig = true;
        break;
      }
    }
    /* 如果当前鬼类型找不到，需要切换 */
    if (!foundInSmall && !foundInBig) {
      /* 尝试在另一个类型里查找并切换 */
      try {
        var otherType = ghostType === 'small' ? 'big' : 'small';
        bridge.get_maps(otherType).then(function(jsonStr) {
          var otherMaps = JSON.parse(jsonStr);
          for (var j = 0; j < otherMaps.length; j++) {
            if (otherMaps[j].id === result.map_id) {
              /* 切换鬼类型后重新选择地图 */
              setGhostType(otherType);
              /* 等地图列表加载后再选地图 */
              setTimeout(function() {
                selectMap(result.map_id);
                fillCoordsAndLocate(result);
              }, 300);
              return;
            }
          }
          /* 两个类型都没找到，只填坐标 */
          fillCoordsAndLocate(result);
        });
        return;
      } catch (e) {
        /* 回退：只填坐标 */
        fillCoordsAndLocate(result);
        return;
      }
    }
    /* 当前类型找到了，直接选地图 */
    selectMap(result.map_id);
    /* 等地图图片加载完再定位 */
    setTimeout(function() {
      fillCoordsAndLocate(result);
    }, 500);
    return;
  }

  fillCoordsAndLocate(result);
}

function fillCoordsAndLocate(result) {
  var xInput = document.getElementById('ghostInputX');
  var yInput = document.getElementById('ghostInputY');
  if (result.x !== undefined) {
    xInput.value = result.x;
  }
  if (result.y !== undefined) {
    yInput.value = result.y;
  }
  locate();
}

/* ===== 清空 Canvas ===== */
function clearCanvas() {
  var canvas = document.getElementById('ghostCanvas');
  if (!canvas) return;
  var ctx = canvas.getContext('2d');
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  canvas.width = 0;
  canvas.height = 0;
}

/* ===== Canvas 绘制 ===== */
function drawMap(rangeData) {
  var canvas = document.getElementById('ghostCanvas');
  if (!canvas) return;
  var wrapper = canvas.parentElement;
  if (!wrapper) return;

  var ctx = canvas.getContext('2d');

  /* 如果没有地图图片，显示提示 */
  if (!mapImage) {
    var w = wrapper.clientWidth - 12;
    var h = wrapper.clientHeight - 12;
    canvas.width = Math.max(w, 200);
    canvas.height = Math.max(h, 100);
    ctx.fillStyle = 'var(--bg-panel)';
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.fillStyle = getComputedStyle(document.documentElement).getPropertyValue('--text-faint').trim();
    ctx.font = '14px Microsoft YaHei';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText('请选择地图', canvas.width / 2, canvas.height / 2);
    return;
  }

  /* 坐标映射 */
  var maxX = mapMaxX;
  var maxY = mapMaxY;

  /* 大唐境外超宽（maxX=638），切三段局部视图（范围取自 xlsm chart12/13/14 的 valAx 边界）。
   * 段由 datangView 决定（用户点按钮切换，或 locate 时按坐标自动跳段）。
   * 必须在画布尺寸计算之前确定，因为画布宽高比要按局部段算（否则整张超宽图被压扁）。*/
  var viewMinX = 0;
  var viewMaxX = maxX;
  if (currentMapId === 'datang' && datangView) {
    if (datangView === 'left') {
      viewMinX = 0; viewMaxX = 300;
    } else if (datangView === 'mid') {
      viewMinX = 200; viewMaxX = 450;
    } else if (datangView === 'right') {
      viewMinX = 350; viewMaxX = 638;
    }
  }

  /* 计算画布尺寸：适配容器。
   * 普通地图用整张图片的像素宽高比（贴合源图，不变形）；
   * 大唐境外局部视图时，用"源图中该 X 段对应的像素区域"的宽高比，
   * 否则超宽图的一小段会被按整图比例压成扁的。
   * 注意：用独立标志 isSegView 判断，不能用 viewMaxX<maxX——东段 viewMaxX=638=maxX 会误判。*/
  var isSegView = (currentMapId === 'datang' && datangView);
  var maxW = wrapper.clientWidth - 24;
  var maxH = wrapper.clientHeight - 24;
  var ratio;
  if (isSegView) {
    /* 局部视图：源图对应区域的像素宽 / 源图全高 */
    var segPixW = ((viewMaxX - viewMinX) / maxX) * mapImage.width;
    ratio = segPixW / mapImage.height;
  } else {
    ratio = mapImage.width / mapImage.height;
  }
  var w, h;

  if (maxW / maxH > ratio) {
    h = maxH;
    w = Math.round(h * ratio);
  } else {
    w = maxW;
    h = Math.round(w / ratio);
  }

  w = Math.max(w, 100);
  h = Math.max(h, 60);
  canvas.width = w;
  canvas.height = h;

  function toPixelX(cx) { return ((cx - viewMinX) / (viewMaxX - viewMinX)) * w; }
  function toPixelY(cy) { return (1 - cy / maxY) * h; } /* Y轴翻转 */

  /* --- 第1层：地图背景（局部视图时只画对应 X 段的源图区域）--- */
  if (isSegView) {
    var sx = (viewMinX / maxX) * mapImage.width;
    var sw = ((viewMaxX - viewMinX) / maxX) * mapImage.width;
    ctx.drawImage(mapImage, sx, 0, sw, mapImage.height, 0, 0, w, h);
  } else {
    ctx.drawImage(mapImage, 0, 0, w, h);
  }

  /* --- 第2层：半透明网格（按可视范围画）--- */
  drawGrid(ctx, w, h, viewMinX, viewMaxX, maxY, toPixelX, toPixelY);

  /* 如果没有 rangeData，只绘制背景和网格 */
  if (!rangeData) {
    drawMapName(ctx, w);
    return;
  }

  /* 解析 rangeData — 兼容两种格式 */
  var search = rangeData.search || {};
  var center = rangeData.center || {};

  var fakeX = center.x !== undefined ? center.x : (rangeData.fake_x !== undefined ? rangeData.fake_x : null);
  var fakeY = center.y !== undefined ? center.y : (rangeData.fake_y !== undefined ? rangeData.fake_y : null);
  var searchX1 = search.x1 !== undefined ? search.x1 : (rangeData.search_x1 !== undefined ? rangeData.search_x1 : null);
  var searchY1 = search.y1 !== undefined ? search.y1 : (rangeData.search_y1 !== undefined ? rangeData.search_y1 : null);
  var searchX2 = search.x2 !== undefined ? search.x2 : (rangeData.search_x2 !== undefined ? rangeData.search_x2 : null);
  var searchY2 = search.y2 !== undefined ? search.y2 : (rangeData.search_y2 !== undefined ? rangeData.search_y2 : null);
  var highProbPoints = rangeData.high_prob || [];

  /* --- 第3层：搜索范围红框（±50 正方形）--- */
  if (searchX1 !== null && searchY1 !== null && searchX2 !== null && searchY2 !== null) {
    var sx1 = toPixelX(searchX1);
    var sy1 = toPixelY(searchY2);
    var sx2 = toPixelX(searchX2);
    var sy2 = toPixelY(searchY1);

    ctx.strokeStyle = 'rgba(235, 80, 70, 0.7)';
    ctx.lineWidth = 2;
    ctx.setLineDash([]);
    ctx.strokeRect(sx1, sy1, sx2 - sx1, sy2 - sy1);

    ctx.fillStyle = 'rgba(235, 80, 70, 0.06)';
    ctx.fillRect(sx1, sy1, sx2 - sx1, sy2 - sy1);
  }


  /* --- 第5层：高概率白点（带发光效果）--- */
  for (var i = 0; i < highProbPoints.length; i++) {
    var pt = highProbPoints[i];
    var px = toPixelX(pt.x);
    var py = toPixelY(pt.y);

    /* 外发光 */
    var glow = ctx.createRadialGradient(px, py, 0, px, py, 10);
    glow.addColorStop(0, 'rgba(255, 255, 255, 0.6)');
    glow.addColorStop(1, 'rgba(255, 255, 255, 0)');
    ctx.fillStyle = glow;
    ctx.beginPath();
    ctx.arc(px, py, 10, 0, Math.PI * 2);
    ctx.fill();

    /* 实心白点 */
    ctx.fillStyle = 'rgba(255, 255, 255, 0.9)';
    ctx.beginPath();
    ctx.arc(px, py, 3, 0, Math.PI * 2);
    ctx.fill();
  }

  /* --- 第6层：假坐标金色圆点 + 光晕 --- */
  if (fakeX !== null && fakeY !== null) {
    var fpx = toPixelX(fakeX);
    var fpy = toPixelY(fakeY);

    /* 光晕 */
    var halo = ctx.createRadialGradient(fpx, fpy, 0, fpx, fpy, 16);
    halo.addColorStop(0, 'rgba(255, 215, 0, 0.5)');
    halo.addColorStop(1, 'rgba(255, 215, 0, 0)');
    ctx.fillStyle = halo;
    ctx.beginPath();
    ctx.arc(fpx, fpy, 16, 0, Math.PI * 2);
    ctx.fill();

    /* 金色实心圆 */
    ctx.fillStyle = 'rgba(255, 215, 0, 0.95)';
    ctx.beginPath();
    ctx.arc(fpx, fpy, 5, 0, Math.PI * 2);
    ctx.fill();

    /* 描边 */
    ctx.strokeStyle = 'rgba(180, 140, 0, 0.8)';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.arc(fpx, fpy, 5, 0, Math.PI * 2);
    ctx.stroke();

    /* --- 第7层：坐标标注文字 --- */
    var label = '(' + fakeX + ', ' + fakeY + ')';
    ctx.font = '11px Microsoft YaHei';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'bottom';

    /* 文字阴影 */
    ctx.fillStyle = 'rgba(0, 0, 0, 0.7)';
    ctx.fillText(label, fpx + 9, fpy - 1);
    /* 文字 */
    ctx.fillStyle = 'rgba(255, 215, 0, 0.95)';
    ctx.fillText(label, fpx + 8, fpy - 2);
  }

  /* --- 第8层：地图名称（左上角）--- */
  drawMapName(ctx, w);
}

/* ===== 绘制网格辅助线 ===== */
function drawGrid(ctx, w, h, minX, maxX, maxY, toPixelX, toPixelY) {
  ctx.strokeStyle = 'rgba(196, 163, 90, 0.06)';
  ctx.lineWidth = 1;
  ctx.setLineDash([]);

  /* 横线 */
  var stepY = Math.max(1, Math.round(maxY / 10));
  for (var cy = 0; cy <= maxY; cy += stepY) {
    var py = toPixelY(cy);
    ctx.beginPath();
    ctx.moveTo(0, py);
    ctx.lineTo(w, py);
    ctx.stroke();
  }

  /* 竖线（按可视 X 范围等分，刻度对齐到 10 的整数倍）*/
  var span = maxX - minX;
  var stepX = Math.max(1, Math.round(span / 10));
  var startCX = Math.ceil(minX / stepX) * stepX;
  for (var cx = startCX; cx <= maxX; cx += stepX) {
    var px = toPixelX(cx);
    ctx.beginPath();
    ctx.moveTo(px, 0);
    ctx.lineTo(px, h);
    ctx.stroke();
  }
}

/* ===== 绘制地图名称 ===== */
function drawMapName(ctx, w) {
  var name = '';
  for (var i = 0; i < mapList.length; i++) {
    if (mapList[i].id === currentMapId) {
      name = mapList[i].name;
      break;
    }
  }
  if (!name) return;

  ctx.font = '12px Microsoft YaHei';
  ctx.textAlign = 'left';
  ctx.textBaseline = 'top';

  /* 背景 */
  var textW = ctx.measureText(name).width;
  ctx.fillStyle = 'rgba(0, 0, 0, 0.5)';
  ctx.fillRect(4, 4, textW + 8, 18);

  /* 文字 */
  ctx.fillStyle = 'rgba(196, 163, 90, 0.85)';
  ctx.fillText(name, 8, 7);
}
