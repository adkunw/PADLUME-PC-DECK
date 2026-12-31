let grid;
let widgetsState = new Map();
let selectedWidgetId = null;

function showToast(msg) {
  const el = document.getElementById('toast');
  el.textContent = msg;
  setTimeout(() => {
    if (el.textContent === msg) el.textContent = '';
  }, 3000);
}

async function fetchInfo() {
  try {
    const res = await fetch('/api/info');
    const data = await res.json();
    document.getElementById('lanInfo').textContent = `LAN: ${data.lan_ip}:${data.port}`;
    document.getElementById('clientInfo').textContent = `Clients: ${data.connected_clients}`;
  } catch (e) {
    console.error('Failed to fetch info', e);
  }
}

function renderWidgetContent(w) {
  const label = w.config?.label || w.type;
  const accent = w.config?.accent || '#03F1D8';
  return `
    <div class="widget-type-tag" style="color: ${accent}">${w.type}</div>
    <div class="widget-title">${label}</div>
  `;
}

function addWidgetToGrid(w) {
  widgetsState.set(w.id, w);
  const widgetOpts = {
    id: w.id,
    w: w.w,
    h: w.h,
    content: renderWidgetContent(w),
  };
  if (w.x != null && w.y != null) {
    widgetOpts.x = w.x;
    widgetOpts.y = w.y;
  } else {
    widgetOpts.autoPosition = true;
  }
  const el = grid.addWidget(widgetOpts);

  const contentEl = el.querySelector('.grid-stack-item-content');
  contentEl.addEventListener('click', () => selectWidget(w.id));
}

function selectWidget(id) {
  selectedWidgetId = id;
  document.querySelectorAll('.grid-stack-item-content').forEach((el) => {
    el.classList.remove('selected');
  });

  const nodeEl = grid.getGridItems().find((item) => item.gridstackNode.id === id);
  if (nodeEl) {
    nodeEl.querySelector('.grid-stack-item-content').classList.add('selected');
  }

  const w = widgetsState.get(id);
  if (!w) return;

  document.getElementById('inspectorHint').classList.add('hidden');
  document.getElementById('inspectorForm').classList.remove('hidden');

  document.getElementById('propLabel').value = w.config?.label || '';
  document.getElementById('propType').value = w.type;
  document.getElementById('propAccent').value = w.config?.accent || '#03F1D8';
  document.getElementById('propFontSize').value = String(w.config?.font_size || 22);
  document.getElementById('propDisplayMode').value = w.config?.display_mode || 'value';
  document.getElementById('propClockMode').value = w.config?.clock_mode || 'clock_date';

  document.getElementById('wrapDisplayMode').classList.toggle('hidden', !w.type.startsWith('sensor_'));
  document.getElementById('wrapClockMode').classList.toggle('hidden', w.type !== 'clock');
  document.getElementById('wrapPath').classList.toggle('hidden', w.type !== 'shortcut_app');
  document.getElementById('wrapKeys').classList.toggle('hidden', w.type !== 'hotkey');
  document.getElementById('wrapAudio').classList.toggle('hidden', w.type !== 'audio_switch');
  document.getElementById('wrapDrive').classList.toggle('hidden', w.type !== 'sensor_drive_rw');
  document.getElementById('wrapSnippet').classList.toggle('hidden', w.type !== 'snippet');

  document.getElementById('propPath').value = w.config?.path || '';
  document.getElementById('propKeys').value = w.config?.keys || '';
  document.getElementById('propAudio').value = w.config?.device || '';
  document.getElementById('propDrive').value = w.config?.drive || 'ALL';
  document.getElementById('propSnippet').value = w.config?.text || '';
}

async function loadAudioDevices() {
  try {
    const res = await fetch('/api/audio-devices');
    const devices = await res.json();
    const sel = document.getElementById('propAudio');
    sel.innerHTML = '';
    devices.forEach((d) => {
      const opt = document.createElement('option');
      opt.value = d.id;
      opt.textContent = d.is_default ? `${d.name} (Default)` : d.name;
      sel.appendChild(opt);
    });
  } catch (e) {
    console.error('Failed to load audio devices', e);
  }
}

async function loadDrives() {
  try {
    const res = await fetch('/api/drives');
    const drives = await res.json();
    const sel = document.getElementById('propDrive');
    sel.innerHTML = '';
    drives.forEach((d) => {
      const opt = document.createElement('option');
      opt.value = d.mount;
      opt.textContent = d.label;
      sel.appendChild(opt);
    });
  } catch (e) {
    console.error('Failed to load drives', e);
  }
}

async function loadLayout() {
  const res = await fetch('/api/layout');
  const data = await res.json();
  grid.removeAll();
  widgetsState.clear();
  (data.widgets || []).forEach(addWidgetToGrid);
}

async function saveLayout() {
  const nodes = grid.save(false);
  const widgets = nodes.map((n) => {
    const existing = widgetsState.get(n.id) || { config: {} };
    return {
      id: n.id,
      type: existing.type || 'shortcut_app',
      x: Number(n.x ?? 0),
      y: Number(n.y ?? 0),
      w: Number(n.w ?? 1),
      h: Number(n.h ?? 1),
      config: existing.config || {},
    };
  });

  const payload = {
    grid: { columns: 6, rows: 4 },
    widgets,
  };

  const res = await fetch('/api/layout', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload),
  });

  if (res.ok) {
    showToast('Saved & Synced to Android!');
  } else {
    showToast('Failed to save layout');
  }
}

document.addEventListener('DOMContentLoaded', async () => {
  grid = GridStack.init({
    column: 6,
    maxRow: 4,
    cellHeight: 110,
    margin: 8,
    float: true,
    disableOneColumnMode: true,
    resizable: { handles: 'se, sw, ne, nw' },
  });

  await loadAudioDevices();
  await loadDrives();
  await loadLayout();
  await fetchInfo();
  setInterval(fetchInfo, 3000);

  document.querySelectorAll('.palette-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      if (!grid.willItFit({ w: 1, h: 1, autoPosition: true })) {
        showToast('Grid penuh! Maksimal 6×4');
        return;
      }
      const type = btn.dataset.type;
      const id = 'w_' + Date.now();
      const newWidget = {
        id,
        type,
        w: 1,
        h: 1,
        config: { label: btn.textContent.trim(), accent: '#03F1D8' },
      };
      addWidgetToGrid(newWidget);
      selectWidget(id);
    });
  });

  document.getElementById('inspectorForm').addEventListener('submit', (e) => {
    e.preventDefault();
    if (!selectedWidgetId) return;
    const w = widgetsState.get(selectedWidgetId);
    if (!w) return;

    w.config = {
      ...w.config,
      label: document.getElementById('propLabel').value.trim(),
      accent: document.getElementById('propAccent').value,
      font_size: Number(document.getElementById('propFontSize').value),
      display_mode: document.getElementById('propDisplayMode').value,
      clock_mode: document.getElementById('propClockMode').value,
      path: document.getElementById('propPath').value.trim(),
      keys: document.getElementById('propKeys').value.trim(),
      device: document.getElementById('propAudio').value.trim(),
      drive: document.getElementById('propDrive').value,
      text: document.getElementById('propSnippet').value,
    };

    const nodeEl = grid.getGridItems().find((item) => item.gridstackNode.id === selectedWidgetId);
    if (nodeEl) {
      nodeEl.querySelector('.grid-stack-item-content').innerHTML = renderWidgetContent(w);
    }
    showToast('Widget updated (click Save & Sync)');
  });

  document.getElementById('btnDeleteWidget').addEventListener('click', () => {
    if (!selectedWidgetId) return;
    const nodeEl = grid.getGridItems().find((item) => item.gridstackNode.id === selectedWidgetId);
    if (nodeEl) grid.removeWidget(nodeEl);
    widgetsState.delete(selectedWidgetId);
    selectedWidgetId = null;
    document.getElementById('inspectorForm').classList.add('hidden');
    document.getElementById('inspectorHint').classList.remove('hidden');
  });

  document.getElementById('btnSaveSync').addEventListener('click', saveLayout);

  document.getElementById('btnAdbReverse').addEventListener('click', async () => {
    const res = await fetch('/api/adb-reverse', { method: 'POST' });
    const data = await res.json();
    showToast(data.message || 'ADB Reverse triggered');
  });
});
