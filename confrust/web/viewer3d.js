/* ConfRust v1.3.0 — Studio-Grade Interactive 3D Cabinet Layout Viewer (1:1 mm)
 * 100% standalone, zero external dependencies, zero CDNs, high-DPI Retina canvas.
 * Global API: window.ConfRust3D.mount(containerEl, scene3d, opts)
 */
(function (global) {
  'use strict';

  const TAU = Math.PI * 2;
  const DEG = Math.PI / 180;

  function clamp(v, lo, hi) {
    return v < lo ? lo : v > hi ? hi : v;
  }

  function lerp(a, b, t) {
    return a + (b - a) * t;
  }

  function escHtml(s) {
    return String(s == null ? '' : s)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function safeUrl(u) {
    const s = String(u || '').trim();
    return /^https?:\/\//i.test(s) ? s : '';
  }

  /* ---------- Color & Lighting Utilities ---------- */
  function hexToRgb(hex) {
    let h = String(hex || '#94a3b8').replace('#', '').trim();
    if (h.length === 3) h = h[0] + h[0] + h[1] + h[1] + h[2] + h[2];
    const n = parseInt(h, 16);
    if (Number.isNaN(n)) return [148, 163, 184];
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }

  function rgbStr(r, g, b, a) {
    const rr = clamp(Math.round(r), 0, 255);
    const gg = clamp(Math.round(g), 0, 255);
    const bb = clamp(Math.round(b), 0, 255);
    if (a === undefined || a >= 0.999) return `rgb(${rr},${gg},${bb})`;
    return `rgba(${rr},${gg},${bb},${a.toFixed(3)})`;
  }

  function mixRgb(a, b, t) {
    return [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];
  }

  /* 5-stop scientific thermal colormap (W/cm^2 normalized 0..1) */
  const HEAT_STOPS = [
    [0.0, [37, 99, 235]],   // cool sapphire
    [0.25, [6, 182, 212]],  // cyan
    [0.50, [16, 185, 129]], // emerald
    [0.75, [245, 158, 11]], // amber
    [1.0, [239, 68, 68]],   // hot crimson
  ];

  function heatColorRgb(t) {
    const u = clamp(t, 0, 1);
    for (let i = 0; i < HEAT_STOPS.length - 1; i++) {
      const [t0, c0] = HEAT_STOPS[i];
      const [t1, c1] = HEAT_STOPS[i + 1];
      if (u <= t1) {
        const k = (u - t0) / Math.max(1e-6, t1 - t0);
        return mixRgb(c0, c1, k);
      }
    }
    return HEAT_STOPS[HEAT_STOPS.length - 1][1];
  }

  function deviceHeatDensity(dev) {
    const areaCm2 = Math.max(4, (dev.w_mm * dev.h_mm) / 100);
    return (dev.heat_w || 0) / areaCm2;
  }

  /* ---------- 3D Vector Math ---------- */
  function v3norm(x, y, z) {
    const l = Math.hypot(x, y, z) || 1;
    return [x / l, y / l, z / l];
  }

  function v3dot(a, b) {
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  }

  function v3cross(a, b) {
    return [
      a[1] * b[2] - a[2] * b[1],
      a[2] * b[0] - a[0] * b[2],
      a[0] * b[1] - a[1] * b[0],
    ];
  }

  const LIGHT_KEY = v3norm(0.46, 0.72, 0.56);
  const LIGHT_FILL = v3norm(-0.62, 0.24, 0.52);
  const LIGHT_RIM = v3norm(-0.18, 0.44, -0.88);

  /* ---------- Base Scoped Fallback Styles (:where for zero override conflict with app.css) ---------- */
  function ensureBaseStyles() {
    if (document.getElementById('confrust-viewer3d-base-css')) return;
    const style = document.createElement('style');
    style.id = 'confrust-viewer3d-base-css';
    style.textContent = `
:where(.viewer3d-wrap){display:flex;flex-direction:column;border:1px solid var(--line,#dce2eb);border-radius:var(--r-lg,10px);background:var(--surface,#fff);overflow:hidden;position:relative;user-select:none}
:where(.viewer3d-toolbar){display:flex;flex-wrap:wrap;align-items:center;gap:6px;padding:8px 10px;border-bottom:1px solid var(--line,#dce2eb);background:var(--surface-2,#f7f9fc)}
:where(.viewer3d-tb-group){display:inline-flex;align-items:center;gap:4px;flex-wrap:wrap}
:where(.viewer3d-tb-sep){width:1px;height:20px;background:var(--line,#dce2eb);margin:0 2px}
:where(.viewer3d-btn){display:inline-flex;align-items:center;gap:5px;padding:5px 9px;font-size:12px;font-weight:600;line-height:1.2;border-radius:var(--r-md,6px);border:1px solid var(--line,#dce2eb);background:var(--surface,#fff);color:var(--ink,#0f172a);cursor:pointer;transition:background .12s,border-color .12s,color .12s;white-space:nowrap}
:where(.viewer3d-btn:hover){background:var(--surface-hover,#eef2f7);border-color:var(--accent-line,#bfdbfe)}
:where(.viewer3d-btn.on),:where(.viewer3d-btn.active){background:var(--accent,#1d4ed8);border-color:var(--accent,#1d4ed8);color:var(--accent-on,#fff)}
:where(.viewer3d-slider-wrap){display:inline-flex;align-items:center;gap:6px;padding:3px 8px;border:1px solid var(--line,#dce2eb);border-radius:var(--r-md,6px);background:var(--surface,#fff);font-size:12px;color:var(--ink-2,#475569)}
:where(.viewer3d-slider-wrap input[type=range]){width:84px;accent-color:var(--accent,#1d4ed8);cursor:pointer;margin:0}
:where(.viewer3d-deg){font-family:var(--font-mono,monospace);font-variant-numeric:tabular-nums;font-weight:700;min-width:34px;text-align:right;color:var(--ink,#0f172a)}
:where(.viewer3d-stage){position:relative;width:100%;height:560px;min-height:420px;overflow:hidden;touch-action:none;cursor:grab}
:where(.viewer3d-stage.dragging){cursor:grabbing}
:where(.viewer3d-stage canvas){display:block;width:100%;height:100%}
:where(.viewer3d-hud){position:absolute;z-index:4;pointer-events:none;display:flex;flex-direction:column;gap:6px}
:where(.viewer3d-hud.top-left){top:10px;left:10px;align-items:flex-start}
:where(.viewer3d-hud.bottom-left){bottom:10px;left:10px;align-items:flex-start}
:where(.viewer3d-hud.top-right){top:10px;right:10px;align-items:flex-end}
:where(.viewer3d-hud-pill){padding:4px 9px;border-radius:999px;font-size:11.5px;font-weight:600;background:rgba(255,255,255,.88);color:#0f172a;border:1px solid rgba(15,23,42,.12);backdrop-filter:blur(6px);font-variant-numeric:tabular-nums}
html.dark :where(.viewer3d-hud-pill){background:rgba(15,23,36,.84);color:#e6edf3;border-color:rgba(255,255,255,.12)}
:where(.viewer3d-collision-alert){padding:6px 11px;border-radius:var(--r-md,6px);font-size:12px;font-weight:700;background:rgba(220,38,38,.92);color:#fff;border:1px solid #fecaca;box-shadow:0 4px 14px rgba(220,38,38,.35)}
:where(.viewer3d-hud-hover){position:absolute;z-index:6;pointer-events:none;padding:7px 10px;border-radius:var(--r-md,6px);background:rgba(15,23,42,.92);color:#f8fafc;font-size:12px;line-height:1.35;border:1px solid rgba(148,163,184,.28);box-shadow:0 8px 22px rgba(0,0,0,.32);max-width:250px;transform:translate(14px,-50%);transition:opacity .08s}
:where(.viewer3d-controls-hint){padding:4px 9px;border-radius:var(--r-md,6px);font-size:11px;background:rgba(255,255,255,.78);color:#475569;border:1px solid rgba(15,23,42,.08);backdrop-filter:blur(4px)}
html.dark :where(.viewer3d-controls-hint){background:rgba(15,23,36,.72);color:#93a4b8;border-color:rgba(255,255,255,.08)}
:where(.viewer3d-inspector){position:absolute;right:12px;bottom:12px;z-index:7;width:304px;max-width:calc(100% - 24px);background:var(--surface,#fff);color:var(--ink,#0f172a);border:1px solid var(--line,#dce2eb);border-radius:var(--r-lg,10px);box-shadow:var(--shadow-overlay,0 16px 36px rgba(15,23,42,.22));padding:12px;pointer-events:auto}
:where(.viewer3d-insp-head){display:flex;align-items:flex-start;justify-content:space-between;gap:8px;margin-bottom:8px}
:where(.viewer3d-insp-title){font-size:13px;font-weight:700;line-height:1.3}
:where(.viewer3d-insp-grid){display:grid;grid-template-columns:1fr 1fr;gap:6px 10px;font-size:12px;padding:8px 0;border-top:1px solid var(--line-2,#ecf0f5);border-bottom:1px solid var(--line-2,#ecf0f5);margin-bottom:9px}
:where(.viewer3d-insp-acts){display:flex;align-items:center;gap:6px;flex-wrap:wrap}
:where(.viewer3d-legend){position:absolute;left:10px;bottom:42px;z-index:5;padding:8px 10px;border-radius:var(--r-md,6px);background:rgba(255,255,255,.92);color:#0f172a;border:1px solid rgba(15,23,42,.12);backdrop-filter:blur(6px);font-size:11px;min-width:210px;pointer-events:none}
html.dark :where(.viewer3d-legend){background:rgba(15,23,36,.9);color:#e6edf3;border-color:rgba(255,255,255,.14)}
:where(.viewer3d-heat-scale){height:9px;border-radius:999px;margin:5px 0 3px;background:linear-gradient(90deg,#2563eb 0%,#06b6d4 25%,#10b981 50%,#f59e0b 75%,#ef4444 100%)}
:where(.viewer3d-legend-items){display:flex;justify-content:space-between;gap:8px;font-family:var(--font-mono,monospace);font-variant-numeric:tabular-nums;font-size:10.5px}
:where(.viewer3d-swatch){display:inline-block;width:9px;height:9px;border-radius:2px;margin-right:4px;vertical-align:middle}
@media (max-width:780px){:where(.viewer3d-stage){height:430px;min-height:360px}:where(.viewer3d-inspector){left:10px;right:10px;width:auto;bottom:10px}:where(.viewer3d-controls-hint){display:none}}
`;
    document.head.appendChild(style);
  }

  /* ---------- Camera Presets ---------- */
  const PRESETS = {
    iso:    { label: 'Изометрия',       yaw: 0.42,  pitch: 0.23, zoom: 1.0,  panX: 0, panY: 0 },
    front:  { label: 'Спереди',         yaw: 0.0,   pitch: 0.02, zoom: 1.04, panX: 0, panY: 0 },
    side:   { label: 'Сбоку (глубина)', yaw: 1.32,  pitch: 0.06, zoom: 1.12, panX: 0, panY: 0 },
    top:    { label: 'Сверху',          yaw: 0.16,  pitch: 1.24, zoom: 1.02, panX: 0, panY: 0 },
    inside: { label: 'Внутри 3/4',      yaw: 0.30,  pitch: 0.14, zoom: 1.28, panX: 0, panY: -10 },
  };

  /* ---------- Point-in-Polygon Hit Test ---------- */
  function pointInPoly(px, py, pts) {
    let inside = false;
    for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) {
      const xi = pts[i][0], yi = pts[i][1];
      const xj = pts[j][0], yj = pts[j][1];
      const intersect = ((yi > py) !== (yj > py)) &&
        (px < ((xj - xi) * (py - yi)) / ((yj - yi) || 1e-9) + xi);
      if (intersect) inside = !inside;
    }
    return inside;
  }

  /* ---------- 3D Engine Instance ---------- */
  function mount(containerEl, scene3d, opts) {
    if (!containerEl || !scene3d) {
      return { destroy() {}, setTheme() {}, exportPng() { return ''; }, setDoorAngle() {}, setPreset() {}, setOverlay() {} };
    }
    ensureBaseStyles();
    const options = opts || {};

    /* Normalize scene dimensions */
    const cabW = Math.max(200, Number(scene3d.cab_w) || 600);
    const cabH = Math.max(250, Number(scene3d.cab_h) || 800);
    const cabD = Math.max(150, Number(scene3d.cab_d) || 250);
    const plateX = Number(scene3d.plate_x ?? 24);
    const plateY = Number(scene3d.plate_y ?? 24);
    const plateW = Number(scene3d.plate_w ?? (cabW - 48));
    const plateH = Number(scene3d.plate_h ?? (cabH - 48));
    const plateOff = Number(scene3d.plate_offset_mm ?? 22);
    const devices = Array.isArray(scene3d.devices) ? scene3d.devices : [];
    const ducts = Array.isArray(scene3d.ducts) ? scene3d.ducts : [];
    const rails = Array.isArray(scene3d.rails_3d) ? scene3d.rails_3d : [];
    const doorCutouts = Array.isArray(scene3d.door_cutouts) ? scene3d.door_cutouts : [];
    const terminals = scene3d.terminals || null;
    const glands = Array.isArray(scene3d.glands) ? scene3d.glands : [];
    const hasCollision = !scene3d.depth_ok || devices.some(d => d.collision);

    /* Thermal normalization stats */
    let maxHeatDens = 0.05;
    let minHeatDens = Infinity;
    for (let i = 0; i < devices.length; i++) {
      const q = deviceHeatDensity(devices[i]);
      if (q > maxHeatDens) maxHeatDens = q;
      if (q < minHeatDens) minHeatDens = q;
    }
    if (!Number.isFinite(minHeatDens)) minHeatDens = 0;

    /* Interactive state */
    const st = {
      dark: !!options.dark,
      preset: 'iso',
      yaw: PRESETS.iso.yaw,
      pitch: PRESETS.iso.pitch,
      zoom: PRESETS.iso.zoom,
      panX: 0,
      panY: 0,
      tYaw: PRESETS.iso.yaw,
      tPitch: PRESETS.iso.pitch,
      tZoom: PRESETS.iso.zoom,
      tPanX: 0,
      tPanY: 0,
      velYaw: 0,
      velPitch: 0,
      doorDeg: 105,      // starts open 105° so every interior device + left duct + inner door are 100% unobstructed
      tDoorDeg: 105,
      explode: 0,
      tExplode: 0,
      xray: false,
      clearances: false,
      thermal: false,
      exploded: false,
      dims: true,
      hoveredDev: null,
      selectedDev: null,
      mouseX: 0,
      mouseY: 0,
      hoverVisible: false,
      destroyed: false,
      width: 800,
      height: 560,
      dpr: Math.min(window.devicePixelRatio || 1, 2),
      hitTargets: [], // { dev, polys: [[[x,y],...]], occluder?: true }
      rafId: 0,
      lastTs: 0,
      pulsePhase: 0,
    };

    /* Build DOM using @ui_design's exact CSS classes */
    containerEl.innerHTML = '';
    const wrap = document.createElement('div');
    wrap.className = 'viewer3d-wrap';

    const toolbar = document.createElement('div');
    toolbar.className = 'viewer3d-toolbar';
    toolbar.innerHTML = `
      <div class="viewer3d-tb-group" data-grp="presets">
        <button type="button" class="viewer3d-btn on" data-preset="iso" title="Изометрический вид 3/4">Изометрия</button>
        <button type="button" class="viewer3d-btn" data-preset="front" title="Вид прямо спереди">Спереди</button>
        <button type="button" class="viewer3d-btn" data-preset="side" title="Вид сбоку — контроль глубины и зазора до двери">Сбоку (глубина)</button>
        <button type="button" class="viewer3d-btn" data-preset="top" title="Вид сверху">Сверху</button>
        <button type="button" class="viewer3d-btn" data-preset="inside" title="Крупный план монтажной панели 3/4">Внутри 3/4</button>
      </div>
      <span class="viewer3d-tb-sep" aria-hidden="true"></span>
      <div class="viewer3d-tb-group" data-grp="door">
        <button type="button" class="viewer3d-btn on" data-act="door-toggle" title="Открыть / закрыть 3D-дверь шкафа">Закрыть дверь</button>
        <label class="viewer3d-slider-wrap" title="Угол открытия двери (0°–115°)">
          <span>Дверь</span>
          <input type="range" min="0" max="115" step="1" value="${st.doorDeg}" data-act="door-slider" aria-label="Угол открытия двери">
          <span class="viewer3d-deg" data-el="door-deg">${st.doorDeg}°</span>
        </label>
      </div>
      <span class="viewer3d-tb-sep" aria-hidden="true"></span>
      <div class="viewer3d-tb-group" data-grp="overlays">
        <button type="button" class="viewer3d-btn" data-ov="xray" title="Прозрачные стенки корпуса и двери (X-Ray)">Прозрачный корпус</button>
        <button type="button" class="viewer3d-btn" data-ov="clearances" title="3D зоны охлаждения ПЧ (100 мм) и дугогашения MCCB">Зоны охл. и дуги</button>
        <button type="button" class="viewer3d-btn" data-ov="thermal" title="Тепловая карта плотности тепловыделения (Вт/см²)">Тепловая карта</button>
        <button type="button" class="viewer3d-btn" data-ov="exploded" title="Разнести слои сборки шкафа по оси Z">Взрыв-схема</button>
        <button type="button" class="viewer3d-btn on" data-ov="dims" title="Габаритные размеры В×Ш×Г и зазор Δ">Размеры В×Ш×Г</button>
      </div>
      <span class="viewer3d-tb-sep" aria-hidden="true"></span>
      <div class="viewer3d-tb-group" data-grp="tools">
        <button type="button" class="viewer3d-btn" data-act="zoom-in" title="Приблизить (+)">+</button>
        <button type="button" class="viewer3d-btn" data-act="zoom-out" title="Отдалить (−)">−</button>
        <button type="button" class="viewer3d-btn" data-act="reset" title="Сбросить камеру (двойной клик)">Сброс</button>
        <button type="button" class="viewer3d-btn" data-act="png" title="Скачать 2× PNG-снимок 3D-сцены">Скачать PNG (3D)</button>
      </div>
    `;

    const stage = document.createElement('div');
    stage.className = 'viewer3d-stage';
    const canvas = document.createElement('canvas');
    canvas.setAttribute('role', 'img');
    canvas.setAttribute('aria-label', `Интерактивная 3D модель шкафа ${cabH}×${cabW}×${cabD} мм`);
    stage.appendChild(canvas);

    /* HUD top-left: cabinet badge + collision alert */
    const hudTL = document.createElement('div');
    hudTL.className = 'viewer3d-hud top-left';
    const statusPill = document.createElement('div');
    statusPill.className = 'viewer3d-hud-pill';
    statusPill.textContent = `${Math.round(cabH)}×${Math.round(cabW)}×${Math.round(cabD)} мм · ${scene3d.ip || 'IP54'} · ${devices.length} апп.${scene3d.is_demo ? ' · ДЕМО' : ''}`;
    hudTL.appendChild(statusPill);

    if (hasCollision) {
      const colAlert = document.createElement('div');
      colAlert.className = 'viewer3d-collision-alert';
      colAlert.textContent = `⚠ КОЛЛИЗИЯ: ${scene3d.deepest_tag || 'аппарат'} (Δ = ${scene3d.depth_clearance_mm} мм)`;
      hudTL.appendChild(colAlert);
    }
    stage.appendChild(hudTL);

    /* Controls hint directly on stage (positioned bottom-right by app.css) */
    const hintEl = document.createElement('div');
    hintEl.className = 'viewer3d-controls-hint';
    hintEl.textContent = 'ЛКМ: вращение · ПКМ / Shift: сдвиг · Колесо: масштаб · Клик: карточка';
    stage.appendChild(hintEl);

    /* Thermal Legend (hidden until Thermal mode enabled) */
    const legendEl = document.createElement('div');
    legendEl.className = 'viewer3d-legend';
    legendEl.hidden = true;
    legendEl.innerHTML = `
      <div style="font-weight:700;margin-bottom:2px">Тепловая плотность (Вт/см²)</div>
      <div class="viewer3d-heat-scale"></div>
      <div class="viewer3d-legend-items">
        <span>${minHeatDens.toFixed(2)}</span>
        <span>${((minHeatDens + maxHeatDens) * 0.5).toFixed(2)}</span>
        <span>${maxHeatDens.toFixed(2)} Вт/см²</span>
      </div>
      <div style="margin-top:4px;opacity:.85">Σ ${Math.round(scene3d.total_heat_w || 0)} Вт · отвод ${Math.round(scene3d.nat_cooling_w || 0)} Вт ${scene3d.needs_fan ? '· <b>обдув</b>' : '· норма'}</div>
    `;
    stage.appendChild(legendEl);

    /* Hover HUD Badge */
    const hoverEl = document.createElement('div');
    hoverEl.className = 'viewer3d-hud-hover';
    hoverEl.hidden = true;
    stage.appendChild(hoverEl);

    /* Clickable 3D Device Inspector Panel */
    const inspEl = document.createElement('div');
    inspEl.className = 'viewer3d-inspector';
    inspEl.hidden = true;
    stage.appendChild(inspEl);

    wrap.appendChild(toolbar);
    wrap.appendChild(stage);
    containerEl.appendChild(wrap);

    const ctx = canvas.getContext('2d');
    const doorSlider = toolbar.querySelector('[data-act="door-slider"]');
    const doorDegEl = toolbar.querySelector('[data-el="door-deg"]');
    const doorToggleBtn = toolbar.querySelector('[data-act="door-toggle"]');

    /* ---------- Coordinate Mapping (mm -> centered right-handed world space) ---------- */
    function mmToW(xm, ym, zm) {
      return [xm - cabW * 0.5, cabH * 0.5 - ym, zm - cabD * 0.5];
    }

    /* ---------- Camera Basis & Perspective Projection ---------- */
    function computeCamera() {
      const cy = Math.cos(st.yaw), sy = Math.sin(st.yaw);
      const cp = Math.cos(st.pitch), sp = Math.sin(st.pitch);
      // Camera eye direction from target (when yaw=0, pitch=0 -> camera at +Z looking to -Z)
      const dirX = sy * cp;
      const dirY = sp;
      const dirZ = cy * cp;

      const diag = Math.hypot(cabW, cabH, cabD);
      const fovDist = diag * 2.55;
      const eyeDist = diag * 2.25;

      const eye = [
        st.panX + dirX * eyeDist,
        st.panY + dirY * eyeDist,
        dirZ * eyeDist,
      ];
      // Basis vectors: forward (from eye to target), right, up
      const fwd = [-dirX, -dirY, -dirZ];
      const right = v3norm(cy, 0, -sy);
      const up = v3cross(right, fwd);

      const minDim = Math.min(st.width, st.height);
      const baseScale = (minDim * 0.67 / Math.max(cabH * 1.06, cabW * 1.15, diag * 0.78)) * st.zoom;
      const cx = st.width * 0.51;
      const cyScr = st.height * 0.525;

      function project(wx, wy, wz) {
        const rx = wx - eye[0];
        const ry = wy - eye[1];
        const rz = wz - eye[2];
        const camZ = rx * fwd[0] + ry * fwd[1] + rz * fwd[2];
        const camX = rx * right[0] + ry * right[1] + rz * right[2];
        const camY = rx * up[0] + ry * up[1] + rz * up[2];
        const safeZ = Math.max(80, camZ);
        const persp = (fovDist / safeZ) * baseScale;
        return [cx + camX * persp, cyScr - camY * persp, camZ];
      }

      return { eye, fwd, right, up, baseScale, fovDist, project };
    }

    /* ---------- Shading Model (3-Point Studio + Specular Metallic) ---------- */
    function shadeFace(baseRgb, normal, viewDir, mat) {
      const n = normal;
      const dKey = Math.max(0, v3dot(n, LIGHT_KEY));
      const dFill = Math.max(0, v3dot(n, LIGHT_FILL));
      const dRim = Math.max(0, v3dot(n, LIGHT_RIM));
      const hemi = 0.34 + 0.07 * n[1];
      let lum = hemi + 0.54 * dKey + 0.22 * dFill + 0.11 * dRim;

      // Subtle cool shadow tint + warm highlight
      let r = baseRgb[0] * lum;
      let g = baseRgb[1] * lum;
      let b = baseRgb[2] * (lum + (1 - dKey) * 0.04);

      // Specular Phong highlight for metallic / glossy surfaces
      if (mat && mat.spec > 0) {
        const hx = LIGHT_KEY[0] + viewDir[0];
        const hy = LIGHT_KEY[1] + viewDir[1];
        const hz = LIGHT_KEY[2] + viewDir[2];
        const hn = v3norm(hx, hy, hz);
        const ndh = Math.max(0, v3dot(n, hn));
        const sp = Math.pow(ndh, mat.shine || 24) * mat.spec * 255;
        r += sp;
        g += sp * 1.01;
        b += sp * 1.04;
      }
      if (mat && mat.emissive) {
        r = lerp(r, baseRgb[0] * 1.15, mat.emissive);
        g = lerp(g, baseRgb[1] * 1.15, mat.emissive);
        b = lerp(b, baseRgb[2] * 1.15, mat.emissive);
      }
      return [r, g, b];
    }

    /* ---------- Primitive Drawers (Axis-Aligned & Oriented 3D Boxes / Quads) ---------- */
    function drawQuad(cam, pts3, normal, baseRgb, optsQ) {
      const o = optsQ || {};
      const cx = (pts3[0][0] + pts3[2][0]) * 0.5;
      const cy = (pts3[0][1] + pts3[2][1]) * 0.5;
      const cz = (pts3[0][2] + pts3[2][2]) * 0.5;
      const viewDir = v3norm(cam.eye[0] - cx, cam.eye[1] - cy, cam.eye[2] - cz);
      const facing = v3dot(normal, viewDir);
      if (!o.doubleSided && facing <= 0.0005) return null;
      const effNormal = facing >= 0 ? normal : [-normal[0], -normal[1], -normal[2]];

      const p2 = pts3.map(p => cam.project(p[0], p[1], p[2]));
      const alpha = o.alpha !== undefined ? o.alpha : 1;
      const shaded = o.unlit ? baseRgb : shadeFace(baseRgb, effNormal, viewDir, o.mat);

      ctx.beginPath();
      ctx.moveTo(p2[0][0], p2[0][1]);
      for (let i = 1; i < p2.length; i++) ctx.lineTo(p2[i][0], p2[i][1]);
      ctx.closePath();

      if (alpha > 0.001) {
        ctx.fillStyle = rgbStr(shaded[0], shaded[1], shaded[2], alpha);
        ctx.fill();
      }
      if (o.stroke !== false) {
        const sw = o.lineWidth || 0.7;
        if (o.dash) ctx.setLineDash(o.dash);
        if (o.strokeColor) {
          ctx.strokeStyle = o.strokeColor;
        } else {
          const dk = o.edgeDarken ?? 0.62;
          ctx.strokeStyle = rgbStr(shaded[0] * dk, shaded[1] * dk, shaded[2] * dk, Math.min(1, alpha * 0.92 + 0.12));
        }
        ctx.lineWidth = sw;
        ctx.lineJoin = 'round';
        ctx.stroke();
        if (o.dash) ctx.setLineDash([]);
      }
      return p2;
    }

    function drawLine3D(cam, a, b, color, width, dash) {
      const pa = cam.project(a[0], a[1], a[2]);
      const pb = cam.project(b[0], b[1], b[2]);
      ctx.beginPath();
      if (dash) ctx.setLineDash(dash);
      ctx.moveTo(pa[0], pa[1]);
      ctx.lineTo(pb[0], pb[1]);
      ctx.strokeStyle = color;
      ctx.lineWidth = width || 1;
      ctx.stroke();
      if (dash) ctx.setLineDash([]);
      return [pa, pb];
    }

    /* Draw an axis-aligned 3D box in world coords [x0..x1, y0..y1, z0..z1] with backface culling.
       Because a box is convex, all visible faces (at most 3) are mutually non-overlapping! */
    function drawBoxW(cam, x0, y0, z0, x1, y1, z1, baseRgb, optsB) {
      const o = optsB || {};
      const facesRgb = o.faceColors || null; // optional { front, back, left, right, top, bottom }
      const recorded = o.recordPolys || null;
      const faces = [
        // Front (+Z)
        {
          n: [0, 0, 1],
          pts: [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
          c: facesRgb && facesRgb.front ? facesRgb.front : baseRgb,
        },
        // Back (-Z)
        {
          n: [0, 0, -1],
          pts: [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
          c: facesRgb && facesRgb.back ? facesRgb.back : baseRgb,
        },
        // Right (+X)
        {
          n: [1, 0, 0],
          pts: [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
          c: facesRgb && facesRgb.right ? facesRgb.right : baseRgb,
        },
        // Left (-X)
        {
          n: [-1, 0, 0],
          pts: [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
          c: facesRgb && facesRgb.left ? facesRgb.left : baseRgb,
        },
        // Top (+Y)
        {
          n: [0, 1, 0],
          pts: [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
          c: facesRgb && facesRgb.top ? facesRgb.top : baseRgb,
        },
        // Bottom (-Y)
        {
          n: [0, -1, 0],
          pts: [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
          c: facesRgb && facesRgb.bottom ? facesRgb.bottom : baseRgb,
        },
      ];
      for (let i = 0; i < 6; i++) {
        const f = faces[i];
        const p2 = drawQuad(cam, f.pts, f.n, f.c, o);
        if (p2 && recorded) recorded.push(p2);
      }
    }

    /* Convenience: draw box specified in cabinet mm coords (x left, y top, z rear) + zShift */
    function drawBoxMM(cam, xm, ym, zm, wm, hm, dm, baseRgb, optsB) {
      const x0 = xm - cabW * 0.5;
      const x1 = x0 + wm;
      const y1 = cabH * 0.5 - ym;
      const y0 = y1 - hm;
      const z0 = zm - cabD * 0.5;
      const z1 = z0 + dm;
      drawBoxW(cam, x0, y0, z0, x1, y1, z1, baseRgb, optsB);
    }

    /* Draw a 3D prism/cylinder along Z or Y (hexagonal/octagonal for cable glands & buttons) */
    function drawPrismY(cam, cxW, y0, y1, czW, rad, sides, baseRgb, optsP) {
      const o = optsP || {};
      const topPts = [];
      const botPts = [];
      for (let i = 0; i < sides; i++) {
        const a = (i / sides) * TAU + Math.PI / sides;
        const px = cxW + Math.cos(a) * rad;
        const pz = czW + Math.sin(a) * rad;
        topPts.push([px, y1, pz]);
        botPts.push([px, y0, pz]);
      }
      for (let i = 0; i < sides; i++) {
        const j = (i + 1) % sides;
        const midA = ((i + 0.5) / sides) * TAU + Math.PI / sides;
        const n = [Math.cos(midA), 0, Math.sin(midA)];
        drawQuad(cam, [botPts[i], botPts[j], topPts[j], topPts[i]], n, baseRgb, o);
      }
      drawQuad(cam, topPts, [0, 1, 0], baseRgb, o);
      drawQuad(cam, botPts.slice().reverse(), [0, -1, 0], baseRgb, o);
    }

    /* ---------- Door Transform Helpers (Hinge at left-front x_mm=0, z_mm=cabD + zDoorOff) ---------- */
    function makeDoorTransform(angleRad, zDoorShift) {
      const hx = -cabW * 0.5;
      const hz = cabD * 0.5 + zDoorShift;
      const c = Math.cos(angleRad);
      const s = Math.sin(angleRad);
      // Local door space: u = distance from left hinge (0..cabW), v = mm from top (0..cabH), w = +outward / -inward from door front plane
      const axU = [c, 0, s];
      const axV = [0, -1, 0];
      const axW = [-s, 0, c];
      function pt(u, v, w) {
        return [
          hx + u * axU[0] + w * axW[0],
          cabH * 0.5 - v,
          hz + u * axU[2] + w * axW[2],
        ];
      }
      function norm(nu, nv, nw) {
        return [
          nu * axU[0] + nw * axW[0],
          -nv,
          nu * axU[2] + nw * axW[2],
        ];
      }
      function drawDoorBox(cam, u0, v0, w0, u1, v1, w1, rgb, optsB) {
        const o = optsB || {};
        const fc = o.faceColors || null;
        const faces = [
          // Outer (+W)
          { n: norm(0, 0, 1), pts: [pt(u0, v1, w1), pt(u1, v1, w1), pt(u1, v0, w1), pt(u0, v0, w1)], c: (fc && fc.front) || rgb },
          // Inner (-W)
          { n: norm(0, 0, -1), pts: [pt(u1, v1, w0), pt(u0, v1, w0), pt(u0, v0, w0), pt(u1, v0, w0)], c: (fc && fc.back) || rgb },
          // Right (+U)
          { n: norm(1, 0, 0), pts: [pt(u1, v1, w1), pt(u1, v1, w0), pt(u1, v0, w0), pt(u1, v0, w1)], c: (fc && fc.right) || rgb },
          // Left (-U)
          { n: norm(-1, 0, 0), pts: [pt(u0, v1, w0), pt(u0, v1, w1), pt(u0, v0, w1), pt(u0, v0, w0)], c: (fc && fc.left) || rgb },
          // Top (-V -> +Y)
          { n: norm(0, -1, 0), pts: [pt(u0, v0, w1), pt(u1, v0, w1), pt(u1, v0, w0), pt(u0, v0, w0)], c: (fc && fc.top) || rgb },
          // Bottom (+V -> -Y)
          { n: norm(0, 1, 0), pts: [pt(u0, v1, w0), pt(u1, v1, w0), pt(u1, v1, w1), pt(u0, v1, w1)], c: (fc && fc.bottom) || rgb },
        ];
        const rec = o.recordPolys || null;
        for (let i = 0; i < 6; i++) {
          const p2 = drawQuad(cam, faces[i].pts, faces[i].n, faces[i].c, o);
          if (p2 && rec) rec.push(p2);
        }
      }
      function drawDoorCyl(cam, cu, cv, w0, w1, rad, sides, rgb, optsC) {
        const o = optsC || {};
        const outP = [];
        const inP = [];
        for (let i = 0; i < sides; i++) {
          const a = (i / sides) * TAU;
          const du = Math.cos(a) * rad;
          const dv = Math.sin(a) * rad;
          outP.push(pt(cu + du, cv + dv, w1));
          inP.push(pt(cu + du, cv + dv, w0));
        }
        for (let i = 0; i < sides; i++) {
          const j = (i + 1) % sides;
          const ma = ((i + 0.5) / sides) * TAU;
          drawQuad(cam, [inP[i], inP[j], outP[j], outP[i]], norm(Math.cos(ma), Math.sin(ma), 0), rgb, o);
        }
        drawQuad(cam, outP, norm(0, 0, 1), rgb, o);
        drawQuad(cam, inP.slice().reverse(), norm(0, 0, -1), rgb, o);
      }
      return { hx, hz, axU, axV, axW, pt, norm, drawDoorBox, drawDoorCyl };
    }

    /* ---------- Realistic 3D Models for All 17 VisualKind Shapes ---------- */
    function drawDevice3D(cam, dev, zShift, camInFront) {
      const x = dev.x_mm;
      const y = dev.y_mm;
      const z = plateOff + dev.z_mm + zShift;
      const w = dev.w_mm;
      const h = dev.h_mm;
      const d = dev.d_mm;
      const v = dev.visual || 'mcb';
      const poles = Math.max(1, dev.poles || 1);
      const isHover = st.hoveredDev && st.hoveredDev.tag === dev.tag;
      const isSel = st.selectedDev && st.selectedDev.tag === dev.tag;
      const isCol = !!(dev.collision || (!scene3d.depth_ok && dev.tag === scene3d.deepest_tag));

      // Thermal override color
      let thermalRgb = null;
      if (st.thermal) {
        const q = deviceHeatDensity(dev);
        const t = maxHeatDens > minHeatDens ? (q - minHeatDens) / (maxHeatDens - minHeatDens) : 0.3;
        thermalRgb = heatColorRgb(t);
      }
      function col(hex, blendThermal) {
        const base = hexToRgb(hex);
        if (!thermalRgb) return base;
        return mixRgb(base, thermalRgb, blendThermal !== undefined ? blendThermal : 0.86);
      }

      const hitPolys = [];
      const bOpts = { lineWidth: isSel ? 1.15 : 0.65, recordPolys: hitPolys };
      const frontNormal = [0, 0, 1];
      const seeFront = cam.eye[2] > (z + d - cabD * 0.5);

      // Helper for projecting front-face 2D artwork directly on zFront
      function frontRect(rx, ry, rw, rh, rz, rgb, o) {
        if (!seeFront) return;
        const x0 = rx - cabW * 0.5, x1 = x0 + rw;
        const y1 = cabH * 0.5 - ry, y0 = y1 - rh;
        const zw = rz - cabD * 0.5;
        drawQuad(cam, [[x0, y0, zw], [x1, y0, zw], [x1, y1, zw], [x0, y1, zw]], frontNormal, rgb, o || { lineWidth: 0.45 });
      }

      function drawFrontDetails() {
        if (!seeFront) return;
        const zf = z + d + 0.35;
        if (v === 'mcb' || v === 'rcd' || v === 'load_switch') {
          const pw = w / poles;
          const escH = h * 0.56;
          const escY = y + (h - escH) * 0.5;
          // Pole dividers & terminal screws
          for (let i = 0; i < poles; i++) {
            const px = x + i * pw;
            if (i > 0) {
              drawLine3D(cam, mmToW(px, escY, zf), mmToW(px, escY + escH, zf), 'rgba(71,85,105,0.65)', 0.8);
            }
            const scW = clamp(pw * 0.36, 3.2, 6.2);
            const scX = px + (pw - scW) * 0.5;
            frontRect(scX, y + 4.5, scW, 6.0, z + d * 0.64 + 0.3, hexToRgb('#64748b'), { lineWidth: 0.4, mat: { spec: 0.35, shine: 20 } });
            frontRect(scX, y + h - 10.5, scW, 6.0, z + d * 0.64 + 0.3, hexToRgb('#64748b'), { lineWidth: 0.4, mat: { spec: 0.35, shine: 20 } });
          }
          // ON indicator strip (emerald)
          const indW = clamp(w * 0.24, 5, 11);
          frontRect(x + (w - indW) * 0.5, y + h * 0.41, indW, 3.6, zf, [34, 197, 94], { unlit: true, lineWidth: 0.35 });
          // Blue TEST button on RCD
          if (v === 'rcd' && w >= 26) {
            drawBoxMM(cam, x + w - 12.5, y + h * 0.36, z + d, 9.5, 9.0, 5.0, col('#2563eb', 0.25), { lineWidth: 0.6 });
          }
        } else if (v === 'mccb') {
          // Molded cover details + trip dial
          frontRect(x + 7, y + 16, w - 14, h - 32, zf, col('#e2e8f0', 0.72), { lineWidth: 0.65 });
          const dialS = clamp(w * 0.14, 8, 13);
          frontRect(x + w * 0.18, y + h * 0.64, dialS, dialS, zf + 0.4, hexToRgb('#f8fafc'), { lineWidth: 0.55 });
          frontRect(x + w * 0.68, y + h * 0.66, 7.5, 7.5, zf + 0.4, [239, 68, 68], { unlit: true, lineWidth: 0.4 });
        } else if (v === 'spd') {
          const pw = w / poles;
          for (let i = 0; i < poles; i++) {
            const px = x + i * pw;
            frontRect(px + pw * 0.30, y + 17, pw * 0.40, 4.5, zf, [34, 197, 94], { unlit: true, lineWidth: 0.4 });
          }
        } else if (v === 'contactor') {
          frontRect(x + 4, y + 15, w - 8, h - 30, zf, col('#f8fafc', 0.78), { lineWidth: 0.55 });
          // 4 terminal rows top & bottom
          const cols = 4;
          const cw = (w - 8) / cols;
          for (let i = 0; i < cols; i++) {
            frontRect(x + 5 + i * cw, y + 4.5, cw - 3, 6.5, z + d * 0.78 + 0.3, hexToRgb('#64748b'), { lineWidth: 0.35, mat: { spec: 0.3, shine: 16 } });
            frontRect(x + 5 + i * cw, y + h - 11.0, cw - 3, 6.5, z + d * 0.78 + 0.3, hexToRgb('#64748b'), { lineWidth: 0.35, mat: { spec: 0.3, shine: 16 } });
          }
        } else if (v === 'meter') {
          const lcdH = clamp(h * 0.24, 22, 38);
          // Backlit LCD window
          frontRect(x + 12, y + 16, w - 24, lcdH, zf, [202, 244, 214], { unlit: true, strokeColor: '#1e293b', lineWidth: 0.9 });
          // Pulse red LED
          frontRect(x + w - 22, y + 20 + lcdH + 5, 5.5, 5.5, zf, [239, 68, 68], { unlit: true, lineWidth: 0.4 });
          // Screen-space LCD readout text if large enough
          const pLcd = cam.project(...mmToW(x + w * 0.5, y + 16 + lcdH * 0.54, zf + 0.5));
          const pL = cam.project(...mmToW(x + 14, y + 16 + lcdH * 0.54, zf + 0.5));
          const lcdPxW = Math.abs(pLcd[0] - pL[0]) * 2;
          if (lcdPxW > 34) {
            ctx.save();
            ctx.font = `700 ${clamp(lcdPxW * 0.14, 7, 11).toFixed(1)}px Consolas,monospace`;
            ctx.fillStyle = '#0f291e';
            ctx.textAlign = 'center';
            ctx.textBaseline = 'middle';
            ctx.fillText('00428.5', pLcd[0], pLcd[1]);
            ctx.restore();
          }
        } else if (v === 'psu_hdr' || v === 'psu_ndr') {
          // Dark terminal headers + Vadj + green DC OK LED
          frontRect(x + 3.5, y + 3, w - 7, 9, zf, hexToRgb('#1e293b'), { lineWidth: 0.45 });
          frontRect(x + 3.5, y + h - 14, w - 7, 11, zf, hexToRgb('#1e293b'), { lineWidth: 0.45 });
          // Ventilation slats
          const nSlats = v === 'psu_ndr' ? 6 : 4;
          for (let s = 0; s < nSlats; s++) {
            const sy = y + 16 + s * 6.5;
            if (sy < y + h - 34) {
              drawLine3D(cam, mmToW(x + 6, sy, zf), mmToW(x + w - 6, sy, zf), 'rgba(71,85,105,0.65)', 1.0);
            }
          }
          // Glowing DC OK LED & Vadj trimpot
          frontRect(x + w * 0.62, y + h - 27, 5, 5, zf, [34, 197, 94], { unlit: true, lineWidth: 0.35 });
          frontRect(x + w * 0.25, y + h - 28, 6.5, 6.5, zf, [248, 250, 252], { strokeColor: '#334155', lineWidth: 0.5 });
        } else if (v === 'plc_cpu') {
          // Top & bottom dark removable terminal blocks
          frontRect(x + 3.5, y + 3, w - 7, 13, zf, hexToRgb('#1e293b'), { lineWidth: 0.5 });
          frontRect(x + 3.5, y + h - 16, w - 7, 13, zf, hexToRgb('#1e293b'), { lineWidth: 0.5 });
          // Teal brand accent bar
          frontRect(x + 3.5, y + 17, w - 7, 4.5, zf, col('#0f766e', 0.35), { lineWidth: 0.35 });
          // Status LEDs (PWR, RUN, COM, ERR)
          const leds = [[34, 197, 94], [34, 197, 94], [245, 158, 11], [148, 163, 184]];
          for (let i = 0; i < leds.length; i++) {
            frontRect(x + 10 + i * 8, y + 25, 4.5, 4.5, zf, leds[i], { unlit: true, lineWidth: 0.3 });
          }
          // Dual Ethernet RJ45 jacks
          for (let j = 0; j < 2; j++) {
            const jx = x + 10 + j * 18;
            if (jx + 13 < x + w - 6) {
              frontRect(jx, y + h - 32, 13, 12, zf, [30, 41, 59], { strokeColor: '#94a3b8', lineWidth: 0.6 });
              frontRect(jx + 2, y + h - 31, 4, 2.5, zf + 0.2, [34, 197, 94], { unlit: true, stroke: false });
              frontRect(jx + 7, y + h - 31, 4, 2.5, zf + 0.2, [245, 158, 11], { unlit: true, stroke: false });
            }
          }
        } else if (v === 'plc_io') {
          frontRect(x + 2.5, y + 3, w - 5, 11, zf, col('#065f46', 0.35), { lineWidth: 0.45 });
          frontRect(x + 2.5, y + h - 14, w - 5, 11, zf, col('#065f46', 0.35), { lineWidth: 0.45 });
          // 8 channel LEDs
          const span = Math.max(28, h - 56);
          for (let i = 0; i < 8; i++) {
            const ly = y + 36 + i * (span / 8);
            const active = i < 5;
            frontRect(x + 5, ly, 5.5, 3.0, zf, active ? [34, 197, 94] : [148, 163, 184], { unlit: active, lineWidth: 0.3 });
          }
        } else if (v === 'vfd') {
          const kpW = clamp(w - 22, 40, 92);
          const kpH = clamp(h * 0.33, 46, 76);
          const kpX = x + (w - kpW) * 0.5;
          const kpY = y + 22;
          const kpZ = z + d + 6.3;
          // Dark OLED 7-seg window + glowing red 50.0 Hz
          frontRect(kpX + 5, kpY + 5, kpW - 10, 18, kpZ, [12, 16, 26], { unlit: true, strokeColor: '#475569', lineWidth: 0.6 });
          const pDisp = cam.project(...mmToW(kpX + kpW * 0.5, kpY + 14.5, kpZ + 0.5));
          const pDL = cam.project(...mmToW(kpX + 6, kpY + 14.5, kpZ + 0.5));
          const dispPx = Math.abs(pDisp[0] - pDL[0]) * 2;
          if (dispPx > 26) {
            ctx.save();
            ctx.font = `700 ${clamp(dispPx * 0.19, 7, 11.5).toFixed(1)}px Consolas,monospace`;
            ctx.fillStyle = '#ff4d4f';
            ctx.textAlign = 'center';
            ctx.textBaseline = 'middle';
            ctx.fillText('50.0 Hz', pDisp[0], pDisp[1]);
            ctx.restore();
          }
          // Green RUN, Red STOP, silver speed pot
          frontRect(kpX + 7, kpY + kpH - 18, 11, 10, kpZ, [34, 197, 94], { unlit: true, lineWidth: 0.45 });
          frontRect(kpX + kpW - 18, kpY + kpH - 18, 11, 10, kpZ, [239, 68, 68], { unlit: true, lineWidth: 0.45 });
          frontRect(kpX + kpW * 0.5 - 5.5, kpY + kpH - 18, 11, 10, kpZ, [203, 213, 225], { strokeColor: '#0f172a', lineWidth: 0.5, mat: { spec: 0.4, shine: 24 } });
          // Lower terminal cover
          frontRect(x + 8, y + h - 42, w - 16, 26, zf, col('#cbd5e1', 0.72), { lineWidth: 0.55 });
        } else if (v === 'eth_switch') {
          frontRect(x + 2, y + 3, w - 4, 9, zf, [14, 165, 233], { unlit: false, lineWidth: 0.4 });
          const cols = w >= 36 ? 2 : 1;
          const gx0 = x + w * 0.5 - cols * 6.8;
          for (let r = 0; r < 4; r++) {
            for (let c = 0; c < cols; c++) {
              const rx = gx0 + c * 13.8;
              const ry = y + 24 + r * 14.5;
              if (ry + 10 < y + h - 8) {
                frontRect(rx, ry, 10.5, 10, zf, [15, 23, 42], { strokeColor: '#94a3b8', lineWidth: 0.55 });
                frontRect(rx + 2, ry + 1, 3.5, 2.2, zf + 0.2, [34, 197, 94], { unlit: true, stroke: false });
                frontRect(rx + 6, ry + 1, 3.0, 2.2, zf + 0.2, [245, 158, 11], { unlit: true, stroke: false });
              }
            }
          }
        } else if (v === 'exi_barrier') {
          // Bright Exi blue upper terminal block + green PWR LED
          frontRect(x + 0.6, y + 1, w - 1.2, 24, zf, [56, 189, 248], { strokeColor: '#0284c7', lineWidth: 0.5 });
          frontRect(x + w * 0.3, y + 30, Math.max(3.5, w * 0.4), 4.5, zf, [34, 197, 94], { unlit: true, stroke: false });
          frontRect(x + 0.6, y + h - 19, w - 1.2, 18, zf, hexToRgb('#cbd5e1'), { lineWidth: 0.4 });
        } else if (v === 'relay_plug') {
          // Orange test lever on front + green coil LED
          frontRect(x + w * 0.3, y + 18, Math.max(4, w * 0.4), 4, zf, [34, 197, 94], { unlit: true, stroke: false });
          if (w >= 20) {
            drawBoxMM(cam, x + w * 0.5 - 4.5, y + h * 0.52, z + d, 9, 8.5, 4.5, [249, 115, 22], { lineWidth: 0.5 });
          }
        } else if (v === 'relay_slim') {
          frontRect(x + 1.5, y + 14, Math.max(3, w - 3), h - 28, zf, col('#ffffff', 0.78), { lineWidth: 0.4 });
          frontRect(x + w * 0.35, y + 20, Math.max(3.2, w * 0.3), 4, zf + 0.2, [34, 197, 94], { unlit: true, stroke: false });
          if (w >= 28) {
            // Threshold dials (e.g. УЗМ-51М)
            frontRect(x + w * 0.18, y + h * 0.58, 7.5, 7.5, zf + 0.2, [241, 245, 249], { strokeColor: '#475569', lineWidth: 0.5 });
            frontRect(x + w * 0.58, y + h * 0.58, 7.5, 7.5, zf + 0.2, [241, 245, 249], { strokeColor: '#475569', lineWidth: 0.5 });
          }
        } else if (v === 'ssr') {
          frontRect(x + 6, y + 14, w - 12, h - 28, zf, col('#fff1f2', 0.75), { strokeColor: '#be123c', lineWidth: 0.65 });
          frontRect(x + w * 0.5 - 3, y + h * 0.44, 6, 6, zf + 0.2, [239, 68, 68], { unlit: true, stroke: false });
        }
      }

      /* Build multi-part 3D sub-boxes strictly ordered back-to-front along Z */
      const parts = [];
      if (v === 'mcb' || v === 'rcd' || v === 'load_switch') {
        const baseD = d * 0.64;
        const escH = h * 0.56;
        const escY = y + (h - escH) * 0.5;
        const togHex = v === 'load_switch' ? '#dc2626' : v === 'rcd' ? '#ea580c' : '#1e293b';
        const togW = (v === 'rcd' && poles >= 2) ? Math.max(11, w * 0.46) : Math.max(8, w - 5);
        const togX = (v === 'rcd' && poles >= 2) ? x + 2.5 : x + (w - togW) * 0.5;
        parts.push(() => drawBoxMM(cam, x, y, z, w, h, baseD, col('#e9eef5'), bOpts));
        parts.push(() => drawBoxMM(cam, x + 0.4, escY, z + baseD, w - 0.8, escH, d - baseD, col('#f8fafc'), bOpts));
        parts.push(() => drawBoxMM(cam, togX, y + h * 0.49, z + d, togW, 8.5, 11.5, col(togHex, 0.25), { lineWidth: 0.65 }));
      } else if (v === 'mccb') {
        const lugP = Math.max(3, poles);
        const pw = (w - 10) / lugP;
        const hw = clamp(w * 0.34, 22, 44);
        // Copper bus lugs top & bottom (metallic specular!)
        parts.push(() => {
          for (let i = 0; i < lugP; i++) {
            const lx = x + 5 + i * pw + pw * 0.20;
            const lw = pw * 0.60;
            drawBoxMM(cam, lx, y - 4, z + 12, lw, 14, 14, col('#c87636', 0.2), { mat: { spec: 0.55, shine: 32 }, lineWidth: 0.55 });
            drawBoxMM(cam, lx, y + h - 10, z + 12, lw, 14, 14, col('#c87636', 0.2), { mat: { spec: 0.55, shine: 32 }, lineWidth: 0.55 });
          }
        });
        parts.push(() => drawBoxMM(cam, x, y + 6, z, w, h - 12, d * 0.86, col('#334155'), bOpts));
        parts.push(() => drawBoxMM(cam, x + 3, y + 12, z + d * 0.86, w - 6, h - 24, d * 0.14, col('#cbd5e1'), bOpts));
        // Operating handle cavity + red handle
        parts.push(() => drawBoxMM(cam, x + (w - hw) * 0.5, y + h * 0.34, z + d, hw, 24, 6, col('#1e293b', 0.3), { lineWidth: 0.6 }));
        parts.push(() => drawBoxMM(cam, x + (w - hw * 0.72) * 0.5, y + h * 0.39, z + d + 6, hw * 0.72, 10, 14, col('#dc2626', 0.2), { lineWidth: 0.65 }));
      } else if (v === 'vfd') {
        const hsD = d * 0.36;
        const nFins = clamp(Math.floor((w - 10) / 14), 5, 11);
        const finStep = (w - 10) / Math.max(1, nFins - 1);
        const kpW = clamp(w - 22, 40, 92);
        const kpH = clamp(h * 0.33, 46, 76);
        const kpX = x + (w - kpW) * 0.5;
        const kpY = y + 22;
        // Extruded dark aluminum heatsink + vertical cooling fins
        parts.push(() => {
          drawBoxMM(cam, x + 2, y, z, w - 4, h, hsD * 0.55, col('#1e293b', 0.7), { mat: { spec: 0.35, shine: 20 }, lineWidth: 0.6, recordPolys: hitPolys });
          for (let fi = 0; fi < nFins; fi++) {
            const fx = x + 4 + fi * finStep;
            drawBoxMM(cam, fx, y + 1, z + hsD * 0.52, 3.2, h - 2, hsD * 0.48, col('#334155', 0.7), { mat: { spec: 0.42, shine: 26 }, lineWidth: 0.4 });
          }
        });
        // Main VFD front housing
        parts.push(() => drawBoxMM(cam, x, y + 10, z + hsD, w, h - 20, d - hsD, col('#e9eef5'), {
          ...bOpts,
          faceColors: thermalRgb ? null : { left: col('#334155'), right: col('#334155'), top: col('#475569'), bottom: col('#475569') },
        }));
        // Protruding 3D operator keypad bezel
        parts.push(() => drawBoxMM(cam, kpX, kpY, z + d, kpW, kpH, 6, col('#1e293b', 0.3), { lineWidth: 0.65 }));
      } else if (v === 'spd') {
        const pw = w / poles;
        parts.push(() => drawBoxMM(cam, x, y, z, w, h, d * 0.55, col('#fef08a'), bOpts));
        parts.push(() => {
          for (let i = 0; i < poles; i++) {
            drawBoxMM(cam, x + i * pw + 1.2, y + 12, z + d * 0.55, pw - 2.4, h - 24, d * 0.45, col('#fefce8'), bOpts);
          }
        });
      } else if (v === 'contactor') {
        parts.push(() => drawBoxMM(cam, x, y, z, w, h, d * 0.78, col('#475569'), bOpts));
        parts.push(() => drawBoxMM(cam, x + 2.5, y + 13, z + d * 0.78, w - 5, h - 26, d * 0.22, col('#e2e8f0'), bOpts));
        parts.push(() => drawBoxMM(cam, x + w * 0.24, y + h * 0.42, z + d, w * 0.52, 14, 5, col('#2563eb', 0.35), { lineWidth: 0.55 }));
      } else if (v === 'meter') {
        parts.push(() => drawBoxMM(cam, x, y, z, w, h, d * 0.78, col('#e2e8f0'), bOpts));
        parts.push(() => drawBoxMM(cam, x + 5, y + 6, z + d * 0.78, w - 10, h - 32, d * 0.22, col('#f1f5f9'), bOpts));
        parts.push(() => drawBoxMM(cam, x + 7, y + h - 25, z + d * 0.76, w - 14, 21, d * 0.28, col('#94a3b8'), { alpha: 0.88, lineWidth: 0.6 }));
      } else if (v === 'psu_ndr') {
        parts.push(() => drawBoxMM(cam, x, y, z, w, h, d, col('#cbd5e1'), { ...bOpts, mat: { spec: 0.42, shine: 28 } }));
      } else if (v === 'psu_hdr') {
        parts.push(() => drawBoxMM(cam, x, y, z, w, h, d * 0.62, col('#e2e8f0'), bOpts));
        parts.push(() => drawBoxMM(cam, x + 1, y + 12, z + d * 0.62, w - 2, h - 24, d * 0.38, col('#f8fafc'), bOpts));
      } else if (v === 'plc_cpu') {
        parts.push(() => drawBoxMM(cam, x, y, z, w, h, d * 0.86, col('#cbd5e1'), bOpts));
        parts.push(() => drawBoxMM(cam, x + 1.5, y + 2, z + d * 0.86, w - 3, h - 4, d * 0.14, col('#e2f2ee'), bOpts));
      } else if (v === 'plc_io') {
        parts.push(() => drawBoxMM(cam, x, y, z, w, h, d, col('#d9f5ea'), bOpts));
      } else if (v === 'eth_switch') {
        parts.push(() => drawBoxMM(cam, x, y, z, w, h, d, col('#334155'), { ...bOpts, mat: { spec: 0.32, shine: 22 } }));
      } else if (v === 'exi_barrier') {
        parts.push(() => drawBoxMM(cam, x, y, z, w, h, d, col('#f1f5f9'), {
          ...bOpts,
          faceColors: thermalRgb ? null : { top: col('#0ea5e9', 0.3) },
        }));
      } else if (v === 'relay_plug') {
        parts.push(() => drawBoxMM(cam, x, y, z, w, h, d * 0.52, col('#64748b'), bOpts));
        parts.push(() => drawBoxMM(cam, x + 1.5, y + 10, z + d * 0.52, w - 3, h - 20, d * 0.48, col('#e9d5ff'), { ...bOpts, alpha: 0.90, mat: { spec: 0.45, shine: 32 } }));
      } else if (v === 'ssr') {
        parts.push(() => drawBoxMM(cam, x, y, z, w, h, d * 0.55, col('#94a3b8'), { ...bOpts, mat: { spec: 0.48, shine: 28 } }));
        parts.push(() => drawBoxMM(cam, x + 5, y + 11, z + d * 0.55, w - 10, h - 22, d * 0.45, col('#ffe4e6'), bOpts));
      } else {
        parts.push(() => drawBoxMM(cam, x, y, z, w, h, d, col('#f3e8ff'), bOpts));
      }

      // Draw sub-parts in camera-correct Z order
      if (camInFront) {
        for (let i = 0; i < parts.length; i++) parts[i]();
        drawFrontDetails();
      } else {
        for (let i = parts.length - 1; i >= 0; i--) parts[i]();
      }

      // Selection / Hover luminous wireframe halo
      if (isSel || isHover) {
        const haloCol = isSel ? '#2563eb' : '#38bdf8';
        drawBoxMM(cam, x - 1.5, y - 1.5, z - 1, w + 3, h + 3, d + 2.5, hexToRgb(haloCol), {
          alpha: isSel ? 0.10 : 0.06,
          strokeColor: haloCol,
          lineWidth: isSel ? 2.1 : 1.5,
          unlit: true,
        });
      }

      // Live pulsing red depth collision volume!
      if (isCol) {
        const pulse = 0.5 + 0.5 * Math.sin(st.pulsePhase * 4.5);
        const colAlpha = 0.16 + 0.16 * pulse;
        const colStrk = `rgba(239, 68, 68, ${(0.65 + 0.35 * pulse).toFixed(2)})`;
        drawBoxMM(cam, x - 3, y - 3, z + d * 0.55, w + 6, h + 6, d * 0.45 + 14, [239, 68, 68], {
          alpha: colAlpha,
          strokeColor: colStrk,
          lineWidth: 2.0,
          unlit: true,
        });
      }

      // Crisp screen-space Russian tag callout on device front face
      if (seeFront) {
        const lblY = v === 'vfd' ? y + h - 28 : v === 'meter' ? y + h * 0.54 : v === 'mccb' ? y + h - 24 : y + 16;
        const pC = cam.project(...mmToW(x + w * 0.5, lblY, z + d + (v === 'vfd' ? 6.6 : 1.0)));
        const pL = cam.project(...mmToW(x, lblY, z + d + 1.0));
        const pR = cam.project(...mmToW(x + w, lblY, z + d + 1.0));
        const pxW = Math.hypot(pR[0] - pL[0], pR[1] - pL[1]);
        if (pxW >= 16) {
          const fs = clamp(pxW * 0.22, 7.5, 11.0);
          ctx.save();
          ctx.font = `700 ${fs.toFixed(1)}px "Segoe UI",system-ui,sans-serif`;
          const showWatt = st.thermal && (dev.heat_w >= 8 || isSel || isHover || pxW >= 54);
          const txt = showWatt ? `${dev.tag} · ${Math.round(dev.heat_w)}Вт` : dev.tag;
          const tw = ctx.measureText(txt).width;
          if (tw <= pxW + 10 || isSel || isHover || (st.thermal && dev.heat_w >= 14)) {
            const padX = 3.2;
            const bh = fs + 3.6;
            ctx.fillStyle = isCol
              ? 'rgba(220,38,38,0.94)'
              : st.thermal
                ? 'rgba(15,23,42,0.84)'
                : isSel
                  ? 'rgba(29,78,216,0.92)'
                  : 'rgba(255,255,255,0.88)';
            ctx.beginPath();
            ctx.roundRect ? ctx.roundRect(pC[0] - tw * 0.5 - padX, pC[1] - bh * 0.5, tw + padX * 2, bh, 3) : ctx.rect(pC[0] - tw * 0.5 - padX, pC[1] - bh * 0.5, tw + padX * 2, bh);
            ctx.fill();
            ctx.fillStyle = (isCol || st.thermal || isSel) ? '#ffffff' : '#0f172a';
            ctx.textAlign = 'center';
            ctx.textBaseline = 'middle';
            ctx.fillText(txt, pC[0], pC[1] + 0.5);
          }
          ctx.restore();
        }
      }

      if (hitPolys.length) {
        st.hitTargets.push({ dev, polys: hitPolys });
      }
    }

    /* ---------- Draw Cooling & Arc Clearance 3D Volumes (VFD 100mm & MCCB Arc Chutes) ---------- */
    function drawClearanceOverlay(cam, zShift) {
      for (let i = 0; i < devices.length; i++) {
        const dev = devices[i];
        const isVfd = dev.visual === 'vfd';
        const isMccb = dev.visual === 'mccb';
        if (!isVfd && !isMccb) continue;

        const z = plateOff + dev.z_mm + zShift;
        const zoneCol = isMccb ? [239, 68, 68] : isVfd ? [139, 92, 246] : [14, 165, 233];
        const strk = isMccb ? 'rgba(220,38,38,0.78)' : isVfd ? 'rgba(124,58,237,0.78)' : 'rgba(2,132,199,0.68)';
        const topH = Math.min(dev.top_clear_mm || 0, 100);

        if (topH >= 20) {
          drawBoxMM(cam, dev.x_mm, dev.y_mm - topH, z, dev.w_mm, topH, dev.d_mm, zoneCol, {
            alpha: 0.14,
            strokeColor: strk,
            lineWidth: 1.0,
            dash: [5, 3],
            unlit: true,
          });
          // 3D upward airflow / arc vector arrow inside clearance volume
          const cx = dev.x_mm + dev.w_mm * 0.5;
          const cz = z + dev.d_mm * 0.55;
          const p0 = cam.project(...mmToW(cx, dev.y_mm - 6, cz));
          const p1 = cam.project(...mmToW(cx, dev.y_mm - topH + 8, cz));
          ctx.save();
          ctx.strokeStyle = strk;
          ctx.lineWidth = 1.8;
          ctx.beginPath();
          ctx.moveTo(p0[0], p0[1]);
          ctx.lineTo(p1[0], p1[1]);
          ctx.stroke();
          // Arrowhead
          const ang = Math.atan2(p1[1] - p0[1], p1[0] - p0[0]);
          ctx.fillStyle = strk;
          ctx.beginPath();
          ctx.moveTo(p1[0], p1[1]);
          ctx.lineTo(p1[0] - Math.cos(ang - 0.45) * 7, p1[1] - Math.sin(ang - 0.45) * 7);
          ctx.lineTo(p1[0] - Math.cos(ang + 0.45) * 7, p1[1] - Math.sin(ang + 0.45) * 7);
          ctx.closePath();
          ctx.fill();
          // Label
          const pm = cam.project(...mmToW(cx, dev.y_mm - topH * 0.5, z + dev.d_mm + 2));
          ctx.font = '700 10px "Segoe UI",system-ui,sans-serif';
          ctx.fillStyle = isMccb ? '#dc2626' : '#6d28d9';
          if (st.dark) ctx.fillStyle = isMccb ? '#fca5a5' : '#c4b5fd';
          ctx.textAlign = 'center';
          ctx.fillText(isMccb ? `↑ дуга ${Math.round(dev.top_clear_mm)} мм` : `↑ охл. ${Math.round(dev.top_clear_mm)} мм`, pm[0], pm[1]);
          ctx.restore();
        }

        if (isVfd && (dev.bot_clear_mm || 0) >= 30) {
          const botH = Math.min(dev.bot_clear_mm, 100);
          drawBoxMM(cam, dev.x_mm, dev.y_mm + dev.h_mm, z, dev.w_mm, botH, dev.d_mm, [14, 165, 233], {
            alpha: 0.13,
            strokeColor: 'rgba(2,132,199,0.75)',
            lineWidth: 1.0,
            dash: [5, 3],
            unlit: true,
          });
          const cx = dev.x_mm + dev.w_mm * 0.5;
          const cz = z + dev.d_mm * 0.55;
          const p0 = cam.project(...mmToW(cx, dev.y_mm + dev.h_mm + botH - 6, cz));
          const p1 = cam.project(...mmToW(cx, dev.y_mm + dev.h_mm + 8, cz));
          ctx.save();
          ctx.strokeStyle = 'rgba(2,132,199,0.82)';
          ctx.lineWidth = 1.8;
          ctx.beginPath();
          ctx.moveTo(p0[0], p0[1]);
          ctx.lineTo(p1[0], p1[1]);
          ctx.stroke();
          const ang = Math.atan2(p1[1] - p0[1], p1[0] - p0[0]);
          ctx.fillStyle = 'rgba(2,132,199,0.85)';
          ctx.beginPath();
          ctx.moveTo(p1[0], p1[1]);
          ctx.lineTo(p1[0] - Math.cos(ang - 0.45) * 7, p1[1] - Math.sin(ang - 0.45) * 7);
          ctx.lineTo(p1[0] - Math.cos(ang + 0.45) * 7, p1[1] - Math.sin(ang + 0.45) * 7);
          ctx.closePath();
          ctx.fill();
          const pm = cam.project(...mmToW(cx, dev.y_mm + dev.h_mm + botH * 0.55, z + dev.d_mm + 2));
          ctx.font = '700 10px "Segoe UI",system-ui,sans-serif';
          ctx.fillStyle = st.dark ? '#7dd3fc' : '#0369a1';
          ctx.textAlign = 'center';
          ctx.fillText(`↑ приток ${Math.round(dev.bot_clear_mm)} мм`, pm[0], pm[1]);
          ctx.restore();
        }
      }
    }

    /* ---------- Draw Perforated Ducts, DIN Rails & Terminals ---------- */
    function drawDuct3D(cam, d, zShift) {
      const z = plateOff + zShift;
      drawBoxMM(cam, d.x_mm, d.y_mm, z, d.w_mm, d.h_mm, d.d_mm, hexToRgb('#94a3b8'), {
        faceColors: {
          front: hexToRgb('#cbd5e1'),
          left: hexToRgb('#94a3b8'),
          right: hexToRgb('#94a3b8'),
          top: hexToRgb('#b8c4d4'),
          bottom: hexToRgb('#7d8ba0'),
        },
        lineWidth: 0.6,
      });
      // Comb perforation slots along side walls
      const isVert = d.kind === 'left' || d.kind === 'right';
      const slotCol = 'rgba(51,65,85,0.52)';
      if (isVert) {
        const sx = d.kind === 'left' ? d.x_mm + d.w_mm : d.x_mm;
        const step = Math.max(16, d.h_mm / 36);
        for (let sy = d.y_mm + 12; sy < d.y_mm + d.h_mm - 10; sy += step) {
          drawLine3D(cam, mmToW(sx, sy, z + 8), mmToW(sx, sy, z + d.d_mm - 6), slotCol, 0.85);
        }
      } else {
        const step = Math.max(16, d.w_mm / 30);
        for (let sx = d.x_mm + 10; sx < d.x_mm + d.w_mm - 10; sx += step) {
          drawLine3D(cam, mmToW(sx, d.y_mm, z + 8), mmToW(sx, d.y_mm, z + d.d_mm - 6), slotCol, 0.75);
          drawLine3D(cam, mmToW(sx, d.y_mm + d.h_mm, z + 8), mmToW(sx, d.y_mm + d.h_mm, z + d.d_mm - 6), slotCol, 0.75);
        }
      }
    }

    function drawRail3D(cam, r, zShift) {
      const z = plateOff + zShift;
      // Top-hat DIN TH35-15 steel rail (back flange + stepped front lip)
      drawBoxMM(cam, r.x_mm, r.y_mm - 17.5, z, r.w_mm, 35.0, 3.0, hexToRgb('#94a3b8'), { mat: { spec: 0.5, shine: 32 }, lineWidth: 0.5 });
      drawBoxMM(cam, r.x_mm, r.y_mm - 11.5, z + 3.0, r.w_mm, 23.0, 12.0, hexToRgb('#cbd5e1'), { mat: { spec: 0.55, shine: 36 }, lineWidth: 0.55 });
    }

    function drawTerminals3D(cam, t, zShift) {
      if (!t) return;
      const z = plateOff + zShift;
      // Bottom DIN rail under XT1
      drawBoxMM(cam, t.x_mm, t.y_mm - 1.5, z, t.w_mm, 35.0, 12.0, hexToRgb('#94a3b8'), { mat: { spec: 0.45, shine: 28 }, lineWidth: 0.5 });
      // Grouped terminal slices (beige feed-through, blue N, yellow-green PE)
      const slices = Math.min(t.count, 26);
      const sw = (t.w_mm - 12) / Math.max(1, slices);
      // Left & right end clamps
      drawBoxMM(cam, t.x_mm + 1, t.y_mm + 1, z + 12, 5, 30, 36, hexToRgb('#475569'), { lineWidth: 0.5 });
      for (let i = 0; i < slices; i++) {
        const tx = t.x_mm + 6 + i * sw;
        const c = i >= slices - 2 ? '#86efac' : i >= slices - 4 ? '#93c5fd' : '#f1f5f9';
        drawBoxMM(cam, tx, t.y_mm + 2, z + 12, Math.max(3, sw - 0.8), 28, 38, hexToRgb(c), { lineWidth: 0.4 });
      }
      drawBoxMM(cam, t.x_mm + t.w_mm - 6, t.y_mm + 1, z + 12, 5, 30, 36, hexToRgb('#475569'), { lineWidth: 0.5 });

      // Blue N busbar + Green PE busbar
      drawBoxMM(cam, t.n_bus_x, t.n_bus_y, z + 6, t.n_bus_w, t.n_bus_h, 24, hexToRgb('#2563eb'), { mat: { spec: 0.35, shine: 20 }, lineWidth: 0.6 });
      drawBoxMM(cam, t.pe_bus_x, t.pe_bus_y, z + 6, t.pe_bus_w, t.pe_bus_h, 24, hexToRgb('#16a34a'), { mat: { spec: 0.35, shine: 20 }, lineWidth: 0.6 });
    }

    /* ---------- Draw Hinged 3D Door + Door Equipment (HMI, Buttons, Fan, Grille) ---------- */
    function drawDoor3D(cam, zDoorShift, glassDoor) {
      const ang = st.doorDeg * DEG;
      const dt = makeDoorTransform(ang, zDoorShift);
      const doorThick = 14;
      const doorOutW = 10;  // sits flush on front rim of enclosure (Rittal/Provento style)
      const doorInW = doorOutW - doorThick; // -4 mm inside rim
      const doorAlpha = glassDoor ? 0.16 : 1.0;
      const doorRgb = hexToRgb(st.dark ? '#b6c2d1' : '#d2dae4');
      const doorStroke = glassDoor ? 'rgba(59,130,246,0.55)' : undefined;

      // Determine which side of the door plane the camera is on
      const doorCenter = dt.pt(cabW * 0.5, cabH * 0.5, 0);
      const camSide = v3dot([cam.eye[0] - doorCenter[0], cam.eye[1] - doorCenter[1], cam.eye[2] - doorCenter[2]], dt.axW);
      const viewingOutside = camSide >= 0;

      function drawInnerEquip() {
        // Inner reinforcement frame + IP54 polyurethane gasket
        if (!glassDoor && !viewingOutside) {
          const g1 = dt.pt(14, 14, doorInW - 0.4);
          const g2 = dt.pt(cabW - 14, 14, doorInW - 0.4);
          const g3 = dt.pt(cabW - 14, cabH - 14, doorInW - 0.4);
          const g4 = dt.pt(14, cabH - 14, doorInW - 0.4);
          drawLine3D(cam, g1, g2, '#334155', 2.0);
          drawLine3D(cam, g2, g3, '#334155', 2.0);
          drawLine3D(cam, g3, g4, '#334155', 2.0);
          drawLine3D(cam, g4, g1, '#334155', 2.0);
        }
        // A4 schematic pocket inside lower-right door
        const pw = Math.min(190, cabW * 0.44);
        dt.drawDoorBox(cam, cabW - pw - 26, cabH - 142, doorInW - 18, cabW - 26, cabH - 32, doorInW, hexToRgb('#94a3b8'), {
          alpha: glassDoor ? 0.25 : 0.94,
          lineWidth: 0.65,
        });
        // Door cutout inward protrusions (HMI 44mm, fan 55mm, meter 52mm, buttons 35mm)
        for (let i = 0; i < doorCutouts.length; i++) {
          const c = doorCutouts[i];
          const inD = Number(c.inward_depth_mm) || 35;
          if (c.shape === 'circle') {
            dt.drawDoorBox(cam, c.cx_mm - 14, c.cy_mm - 14, doorInW - inD, c.cx_mm + 14, c.cy_mm + 14, doorInW, hexToRgb('#334155'), {
              alpha: glassDoor ? 0.35 : 0.96,
              lineWidth: 0.5,
            });
          } else {
            const cHex = c.kind === 'fan' ? '#1e293b' : c.kind === 'hmi' ? '#475569' : '#64748b';
            dt.drawDoorBox(cam, c.cx_mm - c.w_mm * 0.48, c.cy_mm - c.h_mm * 0.48, doorInW - inD, c.cx_mm + c.w_mm * 0.48, c.cy_mm + c.h_mm * 0.48, doorInW, hexToRgb(cHex), {
              alpha: glassDoor ? 0.30 : 0.96,
              mat: { spec: 0.3, shine: 20 },
              lineWidth: 0.6,
            });
            if (c.kind === 'fan') {
              // Fan circular impeller ring on inner side
              dt.drawDoorCyl(cam, c.cx_mm, c.cy_mm, doorInW - inD - 3, doorInW - inD, Math.min(c.w_mm, c.h_mm) * 0.38, 10, hexToRgb('#0ea5e9'), { alpha: glassDoor ? 0.35 : 0.9, lineWidth: 0.45 });
            }
          }
        }
      }

      function drawOuterEquip() {
        // Hinges on left edge (2 or 3 depending on height)
        const hingeYs = cabH >= 1200 ? [78, cabH * 0.5, cabH - 118] : [72, cabH - 112];
        for (let i = 0; i < hingeYs.length; i++) {
          dt.drawDoorBox(cam, -6, hingeYs[i], doorInW - 2, 12, hingeYs[i] + 40, doorOutW + 4, hexToRgb('#334155'), { mat: { spec: 0.4, shine: 24 }, lineWidth: 0.65 });
        }
        // Quarter-turn industrial handle lock on right edge
        const ly = cabH * 0.48;
        dt.drawDoorBox(cam, cabW - 38, ly - 30, doorOutW, cabW - 20, ly + 30, doorOutW + 10, hexToRgb('#1e293b'), { mat: { spec: 0.45, shine: 26 }, lineWidth: 0.65 });
        dt.drawDoorBox(cam, cabW - 33, ly - 10, doorOutW + 10, cabW - 25, ly + 22, doorOutW + 16, hexToRgb('#475569'), { mat: { spec: 0.5, shine: 30 }, lineWidth: 0.5 });

        // Door cutouts outer bezels, screens, illuminated buttons & IP54 fan louvers
        for (let i = 0; i < doorCutouts.length; i++) {
          const c = doorCutouts[i];
          const outD = Number(c.outer_depth_mm) || 12;
          if (c.shape === 'circle') {
            const rad = (c.w_mm || 22.5) * 0.58;
            // Chrome mounting collar
            dt.drawDoorCyl(cam, c.cx_mm, c.cy_mm, doorOutW, doorOutW + 5, rad + 2.5, 10, hexToRgb('#94a3b8'), { mat: { spec: 0.6, shine: 36 }, lineWidth: 0.45 });
            // Illuminated button / pilot lamp dome
            const capRgb = hexToRgb(c.stroke || '#15803d');
            dt.drawDoorCyl(cam, c.cx_mm, c.cy_mm, doorOutW + 5, doorOutW + outD, rad * 0.85, 10, capRgb, { mat: { emissive: 0.45, spec: 0.4, shine: 24 }, lineWidth: 0.45 });
          } else if (c.kind === 'hmi') {
            const x0 = c.cx_mm - c.w_mm * 0.5, y0 = c.cy_mm - c.h_mm * 0.5;
            dt.drawDoorBox(cam, x0 - 6, y0 - 6, doorOutW, x0 + c.w_mm + 6, y0 + c.h_mm + 6, doorOutW + outD, hexToRgb('#1e293b'), { mat: { spec: 0.35, shine: 24 }, lineWidth: 0.7 });
            // Glossy HMI screen with simulated SCADA mimic
            if (viewingOutside) {
              const sPts = [
                dt.pt(x0 + 4, y0 + c.h_mm - 4, doorOutW + outD + 0.5),
                dt.pt(x0 + c.w_mm - 4, y0 + c.h_mm - 4, doorOutW + outD + 0.5),
                dt.pt(x0 + c.w_mm - 4, y0 + 4, doorOutW + outD + 0.5),
                dt.pt(x0 + 4, y0 + 4, doorOutW + outD + 0.5),
              ];
              drawQuad(cam, sPts, dt.axW, [15, 39, 76], { unlit: true, strokeColor: '#38bdf8', lineWidth: 0.8 });
              // SCADA bar indicators inside screen
              for (let b = 0; b < 4; b++) {
                const bx = x0 + 16 + b * ((c.w_mm - 36) / 4);
                const bh = c.h_mm * (0.25 + ((b * 17) % 5) * 0.09);
                const by = y0 + c.h_mm - 16;
                drawQuad(cam, [
                  dt.pt(bx, by, doorOutW + outD + 0.9),
                  dt.pt(bx + 14, by, doorOutW + outD + 0.9),
                  dt.pt(bx + 14, by - bh, doorOutW + outD + 0.9),
                  dt.pt(bx, by - bh, doorOutW + outD + 0.9),
                ], dt.axW, b === 2 ? [34, 197, 94] : [56, 189, 248], { unlit: true, stroke: false });
              }
            }
          } else if (c.kind === 'fan' || c.kind === 'grille') {
            const x0 = c.cx_mm - c.w_mm * 0.5, y0 = c.cy_mm - c.h_mm * 0.5;
            dt.drawDoorBox(cam, x0 - 4, y0 - 4, doorOutW, x0 + c.w_mm + 4, y0 + c.h_mm + 4, doorOutW + outD, hexToRgb('#cbd5e1'), { lineWidth: 0.65 });
            if (viewingOutside) {
              for (let s = 1; s <= 7; s++) {
                const ly = y0 + (c.h_mm * s) / 8;
                drawLine3D(cam, dt.pt(x0 + 6, ly, doorOutW + outD + 0.5), dt.pt(x0 + c.w_mm - 6, ly, doorOutW + outD + 0.5), '#475569', 1.4);
              }
            }
          } else {
            // Panel meter / remote keypad
            const x0 = c.cx_mm - c.w_mm * 0.5, y0 = c.cy_mm - c.h_mm * 0.5;
            dt.drawDoorBox(cam, x0 - 3, y0 - 3, doorOutW, x0 + c.w_mm + 3, y0 + c.h_mm + 3, doorOutW + outD, hexToRgb('#1e293b'), { lineWidth: 0.65 });
            if (viewingOutside) {
              drawQuad(cam, [
                dt.pt(x0 + 5, y0 + c.h_mm * 0.55, doorOutW + outD + 0.5),
                dt.pt(x0 + c.w_mm - 5, y0 + c.h_mm * 0.55, doorOutW + outD + 0.5),
                dt.pt(x0 + c.w_mm - 5, y0 + 7, doorOutW + outD + 0.5),
                dt.pt(x0 + 5, y0 + 7, doorOutW + outD + 0.5),
              ], dt.axW, [22, 32, 48], { unlit: true, strokeColor: '#f59e0b', lineWidth: 0.7 });
            }
          }
        }
      }

      const doorPolyRec = (!glassDoor && st.doorDeg < 22 && viewingOutside) ? [] : null;
      function drawLeaf() {
        dt.drawDoorBox(cam, 1, 1, doorInW, cabW - 1, cabH - 1, doorOutW, doorRgb, {
          alpha: doorAlpha,
          strokeColor: doorStroke,
          lineWidth: glassDoor ? 1.1 : 0.85,
          mat: { spec: 0.14, shine: 16 },
          recordPolys: doorPolyRec,
        });
      }

      if (viewingOutside) {
        drawInnerEquip();
        drawLeaf();
        drawOuterEquip();
      } else {
        drawOuterEquip();
        drawLeaf();
        drawInnerEquip();
      }

      if (doorPolyRec && doorPolyRec.length) {
        st.hitTargets.push({ dev: null, occluder: true, polys: doorPolyRec });
      }
    }

    /* ---------- 3D Outer Dimensions & Depth Clearance Callout ---------- */
    function drawDimensions3D(cam, zEncShift, zDoorShift) {
      const dimCol = st.dark ? '#93c5fd' : '#1d4ed8';
      const tickCol = st.dark ? 'rgba(147,197,253,0.48)' : 'rgba(29,78,216,0.45)';
      const bgPill = st.dark ? 'rgba(15,23,42,0.88)' : 'rgba(255,255,255,0.92)';

      function drawDimLine(a, b, extA, extB, label, color) {
        const c = color || dimCol;
        if (extA) drawLine3D(cam, extA, a, tickCol, 0.8, [3, 3]);
        if (extB) drawLine3D(cam, extB, b, tickCol, 0.8, [3, 3]);
        const [pa, pb] = drawLine3D(cam, a, b, c, 1.35);
        const ang = Math.atan2(pb[1] - pa[1], pb[0] - pa[0]);
        // End arrowheads
        ctx.save();
        ctx.fillStyle = c;
        for (const [pt, dir] of [[pa, ang], [pb, ang + Math.PI]]) {
          ctx.beginPath();
          ctx.moveTo(pt[0], pt[1]);
          ctx.lineTo(pt[0] + Math.cos(dir - 0.35) * 6.5, pt[1] + Math.sin(dir - 0.35) * 6.5);
          ctx.lineTo(pt[0] + Math.cos(dir + 0.35) * 6.5, pt[1] + Math.sin(dir + 0.35) * 6.5);
          ctx.closePath();
          ctx.fill();
        }
        const mx = (pa[0] + pb[0]) * 0.5;
        const my = (pa[1] + pb[1]) * 0.5;
        ctx.font = '700 11px "Cascadia Mono",Consolas,monospace';
        const tw = ctx.measureText(label).width;
        ctx.fillStyle = bgPill;
        ctx.strokeStyle = c;
        ctx.lineWidth = 0.9;
        ctx.beginPath();
        if (ctx.roundRect) ctx.roundRect(mx - tw * 0.5 - 5, my - 9, tw + 10, 18, 4);
        else ctx.rect(mx - tw * 0.5 - 5, my - 9, tw + 10, 18);
        ctx.fill();
        ctx.stroke();
        ctx.fillStyle = c;
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillText(label, mx, my + 0.5);
        ctx.restore();
      }

      const off = 46;
      const zBack = -cabD * 0.5 + zEncShift;
      const zFront = cabD * 0.5 + zEncShift;
      const edgeOnSide = Math.abs(Math.sin(st.yaw)) > 0.82;
      // Width (top — hide when nearly edge-on in side depth view)
      if (!edgeOnSide) {
        drawDimLine(
          [-cabW * 0.5, cabH * 0.5 + off, zBack],
          [cabW * 0.5, cabH * 0.5 + off, zBack],
          [-cabW * 0.5, cabH * 0.5, zBack],
          [cabW * 0.5, cabH * 0.5, zBack],
          `Ш ${Math.round(cabW)} мм`
        );
      }
      // Height (right)
      drawDimLine(
        [cabW * 0.5 + off, -cabH * 0.5, zBack],
        [cabW * 0.5 + off, cabH * 0.5, zBack],
        [cabW * 0.5, -cabH * 0.5, zBack],
        [cabW * 0.5, cabH * 0.5, zBack],
        `В ${Math.round(cabH)} мм`
      );
      // Depth (bottom-right)
      drawDimLine(
        [cabW * 0.5 + off * 0.72, -cabH * 0.5, zBack],
        [cabW * 0.5 + off * 0.72, -cabH * 0.5, zFront],
        [cabW * 0.5, -cabH * 0.5, zBack],
        [cabW * 0.5, -cabH * 0.5, zFront],
        `Г ${Math.round(cabD)} мм`
      );

      // Depth clearance Δ callout positioned cleanly on upper-right side (never clips top edge!)
      const clr = scene3d.depth_clearance_mm;
      const clrCol = scene3d.depth_ok ? (st.dark ? '#34d399' : '#047857') : '#ef4444';
      const maxDevZ = zBack + plateOff + (scene3d.max_dev_depth_mm || 74);
      const doorInZ = cabD * 0.5 + zDoorShift - (scene3d.door_protrusion_mm || 32);
      const yCall = edgeOnSide ? cabH * 0.30 : cabH * 0.5 + 16;
      const xCall = edgeOnSide ? cabW * 0.5 + 22 : cabW * 0.5 + off * 0.72;
      drawDimLine(
        [xCall, yCall, Math.min(maxDevZ, zFront)],
        [xCall, yCall, Math.max(doorInZ, Math.min(maxDevZ, zFront) + 34)],
        null,
        null,
        `Δ = ${clr >= 0 ? '+' : ''}${clr} мм${scene3d.depth_ok ? ' OK' : ' !'}`,
        clrCol
      );
    }

    /* ---------- Floor Blueprint Grid & Soft Ambient Shadow ---------- */
    function drawStudioBackdrop(cam) {
      const w = st.width, h = st.height;
      const grad = ctx.createRadialGradient(w * 0.5, h * 0.42, 40, w * 0.5, h * 0.5, Math.max(w, h) * 0.75);
      if (st.dark) {
        grad.addColorStop(0, '#162032');
        grad.addColorStop(1, '#0a0f18');
      } else {
        grad.addColorStop(0, '#f8fafd');
        grad.addColorStop(1, '#e6ecf5');
      }
      ctx.fillStyle = grad;
      ctx.fillRect(0, 0, w, h);

      // Subtle architectural floor grid below cabinet (y = -cabH/2 - 22)
      const floorY = -cabH * 0.5 - 22;
      const span = Math.max(cabW, cabD) * 1.15;
      const step = Math.max(100, Math.round(span / 6 / 50) * 50);
      const gridCol = st.dark ? 'rgba(148,163,184,0.10)' : 'rgba(71,85,105,0.11)';
      for (let gx = -span; gx <= span + 1; gx += step) {
        drawLine3D(cam, [gx, floorY, -span], [gx, floorY, span], gridCol, 0.8);
      }
      for (let gz = -span; gz <= span + 1; gz += step) {
        drawLine3D(cam, [-span, floorY, gz], [span, floorY, gz], gridCol, 0.8);
      }

      // Soft contact shadow directly under enclosure footprint
      const pad = 28;
      const shPts = [
        cam.project(-cabW * 0.5 - pad, floorY + 1, -cabD * 0.5 - pad),
        cam.project(cabW * 0.5 + pad, floorY + 1, -cabD * 0.5 - pad),
        cam.project(cabW * 0.5 + pad, floorY + 1, cabD * 0.5 + pad),
        cam.project(-cabW * 0.5 - pad, floorY + 1, cabD * 0.5 + pad),
      ];
      ctx.save();
      ctx.beginPath();
      ctx.moveTo(shPts[0][0], shPts[0][1]);
      for (let i = 1; i < 4; i++) ctx.lineTo(shPts[i][0], shPts[i][1]);
      ctx.closePath();
      ctx.fillStyle = st.dark ? 'rgba(0,0,0,0.42)' : 'rgba(15,23,42,0.11)';
      ctx.fill();
      ctx.restore();
    }

    /* ---------- Main 3D Render Pipeline (Hierarchical Exact Layering) ---------- */
    function render() {
      if (st.destroyed) return;
      ctx.save();
      ctx.setTransform(st.dpr, 0, 0, st.dpr, 0, 0);
      st.hitTargets = [];

      const cam = computeCamera();
      drawStudioBackdrop(cam);

      // Exploded-view Z offsets (mm)
      const E = Math.max(260, cabD * 1.12) * st.explode;
      const zEnc = -0.30 * E;
      const zPlate = 0;
      const zRails = 0.34 * E;
      const zDevs = 0.78 * E;
      const zDoor = 1.35 * E;

      // In 'side' depth-control preset, automatically make the near right wall glass-cutaway!
      const sideCutaway = st.preset === 'side' && !st.xray;
      const wallThick = 8;
      const encRgb = hexToRgb(st.dark ? '#aebbc9' : '#cbd5e1');
      const encInRgb = hexToRgb(st.dark ? '#8d9cad' : '#b7c4d3');
      const xRayOpts = { alpha: 0.14, strokeColor: st.dark ? 'rgba(96,165,250,0.45)' : 'rgba(37,99,235,0.38)', lineWidth: 0.9, unlit: true };

      // Classify enclosure walls as BACK (behind interior relative to camera) vs FRONT (in front of interior)
      const ex = cam.eye[0], ey = cam.eye[1], ez = cam.eye[2];
      const backZ = -cabD * 0.5 + zEnc;
      const frontZ = cabD * 0.5 + zEnc;

      const walls = [
        {
          id: 'back',
          isFront: ez < backZ,
          draw: (o) => drawBoxW(cam, -cabW * 0.5, -cabH * 0.5, backZ, cabW * 0.5, cabH * 0.5, backZ + wallThick, encInRgb, o),
        },
        {
          id: 'left',
          isFront: ex < -cabW * 0.5,
          draw: (o) => drawBoxW(cam, -cabW * 0.5, -cabH * 0.5, backZ, -cabW * 0.5 + wallThick, cabH * 0.5, frontZ, encRgb, o),
        },
        {
          id: 'right',
          isFront: ex > cabW * 0.5,
          draw: (o) => drawBoxW(cam, cabW * 0.5 - wallThick, -cabH * 0.5, backZ, cabW * 0.5, cabH * 0.5, frontZ, encRgb, o),
        },
        {
          id: 'top',
          isFront: ey > cabH * 0.5,
          draw: (o) => drawBoxW(cam, -cabW * 0.5, cabH * 0.5 - wallThick, backZ, cabW * 0.5, cabH * 0.5, frontZ, encRgb, o),
        },
        {
          id: 'bottom',
          isFront: ey < -cabH * 0.5,
          draw: (o) => drawBoxW(cam, -cabW * 0.5, -cabH * 0.5, backZ, cabW * 0.5, -cabH * 0.5 + wallThick, frontZ, encRgb, o),
        },
      ];

      // Exploded-view dashed alignment rails connecting the 4 corners
      if (st.explode > 0.02) {
        const railCol = st.dark ? 'rgba(96,165,250,0.45)' : 'rgba(29,78,216,0.38)';
        for (const [cx, cy] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) {
          drawLine3D(
            cam,
            [cx * (cabW * 0.5 - 12), cy * (cabH * 0.5 - 12), backZ],
            [cx * (cabW * 0.5 - 12), cy * (cabH * 0.5 - 12), cabD * 0.5 + zDoor],
            railCol, 1.0, [5, 4]
          );
        }
      }

      // Check whether open door is BEHIND the cabinet (when orbiting behind/left)
      const doorAng = st.doorDeg * DEG;
      const doorMidX = -cabW * 0.5 + Math.cos(doorAng) * cabW * 0.5;
      const doorMidZ = cabD * 0.5 + zDoor + Math.sin(doorAng) * cabW * 0.5;
      const doorDist = Math.hypot(ex - doorMidX, ey, ez - doorMidZ);
      const cabDist = Math.hypot(ex, ey, ez);
      const doorBehindCabinet = (st.doorDeg > 25 && doorDist > cabDist + 40) || (ez < backZ - 20);

      if (doorBehindCabinet) {
        drawDoor3D(cam, zDoor, st.xray);
      }

      const camInFront = ez >= (plateOff - cabD * 0.5 + zPlate);
      const encBehindInterior = st.explode > 0.14 && camInFront;

      // PASS 1: Enclosure walls BEHIND the interior (or entire enclosure shell in exploded view!)
      for (let i = 0; i < walls.length; i++) {
        if (!walls[i].isFront) {
          walls[i].draw(st.xray ? xRayOpts : { lineWidth: 0.85, mat: { spec: 0.12, shine: 14 } });
        }
      }
      if (encBehindInterior) {
        for (let i = 0; i < walls.length; i++) {
          if (walls[i].isFront) {
            const useGlass = st.xray || (sideCutaway && walls[i].id === 'right');
            walls[i].draw(useGlass ? xRayOpts : { lineWidth: 0.9, mat: { spec: 0.14, shine: 16 } });
          }
        }
      }

      // Bottom cable glands (PG/M32, M20, PE M16) protruding under enclosure base
      function drawGlands() {
        const gYTop = -cabH * 0.5;
        for (let i = 0; i < glands.length; i++) {
          const g = glands[i];
          const gx = g.cx_mm - cabW * 0.5;
          const gz = g.cz_mm - cabD * 0.5 + zEnc;
          const rad = (g.dia_mm || 20) * 0.5;
          const colHex = g.kind === 'pe' ? '#16a34a' : g.kind === 'power' ? '#334155' : '#64748b';
          drawPrismY(cam, gx, gYTop - 11, gYTop, gz, rad * 0.92, 6, hexToRgb(colHex), { mat: { spec: 0.35, shine: 20 }, lineWidth: 0.55 });
          drawPrismY(cam, gx, gYTop - 22, gYTop - 11, gz, rad * 0.68, 6, hexToRgb('#475569'), { lineWidth: 0.5 });
        }
      }
      if (ey >= -cabH * 0.5 || encBehindInterior) drawGlands();

      // PASS 2: Interior Assembly (Galvanized Mounting Plate -> Thin DIN Rails -> Depth-Sorted Ducts + Terminals + Devices)
      function drawMountingPlate() {
        const plateRgb = hexToRgb(st.dark ? '#c7d2df' : '#dce4ee');
        drawBoxMM(cam, plateX, plateY, plateOff - 3 + zPlate, plateW, plateH, 3.0, plateRgb, {
          mat: { spec: 0.36, shine: 28 },
          lineWidth: 0.8,
        });
        // 4 corner hex mounting bolts
        if (camInFront) {
          for (const [bx, by] of [
            [plateX + 10, plateY + 10],
            [plateX + plateW - 10, plateY + 10],
            [plateX + 10, plateY + plateH - 10],
            [plateX + plateW - 10, plateY + plateH - 10],
          ]) {
            drawBoxMM(cam, bx - 4, by - 4, plateOff + zPlate, 8, 8, 4.5, hexToRgb('#64748b'), { mat: { spec: 0.5, shine: 32 }, lineWidth: 0.5 });
          }
        }
      }

      function drawDinRails() {
        for (let i = 0; i < rails.length; i++) drawRail3D(cam, rails[i], zRails);
      }

      function drawInteriorSorted() {
        // Unify ducts, terminals, and devices into a single back-to-front camera-depth sorted pass
        // (when exploded, ducts/terminals sit on zRails layer and devices on zDevs layer automatically!)
        const items = [];
        for (let i = 0; i < ducts.length; i++) {
          const d = ducts[i];
          const c = mmToW(d.x_mm + d.w_mm * 0.5, d.y_mm + d.h_mm * 0.5, plateOff + d.d_mm * 0.5 + zRails);
          const camZ = (c[0] - ex) * cam.fwd[0] + (c[1] - ey) * cam.fwd[1] + (c[2] - ez) * cam.fwd[2];
          items.push({ camZ, draw: () => drawDuct3D(cam, d, zRails) });
        }
        if (terminals) {
          const t = terminals;
          const c = mmToW(t.x_mm + t.w_mm * 0.5, t.y_mm + t.h_mm * 0.5, plateOff + t.d_mm * 0.5 + zRails);
          const camZ = (c[0] - ex) * cam.fwd[0] + (c[1] - ey) * cam.fwd[1] + (c[2] - ez) * cam.fwd[2];
          items.push({ camZ, draw: () => drawTerminals3D(cam, t, zRails) });
        }
        for (let i = 0; i < devices.length; i++) {
          const dev = devices[i];
          const c = mmToW(dev.x_mm + dev.w_mm * 0.5, dev.y_mm + dev.h_mm * 0.5, plateOff + dev.z_mm + dev.d_mm * 0.5 + zDevs);
          const camZ = (c[0] - ex) * cam.fwd[0] + (c[1] - ey) * cam.fwd[1] + (c[2] - ez) * cam.fwd[2];
          items.push({ camZ, draw: () => drawDevice3D(cam, dev, zDevs, camInFront) });
        }
        items.sort((a, b) => b.camZ - a.camZ);
        for (let i = 0; i < items.length; i++) items[i].draw();
      }

      if (camInFront) {
        drawMountingPlate();
        drawDinRails();
        drawInteriorSorted();
      } else {
        drawInteriorSorted();
        drawDinRails();
        drawMountingPlate();
      }

      // PASS 3: Translucent Clearance & Arc Overlays
      if (st.clearances) {
        drawClearanceOverlay(cam, zDevs);
      }

      // PASS 4: Enclosure walls IN FRONT of interior (solid in normal view, glass in X-Ray or side cutaway!)
      if (!encBehindInterior) {
        for (let i = 0; i < walls.length; i++) {
          const wl = walls[i];
          if (wl.isFront) {
            const useGlass = st.xray || (sideCutaway && wl.id === 'right');
            wl.draw(useGlass ? xRayOpts : { lineWidth: 0.9, mat: { spec: 0.14, shine: 16 } });
          }
        }
        if (ey < -cabH * 0.5) drawGlands();
      }

      // Front perimeter folded lip & IP54 gasket ring on cabinet opening
      if (!st.xray) {
        const fl = 10;
        const gCol = '#1e293b';
        drawLine3D(cam, [-cabW * 0.5 + fl, -cabH * 0.5 + fl, frontZ + 0.5], [cabW * 0.5 - fl, -cabH * 0.5 + fl, frontZ + 0.5], gCol, 1.5);
        drawLine3D(cam, [cabW * 0.5 - fl, -cabH * 0.5 + fl, frontZ + 0.5], [cabW * 0.5 - fl, cabH * 0.5 - fl, frontZ + 0.5], gCol, 1.5);
        drawLine3D(cam, [cabW * 0.5 - fl, cabH * 0.5 - fl, frontZ + 0.5], [-cabW * 0.5 + fl, cabH * 0.5 - fl, frontZ + 0.5], gCol, 1.5);
        drawLine3D(cam, [-cabW * 0.5 + fl, cabH * 0.5 - fl, frontZ + 0.5], [-cabW * 0.5 + fl, -cabH * 0.5 + fl, frontZ + 0.5], gCol, 1.5);
      }

      // PASS 5: Hinged Front Door (if in front of cabinet)
      if (!doorBehindCabinet) {
        drawDoor3D(cam, zDoor, st.xray || sideCutaway);
      }

      // PASS 6: 3D Outer Dimension Axes & Depth Clearance Callout
      if (st.dims) {
        drawDimensions3D(cam, zEnc, zDoor);
      }

      ctx.restore();
    }

    /* ---------- Animation Loop (60 FPS smooth damping, auto-parks when idle) ---------- */
    function startLoop() {
      if (st.rafId || st.destroyed) return;
      st.lastTs = performance.now();
      st.rafId = requestAnimationFrame(tick);
    }

    function tick(ts) {
      if (st.destroyed) return;
      st.rafId = 0;
      const dt = Math.min(0.05, Math.max(0.001, (ts - st.lastTs) / 1000));
      st.lastTs = ts;

      // Inertia decay after drag release
      if (!drag.active && (Math.abs(st.velYaw) > 0.0005 || Math.abs(st.velPitch) > 0.0005)) {
        st.tYaw += st.velYaw * dt * 60;
        st.tPitch = clamp(st.tPitch + st.velPitch * dt * 60, -1.42, 1.42);
        const decay = Math.exp(-8 * dt);
        st.velYaw *= decay;
        st.velPitch *= decay;
      }

      const k = 1 - Math.exp(-14 * dt);
      st.yaw = lerp(st.yaw, st.tYaw, k);
      st.pitch = lerp(st.pitch, st.tPitch, k);
      st.zoom = lerp(st.zoom, st.tZoom, k);
      st.panX = lerp(st.panX, st.tPanX, k);
      st.panY = lerp(st.panY, st.tPanY, k);
      st.doorDeg = lerp(st.doorDeg, st.tDoorDeg, k);
      st.explode = lerp(st.explode, st.tExplode, k);

      if (hasCollision) {
        st.pulsePhase += dt;
      }

      let moving =
        Math.abs(st.yaw - st.tYaw) > 0.0008 ||
        Math.abs(st.pitch - st.tPitch) > 0.0008 ||
        Math.abs(st.zoom - st.tZoom) > 0.0008 ||
        Math.abs(st.panX - st.tPanX) > 0.25 ||
        Math.abs(st.panY - st.tPanY) > 0.25 ||
        Math.abs(st.doorDeg - st.tDoorDeg) > 0.15 ||
        Math.abs(st.explode - st.tExplode) > 0.003 ||
        Math.abs(st.velYaw) > 0.0005 ||
        Math.abs(st.velPitch) > 0.0005;

      if (!moving) {
        st.yaw = st.tYaw;
        st.pitch = st.tPitch;
        st.zoom = st.tZoom;
        st.panX = st.tPanX;
        st.panY = st.tPanY;
        st.doorDeg = st.tDoorDeg;
        st.explode = st.tExplode;
      }

      render();

      if (moving || hasCollision) {
        st.rafId = requestAnimationFrame(tick);
      }
    }

    /* ---------- Picking, Hover HUD & Device Inspector ---------- */
    function pickDeviceAt(sx, sy) {
      for (let i = st.hitTargets.length - 1; i >= 0; i--) {
        const t = st.hitTargets[i];
        for (let p = 0; p < t.polys.length; p++) {
          if (pointInPoly(sx, sy, t.polys[p])) {
            return t.occluder ? null : t.dev;
          }
        }
      }
      return null;
    }

    function updateHoverHud() {
      if (!st.hoveredDev || !st.hoverVisible || drag.active) {
        hoverEl.hidden = true;
        return;
      }
      const d = st.hoveredDev;
      const isCol = !!(d.collision || (!scene3d.depth_ok && d.tag === scene3d.deepest_tag));
      const clrTxt = isCol
        ? `<span style="color:var(--err,#dc2626);font-weight:700">⚠ КОЛЛИЗИЯ (Δ=${d.clearance_mm} мм)</span>`
        : `<span style="color:var(--ok,#047857);font-weight:600">Δ = +${d.clearance_mm} мм OK</span>`;
      hoverEl.innerHTML = `
        <div style="font-weight:700;margin-bottom:2px">${escHtml(d.tag)} · <span style="opacity:.85">${escHtml(d.brand)} ${escHtml(d.sku)}</span></div>
        <div style="font-family:var(--font-mono,monospace);font-size:11px;opacity:.9">${d.w_mm}×${d.h_mm}×${d.d_mm} мм · ${d.heat_w} Вт</div>
        <div style="font-size:11px;margin-top:2px">${clrTxt}</div>
      `;
      hoverEl.hidden = false;
      const xPos = clamp(st.mouseX, 10, Math.max(10, st.width - 255));
      const yPos = clamp(st.mouseY, 36, Math.max(36, st.height - 46));
      hoverEl.style.left = `${xPos}px`;
      hoverEl.style.top = `${yPos}px`;
    }

    function renderInspector() {
      const d = st.selectedDev;
      if (!d) {
        inspEl.hidden = true;
        return;
      }
      const url = safeUrl(d.url);
      const isCol = !!(d.collision || (!scene3d.depth_ok && d.tag === scene3d.deepest_tag));
      const qDens = deviceHeatDensity(d);
      const ukBadge = d.uk === 'direct'
        ? '<span class="url-badge direct" title="Прямая карточка товара">прямая</span>'
        : d.uk === 'sku'
          ? '<span class="url-badge sku" title="Официальный поиск по артикулу">арт.</span>'
          : '';
      inspEl.innerHTML = `
        <div class="viewer3d-insp-head">
          <div class="viewer3d-insp-title">
            <span style="display:inline-block;padding:1px 6px;border-radius:4px;background:${isCol ? '#dc2626' : 'var(--accent,#1d4ed8)'};color:#fff;font-family:var(--font-mono,monospace);margin-right:5px">${escHtml(d.tag)}</span>
            ${escHtml(d.brand)} <span style="font-family:var(--font-mono,monospace)">${escHtml(d.sku)}</span> ${ukBadge}
          </div>
          <button type="button" class="viewer3d-btn" data-insp="close" aria-label="Закрыть инспектор" style="padding:2px 7px">×</button>
        </div>
        <div style="font-size:12px;color:var(--ink-2,#475569);line-height:1.35">${escHtml(d.name)}</div>
        <div class="viewer3d-insp-grid">
          <div><span>Габариты Ш×В×Г</span><strong>${d.w_mm}×${d.h_mm}×${d.d_mm} мм</strong></div>
          <div><span>Монтаж / Z</span><strong>${d.mount_type === 'plate' ? 'Панель' : 'DIN TH35'} (+${d.z_mm})</strong></div>
          <div><span>Тепловыделение</span><strong>${d.heat_w} Вт (${qDens.toFixed(2)})</strong></div>
          <div><span>Зазор до двери Δ</span><strong style="color:${isCol ? 'var(--err,#dc2626)' : 'var(--ok,#047857)'}">${d.clearance_mm >= 0 ? '+' : ''}${d.clearance_mm} мм ${isCol ? '⚠' : 'OK'}</strong></div>
          <div><span>Зазоры охл. ↑/↓</span><strong>${d.top_clear_mm} / ${d.bot_clear_mm} мм</strong></div>
          <div><span>Коорд. X / Y</span><strong>${Math.round(d.x_mm)} / ${Math.round(d.y_mm)} мм</strong></div>
        </div>
        <div style="font-size:11px;color:var(--ink-3,#64748b)">${escHtml(d.cad_ref || '')}</div>
        <div class="viewer3d-insp-acts">
          ${url
            ? `<a href="${escHtml(url)}" target="_blank" rel="noopener noreferrer" class="viewer3d-btn on" data-insp="open-url" style="text-decoration:none;justify-content:center">↗ Открыть на сайте</a>`
            : `<span style="font-size:11.5px;color:var(--ink-3,#64748b)">Ссылка отсутствует</span>`}
          <button type="button" class="viewer3d-btn" data-insp="focus" style="justify-content:center">Фокус</button>
        </div>
      `;
      inspEl.hidden = false;
    }

    inspEl.addEventListener('click', (e) => {
      const btn = e.target.closest('[data-insp]');
      if (!btn) return;
      const act = btn.getAttribute('data-insp');
      if (act === 'close') {
        st.selectedDev = null;
        renderInspector();
        if (typeof options.onSelectDevice === 'function') options.onSelectDevice(null);
        render();
      } else if (act === 'open-url') {
        if (typeof options.onOpenUrl === 'function' && st.selectedDev) {
          options.onOpenUrl(safeUrl(st.selectedDev.url), st.selectedDev);
        }
      } else if (act === 'focus' && st.selectedDev) {
        const d = st.selectedDev;
        const wc = mmToW(d.x_mm + d.w_mm * 0.5, d.y_mm + d.h_mm * 0.5, plateOff + d.z_mm + d.d_mm * 0.5);
        st.tPanX = wc[0] * 0.55;
        st.tPanY = wc[1] * 0.55;
        st.tZoom = Math.max(st.tZoom, 1.65);
        if (st.tDoorDeg < 60) setDoorAngle(95, false);
        startLoop();
      }
    });

    /* ---------- Toolbar Controls & Programmatic API ---------- */
    function syncToolbarUi() {
      toolbar.querySelectorAll('[data-preset]').forEach(b => {
        b.classList.toggle('on', b.getAttribute('data-preset') === st.preset);
      });
      toolbar.querySelectorAll('[data-ov]').forEach(b => {
        const k = b.getAttribute('data-ov');
        b.classList.toggle('on', !!st[k]);
      });
      const degInt = Math.round(st.tDoorDeg);
      if (doorSlider) doorSlider.value = String(degInt);
      if (doorDegEl) doorDegEl.textContent = `${degInt}°`;
      if (doorToggleBtn) {
        const open = degInt >= 15;
        doorToggleBtn.textContent = open ? 'Закрыть дверь' : 'Открыть дверь';
        doorToggleBtn.classList.toggle('on', open);
      }
      legendEl.hidden = !st.thermal;
    }

    function setPreset(name, immediate) {
      const p = PRESETS[name] || PRESETS.iso;
      st.preset = PRESETS[name] ? name : 'iso';
      st.tYaw = p.yaw;
      st.tPitch = p.pitch;
      st.tZoom = p.zoom;
      st.tPanX = p.panX;
      st.tPanY = p.panY;
      st.velYaw = 0;
      st.velPitch = 0;
      if (immediate) {
        st.yaw = st.tYaw;
        st.pitch = st.tPitch;
        st.zoom = st.tZoom;
        st.panX = st.tPanX;
        st.panY = st.tPanY;
      }
      syncToolbarUi();
      if (immediate) render();
      else startLoop();
    }

    function setDoorAngle(deg, immediate) {
      st.tDoorDeg = clamp(Number(deg) || 0, 0, 115);
      if (immediate) st.doorDeg = st.tDoorDeg;
      syncToolbarUi();
      if (immediate) render();
      else startLoop();
    }

    function setOverlay(key, val, immediate) {
      if (!(key in st)) return;
      st[key] = !!val;
      if (key === 'exploded') {
        st.tExplode = st.exploded ? 1 : 0;
        if (st.exploded && Math.abs(st.tYaw) < 0.58) {
          st.tYaw = 0.72;
          st.tPitch = 0.22;
          st.tZoom = 0.86;
          st.preset = '';
        } else if (!st.exploded && st.preset === '') {
          st.tZoom = 1.0;
        }
        if (immediate) {
          st.explode = st.tExplode;
          st.yaw = st.tYaw;
          st.pitch = st.tPitch;
          st.zoom = st.tZoom;
        }
      }
      syncToolbarUi();
      if (immediate) render();
      else startLoop();
    }

    function exportPng(download) {
      render();
      const out = document.createElement('canvas');
      out.width = canvas.width;
      out.height = canvas.height;
      const octx = out.getContext('2d');
      octx.drawImage(canvas, 0, 0);
      // Clean technical corner stamp
      const s = st.dpr;
      octx.save();
      octx.scale(s, s);
      const stamp = `ConfRust 3D · ${Math.round(cabH)}×${Math.round(cabW)}×${Math.round(cabD)} мм · ${scene3d.ip || 'IP54'} · Δ=${scene3d.depth_clearance_mm} мм · ${Math.round(scene3d.total_heat_w || 0)} Вт`;
      octx.font = '600 12px "Segoe UI",system-ui,sans-serif';
      const tw = octx.measureText(stamp).width;
      octx.fillStyle = st.dark ? 'rgba(15,23,36,0.88)' : 'rgba(255,255,255,0.92)';
      octx.fillRect(12, st.height - 34, tw + 18, 24);
      octx.strokeStyle = st.dark ? 'rgba(255,255,255,0.18)' : 'rgba(15,23,42,0.16)';
      octx.strokeRect(12, st.height - 34, tw + 18, 24);
      octx.fillStyle = st.dark ? '#e6edf3' : '#0f172a';
      octx.fillText(stamp, 21, st.height - 18);
      octx.restore();

      const dataUrl = out.toDataURL('image/png');
      if (download !== false) {
        const a = document.createElement('a');
        a.href = dataUrl;
        a.download = `confrust_3d_${Math.round(cabH)}x${Math.round(cabW)}x${Math.round(cabD)}.png`;
        document.body.appendChild(a);
        a.click();
        a.remove();
      }
      return dataUrl;
    }

    toolbar.addEventListener('click', (e) => {
      const btn = e.target.closest('button');
      if (!btn) return;
      const preset = btn.getAttribute('data-preset');
      if (preset) {
        setPreset(preset, false);
        return;
      }
      const ov = btn.getAttribute('data-ov');
      if (ov) {
        setOverlay(ov, !st[ov], false);
        return;
      }
      const act = btn.getAttribute('data-act');
      if (act === 'door-toggle') {
        setDoorAngle(st.tDoorDeg >= 15 ? 0 : 95, false);
      } else if (act === 'zoom-in') {
        st.tZoom = clamp(st.tZoom * 1.22, 0.35, 4.5);
        startLoop();
      } else if (act === 'zoom-out') {
        st.tZoom = clamp(st.tZoom / 1.22, 0.35, 4.5);
        startLoop();
      } else if (act === 'reset') {
        setDoorAngle(105, false);
        setOverlay('exploded', false, false);
        setPreset('iso', false);
      } else if (act === 'png') {
        exportPng(true);
      }
    });

    if (doorSlider) {
      doorSlider.addEventListener('input', () => {
        setDoorAngle(Number(doorSlider.value), false);
      });
    }

    /* ---------- Pointer Orbit / Pan / Wheel Zoom / Touch Pinch / Picking ---------- */
    const drag = {
      active: false,
      mode: 'orbit',
      sx: 0,
      sy: 0,
      lx: 0,
      ly: 0,
      moved: 0,
      pointers: new Map(),
      pinchDist: 0,
    };

    function onPointerDown(e) {
      if (e.target.closest('.viewer3d-inspector')) return;
      canvas.setPointerCapture && canvas.setPointerCapture(e.pointerId);
      drag.pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });

      if (drag.pointers.size === 2) {
        const pts = Array.from(drag.pointers.values());
        drag.pinchDist = Math.hypot(pts[1].x - pts[0].x, pts[1].y - pts[0].y);
        drag.mode = 'pinch';
        drag.active = true;
        return;
      }

      drag.active = true;
      drag.mode = (e.button === 2 || e.button === 1 || e.shiftKey) ? 'pan' : 'orbit';
      drag.sx = drag.lx = e.clientX;
      drag.sy = drag.ly = e.clientY;
      drag.moved = 0;
      st.velYaw = 0;
      st.velPitch = 0;
      stage.classList.add('dragging');
      hoverEl.hidden = true;
    }

    function onPointerMove(e) {
      const rect = canvas.getBoundingClientRect();
      st.mouseX = e.clientX - rect.left;
      st.mouseY = e.clientY - rect.top;

      if (drag.pointers.has(e.pointerId)) {
        drag.pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
      }

      if (drag.active && drag.mode === 'pinch' && drag.pointers.size === 2) {
        const pts = Array.from(drag.pointers.values());
        const d = Math.hypot(pts[1].x - pts[0].x, pts[1].y - pts[0].y);
        if (drag.pinchDist > 5) {
          st.tZoom = clamp(st.tZoom * (d / drag.pinchDist), 0.35, 4.5);
          startLoop();
        }
        drag.pinchDist = d;
        return;
      }

      if (drag.active) {
        const dx = e.clientX - drag.lx;
        const dy = e.clientY - drag.ly;
        drag.lx = e.clientX;
        drag.ly = e.clientY;
        drag.moved += Math.hypot(dx, dy);

        if (drag.mode === 'pan') {
          const panSpeed = Math.max(cabW, cabH) / (Math.min(st.width, st.height) * st.zoom * 0.82);
          st.tPanX -= dx * panSpeed * Math.cos(st.yaw);
          st.tPanY += dy * panSpeed;
        } else {
          const dYaw = -dx * 0.0082;
          const dPitch = dy * 0.0072;
          st.tYaw += dYaw;
          st.tPitch = clamp(st.tPitch + dPitch, -1.42, 1.42);
          st.velYaw = dYaw * 0.45;
          st.velPitch = dPitch * 0.45;
          st.preset = '';
          syncToolbarUi();
        }
        startLoop();
        return;
      }

      // Hover picking
      st.hoverVisible = true;
      const hit = pickDeviceAt(st.mouseX, st.mouseY);
      const prevTag = st.hoveredDev ? st.hoveredDev.tag : '';
      const nextTag = hit ? hit.tag : '';
      st.hoveredDev = hit;
      stage.style.cursor = hit ? 'pointer' : 'grab';
      updateHoverHud();
      if (prevTag !== nextTag) render();
    }

    function onPointerUp(e) {
      drag.pointers.delete(e.pointerId);
      if (drag.pointers.size < 2 && drag.mode === 'pinch') {
        drag.active = false;
        stage.classList.remove('dragging');
        return;
      }
      if (!drag.active) return;
      const wasClick = drag.moved < 5 && drag.mode === 'orbit';
      drag.active = false;
      stage.classList.remove('dragging');

      if (wasClick) {
        const rect = canvas.getBoundingClientRect();
        const hit = pickDeviceAt(e.clientX - rect.left, e.clientY - rect.top);
        st.selectedDev = hit;
        renderInspector();
        if (typeof options.onSelectDevice === 'function') options.onSelectDevice(hit);
        render();
      } else {
        startLoop();
      }
    }

    function onPointerLeave() {
      st.hoverVisible = false;
      hoverEl.hidden = true;
      if (st.hoveredDev) {
        st.hoveredDev = null;
        render();
      }
    }

    function onWheel(e) {
      e.preventDefault();
      const factor = Math.exp(-e.deltaY * 0.0012);
      st.tZoom = clamp(st.tZoom * factor, 0.35, 4.5);
      startLoop();
    }

    function onContextMenu(e) {
      e.preventDefault();
    }

    function onDblClick() {
      setPreset('iso', false);
    }

    canvas.addEventListener('pointerdown', onPointerDown);
    canvas.addEventListener('pointermove', onPointerMove);
    window.addEventListener('pointerup', onPointerUp);
    canvas.addEventListener('pointerleave', onPointerLeave);
    canvas.addEventListener('wheel', onWheel, { passive: false });
    canvas.addEventListener('contextmenu', onContextMenu);
    canvas.addEventListener('dblclick', onDblClick);

    /* ---------- Responsive High-DPI Canvas Resize ---------- */
    function resizeCanvas() {
      if (st.destroyed) return;
      const rect = stage.getBoundingClientRect();
      const w = Math.max(260, Math.round(rect.width || containerEl.clientWidth || 720));
      const h = Math.max(320, Math.round(rect.height || 540));
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      if (w !== st.width || h !== st.height || dpr !== st.dpr || canvas.width !== Math.round(w * dpr)) {
        st.width = w;
        st.height = h;
        st.dpr = dpr;
        canvas.width = Math.round(w * dpr);
        canvas.height = Math.round(h * dpr);
      }
      render();
    }

    let ro = null;
    if (typeof ResizeObserver !== 'undefined') {
      ro = new ResizeObserver(() => resizeCanvas());
      ro.observe(stage);
    }
    window.addEventListener('resize', resizeCanvas);

    /* Initial paint */
    syncToolbarUi();
    resizeCanvas();
    if (hasCollision) startLoop();

    /* Public Controller */
    return {
      destroy() {
        st.destroyed = true;
        if (st.rafId) cancelAnimationFrame(st.rafId);
        st.rafId = 0;
        if (ro) ro.disconnect();
        window.removeEventListener('pointerup', onPointerUp);
        window.removeEventListener('resize', resizeCanvas);
        canvas.removeEventListener('pointerdown', onPointerDown);
        canvas.removeEventListener('pointermove', onPointerMove);
        canvas.removeEventListener('pointerleave', onPointerLeave);
        canvas.removeEventListener('wheel', onWheel);
        canvas.removeEventListener('contextmenu', onContextMenu);
        canvas.removeEventListener('dblclick', onDblClick);
        containerEl.innerHTML = '';
      },
      setTheme(dark) {
        st.dark = !!dark;
        render();
      },
      exportPng() {
        return exportPng(true);
      },
      setDoorAngle(deg, immediate) {
        setDoorAngle(deg, !!immediate);
      },
      setPreset(name, immediate) {
        setPreset(name, !!immediate);
      },
      setOverlay(key, val, immediate) {
        setOverlay(key, val, !!immediate);
      },
      selectDevice(tag) {
        const hit = tag ? devices.find(d => d.tag === tag) || null : null;
        st.selectedDev = hit;
        renderInspector();
        if (typeof options.onSelectDevice === 'function') options.onSelectDevice(hit);
        render();
      },
    };
  }

  global.ConfRust3D = { mount };
})(window);
