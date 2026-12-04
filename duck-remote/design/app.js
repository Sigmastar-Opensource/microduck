'use strict';
const $ = (selector) => document.querySelector(selector);
const all = (selector) => [...document.querySelectorAll(selector)];
const pending = new Map(),
  keys = new Set();
const sticks = { left: { x: 0, y: 0 }, right: { x: 0, y: 0 } };
const bindings = new Map();
// A standalone review mode never opens a control connection.
const previewMode = /(?:^|[?&])preview=1(?:&|$)/.test(location.search || '');
// The on-board camera's port, substituted when the daemon serves this file.
const MEDIAD_PORT = '{{MEDIAD_PORT}}';
let ws,
  client = null,
  owner = null,
  sequence = 0,
  heartbeat = 0;
let mode = 'drive',
  driveMode = null,
  policyEnabled = false,
  starting = false,
  stateAvailable = false,
  serviceReport = null,
  startupReport = null,
  managementAvailable = false;
let deviceOpen = false, hudOpen = false;
let gamepadNeedsNeutral = false;
const cancelHolds = [];
let heldX = false,
  xReady = false,
  lt = false,
  rt = false,
  rideReady = false;
let selectTimer = null,
  selectSource = null,
  modeTimer = null;
let inputMode = 'touch',
  gamepadIndex = null,
  previousButtons = [];
let reconnect,
  confirmCallback = null,
  chainTicks = 0,
  rollConfirmed = false,
  browserMotionActive = false;
const zeroMove = { vx: 0, vy: 0, vyaw: 0 };

function feedback(text) {
  $('#feedback').textContent = text;
  if (typeof document.createElement === 'function') recordEvent(text);
}
function send(value) {
  if (previewMode) throw Error('设计预览中不发送机器人指令');
  if (ws?.readyState !== WebSocket.OPEN) throw Error('连接已断开');
  ws.send(JSON.stringify(value));
}
function request(value, timeoutMs = 17000) {
  return new Promise((resolve, reject) => {
    const id = ++sequence;
    const timer = setTimeout(() => {
      pending.delete(id);
      reject(Error('请求超时'));
    }, timeoutMs);
    pending.set(id, { resolve, reject, timer });
    try {
      send({ ...value, id });
    } catch (error) {
      clearTimeout(timer);
      pending.delete(id);
      reject(error);
    }
  });
}
function rpc(method, params, timeoutMs = 17000) {
  return request({ jsonrpc: '2.0', method, ...(params === undefined ? {} : { params }) }, timeoutMs).then(
    (result) => {
      if (result?.accepted === false) throw Error(result.reason || '机器人拒绝操作');
      return result;
    },
  );
}
function notify(method, params) {
  try {
    send({ jsonrpc: '2.0', method, ...(params === undefined ? {} : { params }) });
  } catch {}
}
function own() {
  return ws?.readyState === WebSocket.OPEN && client !== null && owner === client;
}
function control() {
  if (!own()) {
    feedback('请先获取控制权。');
    return false;
  }
  return true;
}
async function action(method, params) {
  if (!control()) return null;
  try {
    const result = await rpc(method, params);
    feedback(result?.reason || '操作已提交');
    return result ?? {};
  } catch (error) {
    feedback(error.message);
    return null;
  }
}
function updateOwner(id) {
  owner = id;
  const claimLabel = own() ? '释放控制权' : id === null ? '获取控制权' : '控制权被占用';
  $('#claim').title = claimLabel;
  $('#claim').setAttribute('aria-label', claimLabel);
  $('#claim').dataset.owned = String(own());
  if (!own()) resetInput(false);
  if (typeof document.createElement === 'function') renderService();
}
$('#claim').onclick = async () => {
  try {
    if (own()) {
      resetInput();
      await request({ type: 'release' });
    } else await request({ type: 'claim' });
  } catch (error) {
    feedback(error.message);
  }
};

// Screen coordinates: x right, y down. gilrs uses positive y for stick up.
function axis(value) {
  return Math.abs(value) < 0.1 ? 0 : value;
}
function frame() {
  const lx = axis(sticks.left.x),
    ly = -axis(sticks.left.y);
  const rx = axis(sticks.right.x),
    ry = -axis(sticks.right.y);
  if (mode === 'head')
    return [
      zeroMove,
      { neck_pitch: ry * 2.5, head_pitch: -ly * 2.5, head_yaw: -lx * 2.5, head_roll: rx * 2.5 },
    ];
  if (mode === 'body')
    return [
      zeroMove,
      { z: ly * (ly >= 0 ? 0.01 : 0.025), pitch: ry * 0.2618, roll: rx * 0.2618, active: true },
    ];
  return [
    driveMode === 'roller'
      ? { vx: ly * (ly >= 0 ? 0.6 : 0.5), vy: 0, vyaw: -rx * 0.3 }
      : { vx: ly * 0.3, vy: -lx * 0.3, vyaw: -rx * 1.5 },
    null,
  ];
}
function drivingAllowed() {
  return !hudOpen && !deviceOpen && serviceReport?.mode !== 'commissioning';
}
function transmitFrame() {
  if (!drivingAllowed() || !own() || !stateAvailable || !driveMode) return;
  const [move, extra] = frame();
  const moving = Math.abs(move.vx) > 1e-6 || Math.abs(move.vy) > 1e-6 || Math.abs(move.vyaw) > 1e-6;
  // Keep a live non-zero command alive for robotd's deadman, but send the idle
  // zero only on the transition to idle. Repeated zero frames would overwrite
  // a voice step and make an idle browser look like an active controller.
  if (moving || browserMotionActive) notify('robot.move', move);
  browserMotionActive = moving;
  if (mode === 'head') notify('robot.head', extra);
  if (mode === 'body') notify('robot.pose', extra);
}
function displaySticks() {
  for (const side of ['left', 'right'])
    for (const axisName of ['x', 'y'])
      $('#' + side + axisName.toUpperCase()).textContent = sticks[side][axisName].toFixed(2);
}
function joystick(side) {
  const el = $('#' + side + 'Stick'),
    knob = el.querySelector('.knob');
  let pointer = null;
  function clear() {
    pointer = null;
    sticks[side].x = sticks[side].y = 0;
    knob.style.transform = 'translate(0,0)';
    displaySticks();
  }
  function move(event) {
    const rect = el.getBoundingClientRect(),
      radius = rect.width * 0.29;
    let x = (event.clientX - rect.left - rect.width / 2) / radius,
      y = (event.clientY - rect.top - rect.height / 2) / radius;
    const length = Math.hypot(x, y);
    if (length > 1) {
      x /= length;
      y /= length;
    }
    sticks[side].x = x;
    sticks[side].y = y;
    knob.style.transform = `translate(${x * radius}px,${y * radius}px)`;
    displaySticks();
    transmitFrame();
  }
  el.onpointerdown = (event) => {
    if ((event.button ?? 0) !== 0 || !drivingAllowed() || !control() || !stateAvailable || !driveMode || pointer !== null) return;
    pointer = event.pointerId;
    el.setPointerCapture(pointer);
    move(event);
  };
  el.onpointermove = (event) => {
    if (event.pointerId === pointer) move(event);
  };
  for (const name of ['pointerup', 'pointercancel', 'lostpointercapture'])
    el.addEventListener(name, (event) => {
      if (event.pointerId === pointer) {
        clear();
        transmitFrame();
      }
    });
  return clear;
}
const clearSticks = [joystick('left'), joystick('right')];
function resetInput(transmit = true) {
  const hadMotion = browserMotionActive;
  const hadPose = mode === 'body';
  const hadMouth = lt || rt;
  const hadRide = rideReady;
  clearSticks.forEach((clear) => clear());
  keys.clear();
  gamepadNeedsNeutral = true;
  cancelHolds.forEach((cancel) => cancel());
  heldX = xReady = false;
  clearTimeout(selectTimer);
  clearTimeout(modeTimer);
  selectSource = null;
  lt = rt = rideReady = false;
  browserMotionActive = false;
  if (transmit && own()) {
    if (hadMotion) notify('robot.stop');
    if (hadPose) notify('robot.pose', { z: 0, roll: 0, pitch: 0, active: false });
    if (hadMouth) notify('robot.mouth', { open: 0 });
    if (hadRide) notify('robot.sound', { tag: 'wheee', hold: false });
  }
  mode = 'drive';
  renderMode();
}
function renderMode() {
  const labels = {
    drive: [
      '驾驶模式',
      '左摇杆移动，右摇杆转向。松开摇杆停止。',
      '移动',
      '转向',
      '前进',
      '后退',
      '左移',
      '右移',
      '—',
      '—',
      '左转',
      '右转',
    ],
    head: [
      '头部模式',
      '摇杆控制四个头部关节，机器人停止移动。',
      '头部俯仰 / 偏转',
      '颈部俯仰 / 头部侧倾',
      '头部俯仰',
      '头部俯仰',
      '头部偏转',
      '头部偏转',
      '颈部俯仰',
      '颈部俯仰',
      '头部侧倾',
      '头部侧倾',
    ],
    body: [
      '体姿模式',
      '左摇杆调整高度，右摇杆调整躯干姿态。',
      '身体高度',
      '身体姿态',
      '升高',
      '下蹲',
      '—',
      '—',
      '前后俯仰',
      '前后俯仰',
      '左右侧倾',
      '左右侧倾',
    ],
  }[mode];
  [
    'modeTitle',
    'modeDescription',
    'leftTitle',
    'rightTitle',
    'leftNorth',
    'leftSouth',
    'leftWest',
    'leftEast',
    'rightNorth',
    'rightSouth',
    'rightWest',
    'rightEast',
  ].forEach((id, i) => {
    $('#' + id).textContent = labels[i];
  });
  $('#headMode').classList.toggle('selected', mode === 'head');
  $('#bodyMode').classList.toggle('selected', mode === 'body');
}
function changeMode(target) {
  if (!drivingAllowed() || !control()) return;
  const previous = mode;
  const hadMotion = browserMotionActive;
  const hadPose = previous === 'body';
  clearSticks.forEach((clear) => clear());
  keys.clear();
  mode = previous === target ? 'drive' : target;
  if (hadMotion) notify('robot.stop');
  if (hadPose) notify('robot.pose', { z: 0, roll: 0, pitch: 0, active: false });
  renderMode();
  transmitFrame();
}
$('#headMode').onclick = () => changeMode('head');
$('#bodyMode').onclick = () => changeMode('body');
$('#inputMode').onclick = $('#deviceInput').onclick = () => {
  inputMode = inputMode === 'touch' ? 'gamepad' : 'touch';
  resetInput();
  renderInputMode();
};
function renderInputMode() {
  $('#inputMode').textContent = inputMode === 'touch' ? '输入：触屏 / 键盘' : '输入：浏览器手柄';
  $('#deviceInput').textContent = $('#inputMode').textContent;
}
window.addEventListener('gamepadconnected', (event) => {
  gamepadIndex = event.gamepad.index;
  feedback(`已连接手柄：${event.gamepad.id}`);
});
window.addEventListener('gamepaddisconnected', (event) => {
  if (event.gamepad.index === gamepadIndex) {
    gamepadIndex = null;
    inputMode = 'touch';
    renderInputMode();
    resetInput();
    feedback('手柄已断开，已切回触屏输入。');
  }
});
function updateGamepad() {
  if (
    !drivingAllowed() ||
    inputMode !== 'gamepad' ||
    gamepadIndex === null ||
    !own() ||
    !stateAvailable ||
    !driveMode
  )
    return;
  const pad = navigator.getGamepads?.()[gamepadIndex];
  if (!pad) return;
  if (gamepadNeedsNeutral) {
    if (Array.from(pad.axes).some(axis) || Array.from(pad.buttons).some((button) => button.pressed || button.value > 0.1)) return;
    gamepadNeedsNeutral = false;
    previousButtons = [];
  }
  sticks.left.x = axis(pad.axes[0] || 0);
  sticks.left.y = axis(pad.axes[1] || 0);
  sticks.right.x = axis(pad.axes[2] || 0);
  sticks.right.y = axis(pad.axes[3] || 0);
  if (buttonPressed(pad, 8)) selectButtonDown();
  if (buttonReleased(pad, 8)) selectButtonUp();
  if (buttonPressed(pad, 9)) startButton();
  if (buttonPressed(pad, 3)) changeMode('head');
  if (buttonPressed(pad, 1)) changeMode('body');
  if (buttonPressed(pad, 0)) runBoundSkill('a');
  if (buttonPressed(pad, 2)) runBoundSkill('x');
  if (buttonPressed(pad, 4)) runBoundSkill('lb');
  if (buttonPressed(pad, 5)) runBoundSkill('rb');
  if (buttonPressed(pad, 13)) runBoundSkill('dpad_down');
  if (!drivingAllowed()) return;
  if (buttonPressed(pad, 12)) startModeHold();
  if (buttonReleased(pad, 12)) endModeHold();
  const left = pad.buttons[6]?.value || 0,
    right = pad.buttons[7]?.value || 0;
  lt = left > 0.1;
  rt = right > 0.1;
  mouth();
  if (right > 0.3 && !(previousButtons[7] > 0.3)) action('robot.sound', { tag: 'chirp' });
  if (left > 0.3 && !(previousButtons[6] > 0.3)) action('robot.sound', { tag: 'wheee', hold: true });
  if (left <= 0.1 && previousButtons[6] > 0.1) notify('robot.sound', { tag: 'wheee', hold: false });
  displaySticks();
  transmitFrame();
  previousButtons = pad.buttons.map((button) => button.value);
}
function buttonPressed(pad, index) {
  return Boolean(pad.buttons[index]?.pressed && !previousButtons[index]);
}
function buttonReleased(pad, index) {
  return Boolean(!pad.buttons[index]?.pressed && previousButtons[index]);
}
function runBoundSkill(key) {
  const skill = bindings.get(key);
  if (skill) runSkill(skill, key === 'x');
}
function startButton() {
  if (!$('#start').disabled) $('#start').onclick();
}
function selectButtonDown() {
  $('#select').press();
}
function selectButtonUp() {
  $('#select').release();
}
function startModeHold() {
  if (!modeTimer) $('#switchDrive').press();
}
function endModeHold() {
  $('#switchDrive').release();
}
function keyboard() {
  sticks.left.x = (keys.has('d') ? 1 : 0) - (keys.has('a') ? 1 : 0);
  sticks.left.y = (keys.has('s') ? 1 : 0) - (keys.has('w') ? 1 : 0);
  sticks.right.x = (keys.has('arrowright') ? 1 : 0) - (keys.has('arrowleft') ? 1 : 0);
  sticks.right.y = (keys.has('arrowdown') ? 1 : 0) - (keys.has('arrowup') ? 1 : 0);
  displaySticks();
  transmitFrame();
}
window.addEventListener('keydown', (event) => {
  if (/INPUT|SELECT|TEXTAREA/.test(event.target.tagName)) return;
  if (event.code === 'Space' && !event.repeat && event.target.tagName !== 'BUTTON' && !$('#confirmDialog').open) {
    event.preventDefault();
    stop();
    return;
  }
  if (!drivingAllowed() || $('#confirmDialog').open) return;
  const key = event.key.toLowerCase();
  if (['w', 'a', 's', 'd', 'arrowup', 'arrowdown', 'arrowleft', 'arrowright'].includes(key)) {
    event.preventDefault();
    if ((!event.repeat || keys.has(key)) && control() && stateAvailable && driveMode) {
      keys.add(key);
      keyboard();
    }
  }
});
window.addEventListener('keyup', (event) => {
  if (keys.delete(event.key.toLowerCase())) keyboard();
});
function stop() {
  resetInput();
  rpc('robot.stop')
    .then(() => feedback('已停止移动，关节力矩保持。'))
    .catch((error) => feedback(error.message));
}
$('#stop').onclick = stop;
function loseFocus() {
  if ($('#confirmDialog').open) $('#cancelConfirm').onclick();
  resetInput();
  if (own()) request({ type: 'release' }).catch(() => {});
}
window.addEventListener('blur', loseFocus);
window.addEventListener('pagehide', loseFocus);
document.addEventListener('visibilitychange', () => {
  if (document.hidden) loseFocus();
});

$('#init').onclick = async () => {
  if (!drivingAllowed() || !control() || starting) return;
  starting = true;
  $('#init').disabled = true;
  await action('robot.init');
  starting = false;
  renderControls();
};
$('#start').onclick = async () => {
  if (!drivingAllowed() || !control() || starting) return;
  starting = true;
  $('#start').disabled = true;
  const result = await action('robot.enable', { on: false, toggle: true });
  if (result) policyEnabled = !policyEnabled;
  starting = false;
  renderControls();
};
function renderControls() {
  $('#init').disabled = previewMode || starting || !drivingAllowed();
  $('#start').disabled = previewMode || starting || !drivingAllowed();
  const label = policyEnabled ? '停用策略' : '启用策略';
  $('#start').title = label;
  $('#start').setAttribute?.('aria-label', label);
  $('#startIcon').textContent = policyEnabled ? '⏸' : '▶';
  $('#policyRunning').hidden = !policyEnabled;
  $('#init').title = '舵机使能';
  $('#init').setAttribute?.('aria-label', '舵机使能');
}
function holdButton(el, down, end, allowed = () => true) {
  let pointer = null,
    virtual = false;
  cancelHolds.push(() => {
    const captured = pointer;
    pointer = null;
    virtual = false;
    if (captured !== null && el.hasPointerCapture?.(captured)) el.releasePointerCapture(captured);
  });
  el.press = () => {
    if (virtual || pointer !== null || !allowed() || !control()) return;
    virtual = true;
    down();
  };
  el.release = () => {
    if (!virtual) return;
    virtual = false;
    end(true);
  };
  el.onpointerdown = (event) => {
    if ((event.button ?? 0) !== 0 || pointer !== null || virtual || !allowed() || !control()) return;
    pointer = event.pointerId;
    el.setPointerCapture(pointer);
    down();
  };
  for (const name of ['pointerup', 'pointercancel', 'lostpointercapture'])
    el.addEventListener(name, (event) => {
      if (event.pointerId !== pointer) return;
      pointer = null;
      end(name === 'pointerup');
    });
}
function bindSelect(button) {
  holdButton(
    button,
    () => {
      if (selectSource !== null) return;
      selectSource = button;
      selectTimer = setTimeout(() => {
        if (selectSource === button && own()) releaseTorque('robot.shutdown');
      }, 2000);
    },
    (released) => {
      if (selectSource !== button) return;
      clearTimeout(selectTimer);
      selectSource = null;
      if (released) releaseTorque('robot.relax');
    },
  );
}
function releaseTorque(method) {
  resetInput();
  policyEnabled = false;
  renderControls();
  action(method);
}
bindSelect($('#select'));
holdButton(
  $('#switchDrive'),
  () => {
    if (!driveMode) {
      feedback('等待读取驱动模式。');
      return;
    }
    modeTimer = setTimeout(async () => {
      const target = driveMode === 'walk' ? 'roller' : 'walk';
      resetInput();
      const result = await action('robot.setMode', { mode: target });
      if (result) await refreshMode();
    }, 3000);
  },
  () => clearTimeout(modeTimer),
);
$('#reboot').onclick = () => confirmOperation('重启舵机？', '请支撑机身，重启可能使关节暂时失去力矩。', async () => {
  if (!deviceOpen) return;
  resetInput();
  const result = await action('robot.rebootMotors', { ids: [] });
  if (result) {
    policyEnabled = false;
    renderControls();
  }
});
function confirm(title, text, callback) {
  if ($('#confirmDialog').open) return;
  confirmCallback = callback;
  $('#confirmTitle').textContent = title;
  $('#confirmText').textContent = text;
  $('#confirmDialog').showModal();
}
$('#confirmDialog').addEventListener('cancel', () => { confirmCallback = null; });
$('#cancelConfirm').onclick = () => {
  confirmCallback = null;
  $('#confirmDialog').close();
};
$('#acceptConfirm').onclick = () => {
  const callback = confirmCallback;
  confirmCallback = null;
  $('#confirmDialog').close();
  callback?.();
};
function runSkill(name, chain) {
  if (!drivingAllowed()) return;
  const run = async () => {
    const result = await action('robot.do', { skill: name });
    if (chain && heldX && result && own()) xReady = true;
  };
  if (name === 'roulade' && !rollConfirmed)
    confirm('翻跟头？', '请确认周围有足够空间，机器人处于安全地面。确认后可按住 X 续接动作。', () => {
      rollConfirmed = true;
      run();
    });
  else run();
}
for (const button of all('[data-binding]')) {
  const key = button.dataset.binding;
  holdButton(
    button,
    () => {
      const skill = bindings.get(key);
      if (!skill) return;
      if (key === 'x') {
        heldX = true;
        xReady = false;
      }
      runSkill(skill, key === 'x');
    },
    () => {
      if (key === 'x') heldX = xReady = false;
    },
    drivingAllowed,
  );
}
function mouth() {
  if (own()) notify('robot.mouth', { open: lt || rt ? 1 : 0 });
}
holdButton(
  $('#rt'),
  () => {
    rt = true;
    mouth();
    action('robot.sound', { tag: 'chirp' });
  },
  () => {
    rt = false;
    mouth();
  },
  drivingAllowed,
);
holdButton(
  $('#lt'),
  async () => {
    lt = true;
    rideReady = false;
    mouth();
    const result = await action('robot.sound', { tag: 'wheee', hold: true });
    if (lt && result && own()) rideReady = true;
  },
  () => {
    lt = rideReady = false;
    mouth();
    if (own()) notify('robot.sound', { tag: 'wheee', hold: false });
  },
  drivingAllowed,
);
async function refreshMode() {
  try {
    const result = await rpc('robot.mode');
    driveMode = result.mode === 'walk' || result.mode === 'roller' ? result.mode : null;
    $('#driveMode').textContent =
      driveMode === 'walk' ? '行走' : driveMode === 'roller' ? '轮式' : '模式未知';
  } catch (error) {
    driveMode = null;
    $('#driveMode').textContent = '模式未知';
    feedback(error.message);
  }
}
async function refreshBindings() {
  try {
    const result = await rpc('pad.bindings');
    bindings.clear();
    for (const item of result.bindings) bindings.set(item.button, item.error ? '' : item.skill);
    for (const button of all('[data-binding]')) {
      const key = button.dataset.binding,
        item = result.bindings.find((entry) => entry.button === key);
      const label = { a: 'A', x: 'X', lb: 'LB', rb: 'RB', dpad_down: '方向下' }[key];
      const descriptions = {
        ground_pick: '拾取地面物体',
        roulade: '翻跟头；按住可连续翻跟头',
        kick_left: '左脚踢球',
        kick_right: '右脚踢球',
        sit_toggle: '坐下 / 站起',
        polite_bow: '礼貌鞠躬',
        bow: '鞠躬',
      };
      button.querySelector('.binding-name').textContent =
        `${label} · ${item?.error ? '绑定无效' : item?.skill || '未绑定'}`;
      button.querySelector('.binding-help').textContent = item?.error
        ? '此动作未安装或不可用'
        : item?.skill
          ? descriptions[item.skill] || `自定义动作：${item.skill}`
          : '当前没有绑定动作';
      button.disabled = !bindings.get(key);
      button.title = item?.error || (item?.skill ? descriptions[item.skill] || `自定义动作：${item.skill}` : '当前没有绑定动作');
    }
  } catch (error) {
    feedback(error.message);
  }
}
function connect() {
  clearTimeout(reconnect);
  const socket = new WebSocket((location.protocol === 'https:' ? 'wss://' : 'ws://') + location.host + '/ws');
  let busy = false;
  ws = socket;
  $('#linkState').textContent = '连接中';
  socket.onmessage = (event) => {
    if (socket !== ws) return;
    const value = JSON.parse(event.data);
    if (value.type === 'busy') {
      busy = true;
      feedback('已有浏览器连接，等待其退出后重试。');
    } else if (value.type === 'welcome') {
      client = value.client;
      managementAvailable = value.management === true;
      $('#managementCapability').textContent = managementAvailable
        ? 'D2 本机管理已启用'
        : '切换服务需显式启用';
      updateOwner(value.owner);
      $('#linkState').textContent = '已连接';
      refreshMode();
      refreshBindings();
      if (typeof document.createElement === 'function') refreshConsole();
      if (value.owner === null) request({ type: 'claim' }).catch((error) => feedback(error.message));
    } else if (value.type === 'owner') updateOwner(value.owner);
    else if (value.type === 'bus') {
      updateBusReport(value.report);
    } else if (value.type === 'startup') {
      startupReport = value.report || null;
      renderService();
    } else if (value.method === 'robot.state') {
      const state = value.params;
      stateAvailable = true;
      $('#powerState').textContent = state.safety?.limp
        ? '关节放松'
        : state.safety?.fallen
          ? '检测到跌倒'
          : `策略：${state.policy || '未知'}`;
      if (state.safety?.limp) {
        policyEnabled = false;
        renderControls();
      }
      $('#linkState').textContent = 'robotd 已连接';
      if (typeof document.createElement === 'function') receiveConsoleState(state);
    } else if (value.type === 'upstream') {
      stateAvailable = false;
      resetInput(false);
      $('#linkState').textContent = 'robotd 不可用';
      feedback(value.error || '等待 robotd');
    } else if (pending.has(value.id)) {
      const entry = pending.get(value.id);
      pending.delete(value.id);
      clearTimeout(entry.timer);
      value.error
        ? entry.reject(Error(typeof value.error === 'string' ? value.error : value.error.message))
        : entry.resolve(value.result);
    }
  };
  socket.onclose = () => {
    if (socket !== ws) return;
    updateOwner(null);
    stateAvailable = false;
    serviceReport = null;
    startupReport = null;
    renderService();
    driveMode = null;
    policyEnabled = false;
    rollConfirmed = false;
    renderControls();
    $('#linkState').textContent = busy ? '其他浏览器正在使用' : '连接断开';
    $('#powerState').textContent = '状态未知';
    $('#driveMode').textContent = '模式未知';
    if (typeof document.createElement === 'function') {
      consoleData.stateAt = 0;
      consoleData.healthAt = 0;
      consoleData.homed = null;
      renderConsole();
    }
    for (const entry of pending.values()) {
      clearTimeout(entry.timer);
      entry.reject(Error('连接已断开'));
    }
    pending.clear();
    reconnect = setTimeout(connect, 1500);
  };
  socket.onerror = () => socket.close();
}
setInterval(() => {
  updateGamepad();
  if (!own() || document.hidden) return;
  if (++heartbeat >= 10) {
    try {
      send({ type: 'heartbeat' });
    } catch {}
    heartbeat = 0;
  }
  transmitFrame();
  if (lt && rideReady) notify('robot.sound', { tag: 'wheee', hold: true });
  // Discrete skill calls use the bridge's request path; limit resends to leave room
  // for movement, pose, mouth and sound under its 200-message/second ceiling.
  if (++chainTicks >= 5) {
    chainTicks = 0;
    if (lt || rt) notify('robot.mouth', { open: 1 });
    if (heldX && xReady) {
      const skill = bindings.get('x');
      if (skill) notify('robot.do', { skill });
    }
  }
}, 20);
renderMode();
if (!previewMode) connect();
if (typeof document.createElement === 'function') initializeConsole();

// Local console model for health and diagnostic views.
const consoleData = {
  state: null,
  health: null,
  stateAt: 0,
  healthAt: 0,
  homed: null,
  group: 'all',
  events: [],
  refreshing: false,
};
const jointInfo = [
  [20, 'left', '左髋旋转'],
  [21, 'left', '左髋侧摆'],
  [22, 'left', '左髋俯仰'],
  [23, 'left', '左膝'],
  [24, 'left', '左踝'],
  [30, 'head', '颈部俯仰'],
  [31, 'head', '头部俯仰'],
  [32, 'head', '头部偏转'],
  [33, 'head', '头部侧倾'],
  [34, 'head', '嘴部'],
  [10, 'right', '右髋旋转'],
  [11, 'right', '右髋侧摆'],
  [12, 'right', '右髋俯仰'],
  [13, 'right', '右膝'],
  [14, 'right', '右踝'],
];
const finiteNumber = (value) => typeof value === 'number' && Number.isFinite(value);
const numberText = (value, digits = 1) => (finiteNumber(value) ? value.toFixed(digits) : '—');
const degrees = (value) => (finiteNumber(value) ? (value * 180) / Math.PI : null);
const velocityText = (value) =>
  Array.isArray(value) && value.length === 3 && value.every(finiteNumber)
    ? value.map((v) => v.toFixed(2)).join(' / ')
    : '—';
function setText(id, text) {
  const el = document.getElementById(id);
  if (el && el.textContent !== String(text)) el.textContent = text;
}
function recordEvent(message) {
  // Keep a bounded event history for this page session.
  if (!message) return;
  consoleData.events.unshift({ at: new Date().toLocaleTimeString('zh-CN', { hour12: false }), message });
  consoleData.events.length = Math.min(40, consoleData.events.length);
  const list = document.getElementById('eventList');
  list.replaceChildren(
    ...consoleData.events.map((event) => {
      const row = document.createElement('li'),
        time = document.createElement('time');
      time.textContent = event.at;
      row.append(time, document.createTextNode(event.message));
      return row;
    }),
  );
}
function updateBusReport(report) {
  const previousMode = serviceReport?.mode;
  serviceReport = report || null;
  if (previousMode !== 'commissioning' && serviceReport?.mode === 'commissioning') resetInput();
  if (
    serviceReport?.mode === 'commissioning' &&
    previousMode === 'commissioning' &&
    serviceReport.session === previous?.session &&
    previous.calibration
  ) {
    serviceReport.calibration = previous.calibration;
  }
  renderService();
}
function renderService() {
  const report = serviceReport || {};
  const sample = report.last_sample;
  const complete = report.calibration || null;
  const missing = complete?.uncalibrated_joints || [];
  const commissioning = report.mode === 'commissioning' && report.phase === 'ready';
  const torqueOff = report.torque_state === 'off' && !report.torque_off_pending && !report.motion;
  const hasLease = !previewMode && own();
  const sampleAge = report.updated_at_us - sample?.at_us;
  const ready = hasLease && commissioning && torqueOff && sampleAge >= 0 && sampleAge < 500000;
  const native = report.native || {};
  const startup = startupReport?.current || startupReport || {};
  const reportText =
    report.error ||
    (report.mode
      ? `模式 ${report.mode} · ${report.phase || '等待'} · 舵机样本 ${sample?.cycle ?? '—'} · 扭矩 ${report.torque_state || native.torque_state || '未知'}`
      : `启动 ${startup.step || startup.status || '等待'} · ${startup.message || startup.error || '等待 robotd 回报'}`);
  setText('serviceState', reportText);
  setText('startupState', `${startup.step || startup.status || '等待启动状态'} · ${startup.message || startup.error || '等待 robotd 回报'}`);
  setText('busState', reportText);
  setText('statusEnabled', typeof report.policy_enabled === 'boolean' ? (report.policy_enabled ? '开启' : '关闭') : '—');
  if (typeof report.policy_enabled === 'boolean') {
    policyEnabled = report.policy_enabled;
    renderControls();
  }
  setText('statusTorque', report.torque_state || (typeof native.torque_state_confirmed === 'boolean' ? (native.torque_state_confirmed ? '开启' : '关闭') : '—'));
  $('#driveControls').inert = !drivingAllowed();
  $('#deviceState').textContent = report.mode === 'commissioning' && !deviceOpen ? '标定模式 · 驾驶暂停' : '';
  $('#init').disabled = previewMode || starting || !drivingAllowed();
  $('#start').disabled = previewMode || starting || !drivingAllowed();
  setText(
    'calibrationStatus',
    complete
      ? `未标定 ${missing.length} / 15 · IMU ${complete.calibration?.imu_mount_verified ? '已核对' : '待核对'} · ${complete.motion_validation || '可验证'}`
      : '等待标定状态回读',
  );
  const rawServo = sample?.servos?.find(
    (servo) => servo.id === Number(document.getElementById('calJoint').value),
  );
  const calibratedJoint = complete?.calibration?.joints?.find(
    (joint) => joint.id === Number(document.getElementById('calJoint').value),
  );
  const physicalAngle =
    rawServo && calibratedJoint?.calibrated
      ? (
          (((rawServo.position_raw - calibratedJoint.zero_raw) * 360) / 4096) *
          calibratedJoint.direction
        ).toFixed(1)
      : null;
  setText('calRawPosition', rawServo ? `${rawServo.position_raw} counts` : '— counts');
  setText('calPhysicalAngle', physicalAngle === null ? '— °' : `${physicalAngle} °`);
  setText(
    'calTorqueState',
    report.torque_state ||
      (native.torque_state_confirmed === false
        ? '关闭'
        : native.torque_state_confirmed === true
          ? '开启'
          : '未知'),
  );
  setText('serviceBadge', report.phase === 'ready' ? '反馈有效' : report.phase || '等待回读');
  const captureEnabled = ready && document.getElementById('calConfirmed').checked;
  for (const id of [
    'movePosition',
    'moveNudgeDown',
    'moveApply',
    'moveNudgeUp',
    'captureJoint',
    'centerServos',
    'verifyImu',
  ]) {
    const element = document.getElementById(id);
    if (element) element.disabled = id === 'captureJoint' ? !captureEnabled : !ready;
  }
  $('#serviceRelax').disabled = !hasLease || report.mode !== 'commissioning';
  $('#modeCommissioning').disabled = !managementAvailable || !hasLease;
  $('#modeMotion').disabled = !managementAvailable || !hasLease;
  $('#completeCalibration').disabled =
    !managementAvailable ||
    !ready ||
    !commissioning ||
    !torqueOff ||
    !complete ||
    missing.length > 0 ||
    !complete.calibration?.imu_mount_verified;
}
async function serviceCommand(action, params = {}, timeoutMs = 17000) {
  if (previewMode) throw Error('设计预览中不发送机器人指令');
  if (!deviceOpen || !own()) throw Error('请在设备面板中获取控制权后操作');
  const result = await rpc('robot.busCommand', { action, ...params }, timeoutMs);
  if (result.calibration && serviceReport) serviceReport.calibration = result;
  else if (action === 'relax') serviceReport = { ...serviceReport, torque_state: 'pending', motion: null };
  renderService();
  return result;
}
function confirmOperation(title, text, operation) {
  confirm(title, text, async () => {
    try {
      await operation();
    } catch (error) {
      feedback(error.message);
    }
  });
}
function maintenance(action, mode) {
  const title = action === 'complete-calibration' ? '完成标定并核验？' : `切换到${mode === 'motion' ? '运动' : '标定'}模式？`;
  confirmOperation(title, '请支撑机身。设备将卸力，确认力矩关闭后重启控制服务。', async () => {
    if (!deviceOpen || !managementAvailable || !own()) throw Error('需要设备面板已打开、控制权有效且本机管理可用');
    const result = await request({ type: 'maintenance', action, mode, confirmed: true }, 180000);
    feedback(result?.message || `robotd 已重启：${result?.mode || '等待回读'}`);
  });
}
function receiveConsoleState(state) {
  consoleData.state = state;
  consoleData.stateAt = Date.now();
  renderConsole();
}
async function refreshConsole() {
  if (previewMode || consoleData.refreshing || ws?.readyState !== WebSocket.OPEN) return;
  consoleData.refreshing = true;
  const currentSocket = ws;
  try {
    await Promise.all([
      rpc('robot.health').then((health) => {
        if (ws === currentSocket) {
          consoleData.health = health;
          consoleData.healthAt = Date.now();
        }
      }),
      rpc('robot.policies').then((policies) => {
        if (ws === currentSocket)
          consoleData.homed = typeof policies.homed === 'boolean' ? policies.homed : null;
      }),
      rpc('robot.busStatus')
        .then(async (report) => {
          if (ws === currentSocket) {
            updateBusReport(report);
            if (report.mode === 'commissioning' && report.phase === 'ready') {
              try {
                const calibration = await rpc('robot.busCommand', { action: 'calibration-status' });
                if (ws === currentSocket && serviceReport?.session === report.session) {
                  serviceReport.calibration = calibration;
                }
              } catch (_) {
                /* status telemetry remains useful without the config snapshot */
              }
            }
            renderService();
          }
        })
        .catch(() => {}),
    ]);
  } catch (error) {
    // State streaming has its own connection; a failed query does not invalidate it.
    setText('healthReason', error.message);
  } finally {
    consoleData.refreshing = false;
    renderConsole();
  }
}
function renderConsole() {
  const state = consoleData.state,
    health = consoleData.health;
  const linked = previewMode || ws?.readyState === WebSocket.OPEN;
  const stateFresh =
    previewMode || (linked && consoleData.stateAt > 0 && Date.now() - consoleData.stateAt < 1500);
  const healthFresh =
    previewMode || (linked && consoleData.healthAt > 0 && Date.now() - consoleData.healthAt < 6000);
  const s = stateFresh ? state : null,
    h = healthFresh ? health : null;
  const age = consoleData.stateAt ? Math.max(0, Date.now() - consoleData.stateAt) : null;
  setText(
    'sampleAge',
    previewMode
      ? '演示样本'
      : age === null
        ? '等待反馈'
        : age < 1500
          ? `反馈 ${age} ms 前`
          : `反馈已过期 · ${(age / 1000).toFixed(0)} s`,
  );
  if (!s && state) setText('powerState', '状态已过期');
  const volts = h?.battery?.volts,
    percent = h?.battery?.percent,
    hz = s?.loop?.hz,
    temperature = h?.motors?.max_c;
  setText('metricVoltage', `${numberText(percent, 0)}%`);
  setText('metricHz', `${numberText(hz && hz > 0 ? hz : null)} Hz`);
  setText('metricTemperature', `${numberText(temperature)} °C`);
  setText('metricMissed', s ? `累计超期 ${s.loop?.missed ?? '—'} 次` : '等待有效控制周期');
  setText('metricHottest', h?.motors?.hottest ? `最热关节 · ${h.motors.hottest}` : '等待温度反馈');
  const validCount = s?.joints?.filter(finiteNumber).length;
  setText('metricJoints', `${validCount ?? '—'} / 15`);
  const requested = velocityText(s?.move?.requested),
    applied = velocityText(s?.move?.applied);
  const limits = s?.move?.limited_by?.length
    ? s.move.limited_by.join('、')
    : s
      ? '当前未报告限制'
      : '等待有效状态';
  setText('statusRequested', requested);
  setText('statusApplied', applied);
  setText('statusLimits', limits);
  setText('statusPolicy', s?.policy || '—');
  const home =
    healthFresh && consoleData.homed !== null ? (consoleData.homed ? '已完成' : '未完成') : '等待回读';
  setText('statusHome', home);
  setText(
    'safetyBadge',
    s ? (s.safety?.limp ? '关节放松' : s.safety?.fallen ? '检测到跌倒' : '未报告跌倒') : '未知',
  );
  const imu = h?.imu ? (h.imu.ready ? '已就绪' : '未就绪') : '—';
  setText('statusImu', imu);
  setText('statusGravity', velocityText(s?.safety?.gravity));
  setText('statusCpu', h ? `${numberText(h.cpu_temp_c)} °C` : '—');
  setText('statusBusErrors', h?.bus?.consecutive_errors ?? '—');
  setText('statusTickAge', h?.control_loop ? `${h.control_loop.last_tick_age_ms} ms 前` : '—');
  setText('healthBadge', h ? (h.healthy ? '健康' : h.degraded ? '降级' : '异常') : '未知');
  if (h)
    setText('healthReason', h.reason || (h.healthy ? '健康接口未报告异常。' : '健康接口未提供异常原因。'));
  else if (health) setText('healthReason', '健康数据已过期，等待新的查询结果。');
  setText('servoSource', previewMode ? '演示数据' : s ? 'robot.state · 实测角度' : '等待有效样本');
  if (!$('#hudPanel').hidden) renderJoints(stateFresh);
}
function setHudData(open) {
  if (open === hudOpen) return;
  if (open) setDeviceOpen(false);
  const wasMoving = browserMotionActive;
  resetInput();
  hudOpen = open;
  // A policy keeps walking on its own latch, so stopping the browser's frames is not
  // enough: opening the panel stops motion outright, while `robot.enable` stays as it was.
  if (open && own() && !wasMoving) notify('robot.stop');
  $('#hudPanel').hidden = !open;
  $('#hudData').setAttribute('aria-expanded', String(open));
  $('#driveControls').inert = !drivingAllowed();
  renderControls();
  if (open) {
    renderConsole();
    $('#hudClose').focus();
  } else $('#hudData').focus();
}
function setDeviceOpen(open) {
  if (open === deviceOpen) return;
  const wasMoving = browserMotionActive;
  resetInput();
  deviceOpen = open;
  if (open && own() && !wasMoving) notify('robot.stop');
  if (open) setHudData(false);
  $('#devicePanel').hidden = !open;
  $('#hudDevice').setAttribute('aria-expanded', String(open));
  $('#driveControls').inert = open;
  renderService();
  if (open) $('#deviceClose').focus();
  else $('#hudDevice').focus();
}
function initializeHudVideo() {
  const image = $('#mobileVideo');
  const button = $('#hudVideo');
  const status = $('#hudVideoStatus');
  const configured = new URLSearchParams(location.search).get('video');
  // On by default; `video=off` disables it, `video=<url>` selects another source, and preview
  // mode leaves it off.
  const source =
    configured === 'off' || (!configured && previewMode)
      ? null
      : configured || `http://${location.hostname}:${MEDIAD_PORT}/`;
  let url = null;
  if (source) {
    try {
      const parsed = new URL(source);
      if (['http:', 'https:'].includes(parsed.protocol) && !parsed.username && !parsed.password)
        url = parsed.href;
    } catch {
      // Keep the controls available when the source is misconfigured.
    }
  }
  let enabled = Boolean(url);
  let failed = false;
  let firstFrameTimer;
  let foreground = document.hasFocus();
  const invalid = Boolean(configured && configured !== 'off' && !url);
  button.hidden = !url;
  function sync() {
    const active = foreground && !document.hidden;
    if (!active || !enabled) {
      clearInterval(firstFrameTimer);
      image.removeAttribute('src');
      status.hidden = !(active && (invalid || failed));
    } else if (!image.hasAttribute('src')) {
      status.textContent = '正在连接画面…';
      status.hidden = false;
      image.src = url;
      const deadline = Date.now() + 5000;
      firstFrameTimer = setInterval(() => {
        if (image.naturalWidth) {
          clearInterval(firstFrameTimer);
          status.hidden = true;
        } else if (Date.now() >= deadline) fail();
      }, 100);
    }
    if (invalid) status.textContent = '画面地址无效';
    if (failed) status.textContent = '画面连接失败';
    const label = enabled ? '关闭画面' : failed ? '重试画面' : '开启画面';
    button.title = label;
    button.setAttribute('aria-label', label);
    button.setAttribute('aria-pressed', String(enabled));
  }
  function fail() {
    if (!image.hasAttribute('src')) return;
    enabled = false;
    failed = true;
    sync();
  }
  image.onerror = fail;
  button.onclick = () => {
    enabled = !enabled;
    failed = false;
    sync();
  };
  window.addEventListener('focus', () => { foreground = true; sync(); });
  window.addEventListener('blur', () => { foreground = false; sync(); });
  window.addEventListener('pagehide', () => { foreground = false; sync(); });
  window.addEventListener('pageshow', () => { foreground = document.hasFocus(); sync(); });
  document.addEventListener('visibilitychange', sync);
  return sync;
}
function renderJoints(fresh) {
  const state = consoleData.state;
  const search = (document.getElementById('jointSearch').value || '').trim().toLowerCase();
  const rows = jointInfo
    .map(([id, group, label], index) => ({ id, group, label, index }))
    .filter(
      (row) =>
        (consoleData.group === 'all' || row.group === consoleData.group) &&
        `${row.id} ${row.label}`.toLowerCase().includes(search),
    );
  const body = document.getElementById('jointRows');
  body.replaceChildren(
    ...rows.map(({ id, label, index }) => {
      const row = document.createElement('tr');
      const angle = degrees(state?.joints?.[index]),
        target = degrees(state?.targets?.[index]);
      const valid = finiteNumber(angle),
        status = valid ? (fresh ? '有效' : '已过期') : '未上报';
      const identity = document.createElement('td'),
        identifier = document.createElement('span');
      identifier.className = 'joint-id';
      identifier.textContent = id;
      identity.append(identifier, document.createTextNode(label));
      row.append(identity);
      const values = [
        status,
        numberText(angle),
        numberText(target),
        numberText(valid && finiteNumber(target) ? target - angle : null),
        numberText(state?.velocities?.[index], 2),
        numberText(state?.currents_ma?.[index], 0),
      ];
      const columns = ['state', 'angle', 'target', 'error', 'velocity', 'current'];
      values.forEach((value, i) => {
        const cell = document.createElement('td');
        cell.textContent = value;
        cell.dataset.col = columns[i];
        if (i === 0) cell.className = valid ? (fresh ? 'sample-live' : 'sample-stale') : 'sample-unknown';
        row.append(cell);
      });
      return row;
    }),
  );
  setText('jointCount', `${rows.length} / ${jointInfo.length} 个关节`);
}
function initializeConsole() {
  // Defer until the shared presentation state below has been initialized.
  queueMicrotask(() => {
    const hud = $('.mobile-hud');
    const measureHud = () => document.body.style.setProperty('--hud-h', `${hud.offsetHeight}px`);
    // The software keyboard shrinks the visual viewport without moving the layout viewport, so
    // the sheet measures its bottom against the former.
    const syncViewport = () => {
      measureHud();
      const viewport = window.visualViewport;
      const covered = viewport
        ? Math.max(0, window.innerHeight - viewport.height - viewport.offsetTop)
        : 0;
      document.body.style.setProperty('--kb-inset', `${covered}px`);
    };
    syncViewport();
    window.addEventListener('resize', syncViewport);
    window.addEventListener('orientationchange', syncViewport);
    window.visualViewport?.addEventListener('resize', syncViewport);
    window.visualViewport?.addEventListener('scroll', syncViewport);
    if (typeof ResizeObserver === 'function') new ResizeObserver(measureHud).observe(hud);
    const syncVideo = initializeHudVideo();
    syncVideo();
    document.addEventListener('contextmenu', (event) => {
      if (event.target.closest('.joystick, .skill-panel, .mobile-hud, .mobile-stop, #select, #switchDrive')) event.preventDefault();
    });
    const normalizeHash = () => {
      if (location.hash) history.replaceState(null, '', location.pathname + location.search);
    };
    normalizeHash();
    window.addEventListener('hashchange', normalizeHash);
    $('#hudData').onclick = () => setHudData(!hudOpen);
    $('#hudStop').onclick = stop;
    $('#hudClose').onclick = () => setHudData(false);
    window.addEventListener('keydown', (event) => {
      if (event.key !== 'Escape' || !hudOpen) return;
      event.preventDefault();
      setHudData(false);
    });
    $('#hudDevice').onclick = () => setDeviceOpen(!deviceOpen);
    $('#deviceClose').onclick = () => setDeviceOpen(false);
    $('#openCalibration').onclick = () => {
      const section = $('#calibrationTools');
      section.hidden = !section.hidden;
      $('#openCalibration').setAttribute('aria-expanded', String(!section.hidden));
      renderService();
    };
    all('[data-group]').forEach(
      (button) =>
        (button.onclick = () => {
          consoleData.group = button.dataset.group;
          all('[data-group]').forEach((item) => item.classList.toggle('selected', item === button));
          renderConsole();
        }),
    );
    document.getElementById('jointSearch').oninput = () => renderConsole();
    document.getElementById('modeCommissioning').onclick = () => maintenance('switch-mode', 'commissioning');
    document.getElementById('modeMotion').onclick = () => maintenance('switch-mode', 'motion');
    document.getElementById('completeCalibration').onclick = () =>
      maintenance('complete-calibration', 'commissioning');
    document.getElementById('serviceRelax').onclick = () =>
      serviceCommand('relax').catch((error) => feedback(error.message));
    document.getElementById('moveApply').onclick = () => {
      const id = Number($('#calJoint').value);
      const input = $('#movePosition');
      if (input.value === '' || !input.checkValidity()) return feedback('请输入有效的目标位置');
      const position = Number(input.value);
      confirmOperation('移动关节？', `将 ID ${id} 移动至 ${position} counts，请确认机身已支撑。`, async () => {
        await serviceCommand('move', { id, position, duration_ms: 2000 });
        feedback('移动完成，已回读');
      });
    };
    document.getElementById('moveNudgeDown').onclick = () => {
      const input = document.getElementById('movePosition');
      input.value = Math.max(0, Number(input.value || 2048) - 32);
    };
    document.getElementById('moveNudgeUp').onclick = () => {
      const input = document.getElementById('movePosition');
      input.value = Math.min(4095, Number(input.value || 2048) + 32);
    };
    document.getElementById('captureJoint').onclick = async () => {
      if (!document.getElementById('calConfirmed').checked) return;
      try {
        await serviceCommand('capture', {
          id: Number(document.getElementById('calJoint').value),
          angle_deg: Number(document.getElementById('calAngle').value),
          direction: Number(document.getElementById('calDirection').value),
          min_deg: Number(document.getElementById('calMin').value),
          max_deg: Number(document.getElementById('calMax').value),
        });
        feedback('标定已保存并回读');
      } catch (error) {
        feedback(error.message);
      }
    };
    $('#centerServos').onclick = () => {
      confirmOperation('舵机逐个居中？', '请确认机身已支撑且装配允许所有舵机到达编码器 2048。', async () => {
        await serviceCommand('center', { unassembled: true, duration_ms: 2000 }, 240000);
        feedback('居中动作完成，已回读');
      });
    };
    $('#verifyImu').onclick = () => {
      const text = $('#imuMount').value.trim();
      const mount_wxyz = text ? text.split(/[ ,]+/).map(Number) : [];
      if (text && (mount_wxyz.length !== 4 || !mount_wxyz.every(Number.isFinite))) return feedback('请输入 4 个有效的四元数分量');
      confirmOperation('保存 IMU 安装核对？', '请确认实际安装方向已和本次配置核对。', async () => {
        await serviceCommand('verify-imu', { confirmed: true, mount_wxyz });
        feedback('IMU 安装确认已回读');
      });
    };
    document.getElementById('calConfirmed').onchange = renderService;
    const select = document.getElementById('calJoint');
    jointInfo.forEach(([id, , label]) => {
      const option = document.createElement('option');
      option.value = id;
      option.textContent = `ID ${id} · ${label}`;
      select.append(option);
    });
    select.onchange = () => {
      document.getElementById('calConfirmed').checked = false;
      for (const id of ['calAngle', 'calMin', 'calMax']) document.getElementById(id).value = '';
      setText('calDraftStatus', '已切换关节 · 请重新填写并核对草稿参数');
      renderService();
    };
    all('#calAngle,#calDirection,#calMin,#calMax,#calConfirmed').forEach((input) =>
      input.addEventListener('input', () => setText('calDraftStatus', '本地草稿有修改 · 尚未保存到机器人')),
    );
    const referenceText = {
      zero: '零位是物理关节角度 0°，与编码器中心 2048、HOME 站姿分别核对。图示为方向概念，不代表所选关节的真实装配。',
      positive:
        '按关节定义的正方向摆动实物：counts 增加选 +1，counts 减少选 −1。此处仅显示概念说明，不控制舵机。',
      home: 'HOME 是模型定义的站姿，各关节角度通常不同。不能把 HOME 当作全部关节的物理零位。',
    };
    all('[data-reference]').forEach(
      (button) =>
        (button.onclick = () => {
          all('[data-reference]').forEach((item) => item.classList.toggle('selected', item === button));
          setText('referenceText', referenceText[button.dataset.reference]);
        }),
    );
    if (previewMode) initializePreview();
    else {
      renderConsole();
      setInterval(() => {
        renderConsole();
        if (!document.hidden) refreshConsole();
      }, 2000);
    }
  });
}
function initializePreview() {
  document.getElementById('previewBanner').hidden = false;
  setText('linkState', '设计预览');
  document.getElementById('claim').title = '演示模式下控制停用';
  document.getElementById('claim').setAttribute('aria-label', '演示模式下控制停用');
  setText('powerState', '演示 · 零速度保持');
  setText('driveMode', '演示 · 行走');
  for (const id of [
    'claim',
    'start',
    'stop',
    'select',
    'headMode',
    'bodyMode',
    'inputMode',
    'deviceInput',
    'switchDrive',
    'reboot',
    'lt',
    'rt',
  ])
    document.getElementById(id).disabled = true;
  const names = {
    lb: ['左脚踢球', 'kick_left'],
    rb: ['右脚踢球', 'kick_right'],
    a: ['低头捡物', 'ground_pick'],
    x: ['前滚翻', 'roulade'],
    dpad_down: ['坐下 / 站起', 'sit_toggle'],
  };
  all('[data-binding]').forEach((button) => {
    const [label, name] = names[button.dataset.binding];
    button.querySelector('.binding-name').textContent = `${button.dataset.binding.toUpperCase()} · ${label}`;
    button.querySelector('.binding-help').textContent = `${name} · 演示绑定`;
    button.disabled = true;
  });
  const now = Date.now(),
    base = [0, 0.06, -0.27, 0.56, -0.28, 0.06, -0.1, 0.04, -0.03, 0, 0, -0.06, -0.27, 0.56, -0.28];
  consoleData.state = {
    joints: base.map((value, index) => value + Math.sin(index) * 0.012),
    targets: base.map((value, index) => value + Math.sin(index + 0.3) * 0.009),
    velocities: base.map(() => 0.01),
    currents_ma: [],
    policy: 'walk',
    safety: { limp: false, fallen: false, gravity: [0.01, -0.02, -1] },
    move: { requested: [0, 0, 0], applied: [0, 0, 0], limited_by: [] },
    loop: { hz: 49.9, missed: 2 },
  };
  consoleData.stateAt = now;
  consoleData.healthAt = now;
  consoleData.homed = true;
  consoleData.health = {
    healthy: true,
    battery: { volts: 7.62, percent: 68.75 },
    motors: { max_c: 38.2, hottest: 'left_knee' },
    cpu_temp_c: 46.3,
    imu: { ready: true },
    bus: { consecutive_errors: 0 },
    control_loop: { last_tick_age_ms: 12 },
  };
  recordEvent('演示：HOME 回读完成，显示零速度保持。');
  recordEvent('设计预览已启动，未连接机器人。');
  for (const id of [
    'modeCommissioning',
    'modeMotion',
    'movePosition',
    'moveNudgeDown',
    'moveApply',
    'moveNudgeUp',
    'serviceRelax',
    'captureJoint',
    'centerServos',
    'verifyImu',
    'completeCalibration',
  ]) {
    const control = document.getElementById(id);
    if (control) control.disabled = true;
  }
  renderConsole();
  feedback('设计预览：可查看关节反馈、按组筛选关节并编辑标定草稿。所有机器人操作均已停用。');
}
