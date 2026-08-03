/* ===== settings.js — OCR 密钥设置页 ===== */
/* 「设置」页（复用原 account 侧栏项）：配置百度云 / 腾讯云 OCR 密钥。
   密钥落盘到 config.json，源码仓库不含任何密钥。 */

var _settingsInitialized = false;

function settingsHtml() {
  return ''
    + '<div style="height:100%;overflow:auto;padding:16px 18px;">'

    /* 标题 */
    + '<div style="font-size:14px;font-weight:700;color:var(--gold);letter-spacing:1px;margin-bottom:4px;">OCR 密钥配置</div>'
    + '<div style="font-size:11px;color:var(--text-dim);line-height:1.6;margin-bottom:18px;">'
    +   '开源版不含任何密钥，请填写你自己的云 OCR 密钥。<br>'
    +   '至少配置一组即可（百度 / 腾讯任选其一），保存后立即生效。'
    + '</div>'

    /* 百度云 */
    + '<div style="margin-bottom:20px;">'
    +   '<div style="font-size:12px;font-weight:700;color:var(--gold-bright);margin-bottom:8px;">百度云 OCR</div>'
    +   settingsField('baiduApiKey', 'API Key', '百度云 API Key')
    +   settingsField('baiduSecretKey', 'Secret Key', '百度云 Secret Key', true)
    + '</div>'

    /* 腾讯云 */
    + '<div style="margin-bottom:20px;">'
    +   '<div style="font-size:12px;font-weight:700;color:var(--gold-bright);margin-bottom:8px;">腾讯云 OCR</div>'
    +   settingsField('tencentSecretId', 'SecretId', '腾讯云 SecretId')
    +   settingsField('tencentSecretKey', 'SecretKey', '腾讯云 SecretKey', true)
    + '</div>'

    /* 状态提示 */
    + '<div id="settingsStatus" style="font-size:11px;min-height:18px;margin-bottom:12px;color:var(--text-dim);"></div>'

    /* 保存按钮 */
    + '<button id="settingsSaveBtn" onclick="saveOcrConfig()" style="'
    +   'background:var(--btn-bg);border:1px solid var(--btn-border);color:var(--gold);'
    +   'padding:6px 24px;font-size:12px;border-radius:3px;cursor:pointer;letter-spacing:1px;'
    + '">保存配置</button>'

    + '</div>';
}

/* 单个输入字段：label + input + 密码可见性切换（isSecret 时） */
function settingsField(id, label, placeholder, isSecret) {
  var html = ''
    + '<div style="margin-bottom:10px;">'
    +   '<div style="font-size:11px;color:var(--text-dim);margin-bottom:4px;">' + label + '</div>'
    +   '<div style="display:flex;align-items:center;gap:6px;">'
    +     '<input id="' + id + '" type="' + (isSecret ? 'password' : 'text') + '" placeholder="' + placeholder + '" '
    +       'style="flex:1;background:var(--input-bg);border:1px solid var(--input-border);color:var(--text);'
    +       'padding:5px 8px;font-size:12px;border-radius:3px;outline:none;font-family:inherit;" '
    +       'onfocus="this.style.borderColor=\'var(--input-focus)\'" '
    +       'onblur="this.style.borderColor=\'var(--input-border)\'" />'
    +     (isSecret
        ? '<span onclick="togglePwd(\'' + id + '\', this)" '
          + 'style="font-size:10px;color:var(--text-dim);cursor:pointer;user-select:none;white-space:nowrap;">显示</span>'
        : '')
    +   '</div>'
    + '</div>';
  return html;
}

/* 密码可见性切换 */
function togglePwd(inputId, toggleEl) {
  var input = document.getElementById(inputId);
  if (!input) return;
  if (input.type === 'password') {
    input.type = 'text';
    toggleEl.textContent = '隐藏';
  } else {
    input.type = 'password';
    toggleEl.textContent = '显示';
  }
}

/* 切到设置页时由 app.js 调用 */
function initSettingsPage() {
  var container = document.getElementById('settingsContent');
  if (!container) return;
  if (!_settingsInitialized) {
    container.innerHTML = settingsHtml();
    _settingsInitialized = true;
  }
  loadOcrConfig();
}

/* 回填当前配置 */
function loadOcrConfig() {
  bridge.get_ocr_config().then(function(resp) {
    var cfg = typeof resp === 'string' ? JSON.parse(resp) : resp;
    setVal('baiduApiKey', cfg.baidu_api_key);
    setVal('baiduSecretKey', cfg.baidu_secret_key);
    setVal('tencentSecretId', cfg.tencent_secret_id);
    setVal('tencentSecretKey', cfg.tencent_secret_key);
  }).catch(function(e) {
    showSettingsStatus('读取配置失败：' + e, false);
  });
}

/* 保存 */
function saveOcrConfig() {
  var baiduApiKey = getVal('baiduApiKey');
  var baiduSecretKey = getVal('baiduSecretKey');
  var tencentSecretId = getVal('tencentSecretId');
  var tencentSecretKey = getVal('tencentSecretKey');

  /* 至少配置一组完整密钥 */
  var baiduOk = baiduApiKey.trim() && baiduSecretKey.trim();
  var tencentOk = tencentSecretId.trim() && tencentSecretKey.trim();
  if (!baiduOk && !tencentOk) {
    showSettingsStatus('请至少完整填写一组（百度或腾讯）密钥', false);
    return;
  }
  /* 半填提示（一组里只填了一个） */
  if ((baiduApiKey.trim() || baiduSecretKey.trim()) && !baiduOk) {
    showSettingsStatus('百度云 API Key 和 Secret Key 需同时填写', false);
    return;
  }
  if ((tencentSecretId.trim() || tencentSecretKey.trim()) && !tencentOk) {
    showSettingsStatus('腾讯云 SecretId 和 SecretKey 需同时填写', false);
    return;
  }

  showSettingsStatus('保存中...', true);
  bridge.set_ocr_config(
    baiduApiKey.trim(),
    baiduSecretKey.trim(),
    tencentSecretId.trim(),
    tencentSecretKey.trim()
  ).then(function() {
    showSettingsStatus('保存成功，下次截图即生效', true);
  }).catch(function(e) {
    showSettingsStatus('保存失败：' + e, false);
  });
}

function showSettingsStatus(msg, ok) {
  var el = document.getElementById('settingsStatus');
  if (!el) return;
  el.textContent = msg;
  el.style.color = ok ? 'var(--gold-bright)' : '#e0504a';
}

function setVal(id, v) {
  var el = document.getElementById(id);
  if (el) el.value = v || '';
}
function getVal(id) {
  var el = document.getElementById(id);
  return el ? el.value : '';
}
