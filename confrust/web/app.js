(() => {
  'use strict';

  const $ = s => document.querySelector(s);
  const esc = s => String(s == null ? '' : s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  const nf = new Intl.NumberFormat('ru-RU', { maximumFractionDigits: 2 });
  const rub = v => v == null ? 'по запросу' : nf.format(v) + '\u00a0₽';

  const WIZARDS = [
    { id: 'signals', title: 'Сигналы ПЛК (8)', key: 'Alt+1' },
    { id: 'owen_plc', title: 'ПЛК ОВЕН и ПР', key: 'Alt+2' },
    { id: 'drive', title: 'Привод и ПЧ', key: 'Alt+3' },
    { id: 'board', title: 'Щит ЩР / ВРУ', key: 'Alt+4' },
    { id: 'cable', title: 'Кабель (ПУЭ-7)', key: 'Alt+5' },
    { id: 'busbar', title: 'Шины Cu / Al', key: 'Alt+6' },
    { id: 'cabinet', title: 'Шкаф НКУ / ЩА', key: 'Alt+7' },
    { id: 'calcs', title: 'Калькуляторы', key: 'Alt+8' },
    { id: 'meter', title: 'Учёт и АВР', key: 'Alt+9' },
    { id: 'eui', title: 'ЭУИ и LED БП', key: 'Alt+L' },
    { id: 'sec', title: 'АПС / ОС / СКУД', key: 'Alt+B' },
    { id: 'net', title: 'Сети / ТМ', key: 'Alt+N' },
  ];

  let META = null;
  let BRAND_MAP = {};
  let CAT_MAP = {};
  let LAST_KITS = new Map();
  let LAST_ITEMS = [];
  let BULK_HITS = [];

  const PROFILE_KEY = 'confrust-profile-active';
  const PROFILES_LIST_KEY = 'confrust-profiles';

  const state = {
    view: 'catalog',
    q: '',
    cat: 'mccb',
    brand: '',
    series: '',
    only_priced: false,
    hide_gone: false,
    issues_only: false,
    sort: 'def',
    page: 1,
    limit: 40,
    filters: {},
    infoTab: 'suppliers',
    openFams: new Set(['auto', 'plc']),
    sig: { di: 60, do: 0, ai: 0, ait: 0, ao: 0, fdi: 0, res: 0, out: 'trans', max16: false, onboard: true, owen_arch: 'eth', regul_mode: 'r500', si_mode: 's1200', red: false, paz: false, grp: 'all' },
    oplc: { kind: 'all', env: 'all', pwr: 'all', di: 16, do: 8, ai: 4, ao: 0, eth: true, rs485: false, add_psu: true },
    drv: { kw: 4, phs: '3Ф 380В', duty: 'norm', mode: 'vfd', add_cb: true, add_motor: false },
    brd: { phs: '3p', in_type: 'mcb', in_cur: 32, rcd: true, uzo_leak: 30, spd: false, l16: 6, l10: 4, l3p: 1, avdt: 2, spare: 25 },
    cbl: { phs: '3p', kw: 15, u: 400, cosphi: 0.85, len: 35, du_max: 3, mat: 'cu', temp: 25, grp: 1, fire: 'ls' },
    bus: { cur: 630, mat: 'both', strips: 1, len: 3 },
    cab: { h: 600, w: 400, d: 200, ip: 'all', brand: '' },
    calcs: { kw: 15, u: 400, cos: 0.85, cos2: 0.95, len: 50, s: 4, h: 1800, w: 800, d: 500, p_loss: 250, dt: 10, kva: 630, cab_n: 4, d_cab: 12, d_pipe: 40 },
    mtr: { phs: '3p', cur: 63, prot: 'meandr', add_box: true },
    eui: { tab: 'led', sock: 12, sw1: 4, sw2: 2, f1: 6, f2: 4, color: 'white', led_len: 15, led_wpm: 14.4, led_v: 24, led_res: 25, psu_type: 'din', led_dim: 'none' },
    sec: { smoke: 40, mcp: 4, doors: 4, turnstiles: 1, sounders: 6, add_cable: true },
    net: { tab: 'eth', rj45: 8, sfp: 2, speed: '100', mgmt: 'managed', poe: false, ser_mode: 'mgate', ser_ports: 2, add_psu: true, psu_brand: 'mw', feeders: 6, proto: '104', tm_di: 32, tm_do: 16, add_enmi: true, tm_switch: 'mx' },
  };

  /* ---------- Profiles & Local Storage ---------- */
  function getProfiles() {
    try { return JSON.parse(localStorage.getItem(PROFILES_LIST_KEY) || '[]'); } catch { return []; }
  }
  function activeProfId() {
    try { return sessionStorage.getItem('confrust-guest') === '1' ? '__guest__' : (localStorage.getItem(PROFILE_KEY) || 'default'); } catch { return 'default'; }
  }
  function store() { return activeProfId() === '__guest__' ? sessionStorage : localStorage; }
  function pkey(k) { return `confrust:${activeProfId()}:${k}`; }
  function loadJson(k, def) { try { const v = store().getItem(pkey(k)); return v ? JSON.parse(v) : def; } catch { return def; } }
  function saveJson(k, v) { try { store().setItem(pkey(k), JSON.stringify(v)); } catch {} }

  let spec = [];
  let favs = [];
  let cmp = [];
  let specMult = 1;

  function reloadProfileState() {
    spec = loadJson('spec', []);
    favs = loadJson('favs', []);
    cmp = loadJson('cmp', []);
    specMult = Number(loadJson('mult', 1)) || 1;
    $('#specMult').value = String(specMult);
    const pid = activeProfId();
    const list = getProfiles();
    const name = pid === '__guest__' ? 'Гость (сессия)' : (pid === 'default' ? 'Общий' : (list.find(x => x.id === pid)?.name || pid));
    $('#profName').textContent = name;
    $('#profHint').textContent = pid === '__guest__' ? 'очистится при закрытии' : 'локальный профиль';
    $('#profAvatar').textContent = name.charAt(0).toUpperCase();
    renderSpec();
    updateCounters();
  }

  function updateCounters() {
    $('#specCount').textContent = String(spec.reduce((s, r) => s + (r.q || 1), 0));
    $('#favCount').textContent = String(favs.length);
    $('#cmpCount').textContent = String(cmp.length);
  }

  function toast(msg) {
    const el = document.createElement('div');
    el.className = 'toast';
    el.textContent = msg;
    $('#toasts').appendChild(el);
    setTimeout(() => el.remove(), 2600);
  }

  /* ---------- API helper with live Rust latency ---------- */
  async function api(url, opts) {
    const res = await fetch(url, opts);
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const data = await res.json();
    if (data && data.took_us != null) {
      const ms = (data.took_us / 1000).toFixed(data.took_us < 1000 ? 2 : 1);
      $('#latencyPill').textContent = `Rust ${ms} мс`;
    }
    return data;
  }

  function brandBadge(id) {
    const b = BRAND_MAP[id];
    const col = b ? b.color : '#475569';
    const nm = b ? b.name : id;
    return `<span class="br" style="background:${col}">${esc(nm)}</span>`;
  }

  /* ---------- Sidebar ---------- */
  function renderSidebar() {
    $('#wizNav').innerHTML = WIZARDS.map(w => `
      <button type="button" class="nav-item${state.view === w.id ? ' active' : ''}" data-view="${w.id}">
        <span class="nav-item-l">${esc(w.title)}</span>
        <span class="nav-cnt mono">${w.key.replace('Alt+', 'A+')}</span>
      </button>
    `).join('');

    const q = ($('#catFilter').value || '').trim().toLowerCase();
    $('#catTree').innerHTML = META.families.map(f => {
      const cats = f.cats.map(cid => CAT_MAP[cid]).filter(c => c && c.count > 0 && (!q || c.name.toLowerCase().includes(q) || f.title.toLowerCase().includes(q)));
      if (!cats.length) return '';
      const sum = cats.reduce((s, c) => s + c.count, 0);
      const open = q || state.openFams.has(f.id) || cats.some(c => c.id === state.cat);
      return `<div class="fam-block">
        <button type="button" class="fam-head" data-fam="${f.id}">
          <span>${esc(f.title)}</span>
          <span class="nav-cnt">${nf.format(sum)}</span>
        </button>
        ${open ? `<div class="fam-cats">${cats.map(c => `
          <button type="button" class="nav-item${state.view === 'catalog' && state.cat === c.id ? ' active' : ''}" data-cat="${c.id}">
            <span class="nav-item-l">${esc(c.name)}</span>
            <span class="nav-cnt">${nf.format(c.count)}</span>
          </button>`).join('')}</div>` : ''}
      </div>`;
    }).join('');
  }

  /* ---------- Specification ---------- */
  function addToSpec(row) {
    const ex = spec.find(x => x.b === row.b && x.s === row.s);
    if (ex) ex.q += row.q || 1;
    else spec.push({ b: row.b, s: row.s, n: row.n, q: row.q || 1, p: row.p ?? null, u: row.u || '', role: row.role || '' });
    saveJson('spec', spec);
    renderSpec();
    updateCounters();
  }

  function renderSpec() {
    const body = $('#specBody');
    if (!spec.length) {
      body.innerHTML = `<div class="spec-empty">Спецификация пуста.<br>Добавляйте позиции из каталога или комплектами из 12 конфигураторов.</div>`;
      $('#specMeta').textContent = '0 позиций';
      $('#specTotal').textContent = '0 ₽';
      return;
    }
    let total = 0;
    let unpriced = 0;
    body.innerHTML = spec.map((r, idx) => {
      const unit = r.p != null ? r.p * specMult : null;
      if (unit != null) total += unit * r.q;
      else unpriced += 1;
      return `<div class="spec-row">
        <div class="spec-row-top">
          <div class="spec-row-name">${brandBadge(r.b)} <button type="button" class="name-btn small" data-open="${esc(r.b)}|${esc(r.s)}">${esc(r.n)}</button></div>
          <button type="button" class="icon-btn" style="width:24px;height:24px;font-size:15px" data-sdel="${idx}" title="Удалить">×</button>
        </div>
        <div class="spec-row-bot">
          <div class="stepper">
            <button type="button" data-sstep="${idx}|-1" aria-label="Меньше">−</button>
            <input type="number" min="1" max="9999" value="${r.q}" data-sqty="${idx}" aria-label="Количество">
            <button type="button" data-sstep="${idx}|1" aria-label="Больше">+</button>
          </div>
          <span class="mono small">${unit != null ? rub(unit * r.q) : 'по запросу'}</span>
        </div>
      </div>`;
    }).join('');
    $('#specMeta').textContent = `${spec.length} поз.${unpriced ? ` · ${unpriced} по запросу` : ''}`;
    $('#specTotal').textContent = rub(Math.round(total * 100) / 100);
    updateCounters();
  }

  /* ---------- Catalog View ---------- */
  async function renderCatalog() {
    const params = new URLSearchParams({
      q: state.q,
      cat: state.q ? 'all' : state.cat,
      brand: state.brand,
      series: state.series,
      only_priced: state.only_priced ? 'true' : 'false',
      hide_gone: state.hide_gone ? 'true' : 'false',
      issues_only: state.issues_only ? 'true' : 'false',
      sort: state.sort,
      page: String(state.page),
      limit: String(state.limit),
      filters: JSON.stringify(state.filters),
    });
    const data = await api('/api/items?' + params.toString());
    LAST_ITEMS = data.items;

    const catName = state.q ? `Результаты поиска: «${state.q}»` : (CAT_MAP[state.cat]?.name || state.cat);
    const hasFilter = state.brand || state.series || Object.keys(state.filters).length || state.only_priced || state.hide_gone || state.issues_only;

    const brandChips = data.facets.brands.slice(0, 14).map(b =>
      `<button type="button" class="chip${state.brand === b.value ? ' on' : ''}" data-brand="${esc(b.value)}">${esc(BRAND_MAP[b.value]?.name || b.value)} <span class="cnt">${nf.format(b.count)}</span></button>`
    ).join('');

    const seriesChips = data.facets.series.length > 1 ? `
      <div class="filter-row">
        <span class="filter-lbl">Серия</span>
        <div class="chips">${data.facets.series.slice(0, 12).map(s =>
          `<button type="button" class="chip${state.series === s.value ? ' on' : ''}" data-series="${esc(s.value)}">${esc(s.value)} <span class="cnt">${nf.format(s.count)}</span></button>`
        ).join('')}</div>
      </div>` : '';

    const paramRows = data.facets.params.slice(0, 4).map(pf => `
      <div class="filter-row">
        <span class="filter-lbl">${esc(pf.label)}</span>
        <div class="chips">${pf.values.slice(0, 12).map(v =>
          `<button type="button" class="chip${state.filters[pf.key] === v.value ? ' on' : ''}" data-pf="${esc(pf.key)}|${esc(v.value)}">${esc(v.value)} <span class="cnt">${nf.format(v.count)}</span></button>`
        ).join('')}</div>
      </div>`).join('');

    const rowsHtml = data.items.length ? data.items.map(it => {
      const isFav = favs.some(f => f.b === it.b && f.s === it.s);
      const isCmp = cmp.some(c => c.b === it.b && c.s === it.s);
      const stTag = it.st ? `<span class="tag ${/снят/i.test(it.st) ? 'err' : (/заказ|импорт/i.test(it.st) ? 'warn' : (/запрос/i.test(it.st) ? 'info' : 'ok'))}">${esc(it.st)}</span>` : '';
      return `<tr>
        <td>${brandBadge(it.b)}</td>
        <td><button type="button" class="sku-btn" data-copy="${esc(it.s)}" title="Скопировать артикул">${esc(it.s)}</button></td>
        <td class="cell-name">
          <button type="button" class="name-btn" data-open="${esc(it.b)}|${esc(it.s)}">${esc(it.n)}</button>
          ${it.u ? ` <a class="small muted" href="${esc(it.u)}" target="_blank" rel="noopener" style="text-decoration:none">↗</a>` : ''}
        </td>
        <td>${stTag}</td>
        <td class="num">${it.p != null ? `<strong>${rub(it.p)}</strong>` : '<span class="muted">по запросу</span>'}</td>
        <td>
          <div class="row-acts">
            <button type="button" class="icon-btn" data-fav="${it.id}" title="${isFav ? 'Убрать из избранного' : 'В избранное'}">${isFav ? '★' : '☆'}</button>
            <button type="button" class="icon-btn" data-cmp="${it.id}" title="${isCmp ? 'Убрать из сравнения' : 'Сравнить'}">⇄</button>
            <button type="button" class="btn sm primary" data-add="${it.id}">＋ В спец.</button>
          </div>
        </td>
      </tr>`;
    }).join('') : `<tr><td colspan="6" class="empty-row">По заданным фильтрам ничего не найдено. <button type="button" class="btn sm" data-clearfilters>Сбросить фильтры</button></td></tr>`;

    $('#mainView').innerHTML = `
      <div class="page-head">
        <div>
          <h1>${esc(catName)}</h1>
          <p>Найдено ${nf.format(data.total)} поз. · ответ Rust ${(data.took_us / 1000).toFixed(2)} мс</p>
        </div>
        <div class="head-acts">
          <label class="chk"><input type="checkbox" id="chkPriced"${state.only_priced ? ' checked' : ''}>Только с ценой</label>
          <label class="chk"><input type="checkbox" id="chkHideGone"${state.hide_gone ? ' checked' : ''}>Скрыть снятые</label>
          ${hasFilter ? '<button type="button" class="btn sm" data-clearfilters>Сбросить</button>' : ''}
        </div>
      </div>

      ${(data.facets.brands.length > 1 || seriesChips || paramRows) ? `<section class="panel">
        <div class="filter-row">
          <span class="filter-lbl">Бренд</span>
          <div class="chips">${brandChips}</div>
        </div>
        ${seriesChips}
        ${paramRows}
      </section>` : ''}

      <div class="tbl-panel">
        <div class="tbl-toolbar">
          <span class="small muted">Страница ${data.page} из ${data.pages} (${nf.format(data.total)} поз.)</span>
          <select id="sortSel" style="height:30px;border:1px solid var(--line);border-radius:var(--r-md);background:var(--surface-2);padding:0 8px">
            <option value="def"${state.sort === 'def' ? ' selected' : ''}>По релевантности</option>
            <option value="price_asc"${state.sort === 'price_asc' ? ' selected' : ''}>Сначала дешевле</option>
            <option value="price_desc"${state.sort === 'price_desc' ? ' selected' : ''}>Сначала дороже</option>
            <option value="name"${state.sort === 'name' ? ' selected' : ''}>По наименованию</option>
          </select>
        </div>
        <div class="tbl-wrap">
          <table class="data">
            <thead>
              <tr>
                <th>Бренд</th>
                <th>Артикул</th>
                <th>Наименование</th>
                <th>Статус</th>
                <th class="num">Цена с НДС</th>
                <th style="text-align:right">Действия</th>
              </tr>
            </thead>
            <tbody>${rowsHtml}</tbody>
          </table>
        </div>
        <div class="tbl-foot">
          <span>Показано ${data.items.length} из ${nf.format(data.total)}</span>
          <div class="row-gap">
            <button type="button" class="btn sm" data-pg="${data.page - 1}"${data.page <= 1 ? ' disabled' : ''}>← Назад</button>
            <span class="mono">${data.page} / ${data.pages}</span>
            <button type="button" class="btn sm" data-pg="${data.page + 1}"${data.page >= data.pages ? ' disabled' : ''}>Вперёд →</button>
          </div>
        </div>
      </div>
    `;
  }

  /* ---------- Favorites & Compare ---------- */
  function renderFavs() {
    const rows = favs.map((it, idx) => `<tr>
      <td>${brandBadge(it.b)}</td>
      <td><button type="button" class="sku-btn" data-copy="${esc(it.s)}">${esc(it.s)}</button></td>
      <td><button type="button" class="name-btn" data-open="${esc(it.b)}|${esc(it.s)}">${esc(it.n)}</button></td>
      <td class="num">${rub(it.p)}</td>
      <td style="text-align:right">
        <button type="button" class="btn sm primary" data-favadd="${idx}">＋ В спец.</button>
        <button type="button" class="btn sm danger" data-favdel="${idx}">Убрать</button>
      </td>
    </tr>`).join('');
    $('#mainView').innerHTML = `
      <div class="page-head"><div><h1>Избранное</h1><p>Сохраняется в активном локальном профиле</p></div></div>
      <div class="tbl-panel"><div class="tbl-wrap"><table class="data">
        <thead><tr><th>Бренд</th><th>Артикул</th><th>Наименование</th><th class="num">Цена</th><th></th></tr></thead>
        <tbody>${rows || '<tr><td colspan="5" class="empty-row">Пока нет избранных позиций. Нажмите ☆ в каталоге.</td></tr>'}</tbody>
      </table></div></div>`;
  }

  function renderCompare() {
    const keys = [...new Set(cmp.flatMap(it => Object.keys(it.a || {})))];
    const head = cmp.map((it, i) => `<th>${brandBadge(it.b)}<div style="margin-top:4px">${esc(it.s)}</div><button type="button" class="btn sm" data-cmpdel="${i}" style="margin-top:6px">Убрать</button></th>`).join('');
    const body = cmp.length ? `
      <tr><th>Наименование</th>${cmp.map(it => `<td>${esc(it.n)}</td>`).join('')}</tr>
      <tr><th>Цена с НДС</th>${cmp.map(it => `<td class="mono"><strong>${rub(it.p)}</strong></td>`).join('')}</tr>
      ${keys.map(k => `<tr><th>${esc(k)}</th>${cmp.map(it => `<td>${esc(it.a?.[k] ?? '—')}</td>`).join('')}</tr>`).join('')}
    ` : '';
    $('#mainView').innerHTML = `
      <div class="page-head"><div><h1>Сравнение (${cmp.length}/4)</h1><p>Сопоставление параметров и цен</p></div></div>
      <div class="tbl-panel"><div class="tbl-wrap"><table class="data">
        ${cmp.length ? `<thead><tr><th>Параметр</th>${head}</tr></thead><tbody>${body}</tbody>` : '<tbody><tr><td class="empty-row">Добавьте до 4 позиций кнопкой ⇄ в каталоге.</td></tr></tbody>'}
      </table></div></div>`;
  }

  /* ---------- Kit Rendering ---------- */
  function renderKitCards(kits, target) {
    LAST_KITS.clear();
    if (!kits || !kits.length) {
      return '<div class="panel empty-row">Под заданные параметры комплекты не найдены.</div>';
    }
    return `<div class="kit-grid">${kits.map(k => {
      LAST_KITS.set(k.id, k);
      const cov = k.prov && target ? Object.entries(target).filter(([, v]) => v > 0).map(([ch, req]) => {
        const got = k.prov[ch] || 0;
        const ok = got >= req;
        return `<span class="tag ${ok ? 'ok' : 'warn'}">${ch.toUpperCase()}: ${got}/${req}</span>`;
      }).join('') : '';
      const bomRows = (k.bom || []).map(r => `<tr>
        <td class="bom-qty">${r.q}×</td>
        <td>
          <button type="button" class="name-btn small" data-open="${esc(r.b)}|${esc(r.s)}">${esc(r.n)}</button>
          <div class="small muted"><span class="mono">${esc(r.s)}</span> · ${esc(r.role)}</div>
        </td>
        <td class="bom-price">${r.p != null ? rub(r.p * r.q) : 'запрос'}</td>
      </tr>`).join('');
      return `<article class="kit-card">
        <div class="kit-head">
          <div class="kit-title">
            <div class="row-gap">${brandBadge(k.brand)} <span class="tag info">${k.modules} шт.</span></div>
            <strong>${esc(k.title)}</strong>
            <span class="small muted">${esc(k.sub)}</span>
          </div>
          <div class="kit-price">
            <strong>${k.sum > 0 ? rub(k.sum) : 'по запросу'}</strong>
            <small>${k.unpriced ? `без ${k.unpriced} поз.` : 'с НДС'}</small>
          </div>
        </div>
        ${cov ? `<div class="cov-row">${cov}</div>` : ''}
        <table class="bom-tbl">${bomRows}</table>
        ${(k.notes || []).length ? `<div class="kit-notes">${k.notes.map(esc).join(' ')}</div>` : ''}
        <div class="kit-acts">
          <button type="button" class="btn sm primary" data-addkit="${esc(k.id)}">＋ Весь комплект в спец.</button>
          <button type="button" class="btn sm" data-copykit="${esc(k.id)}">Копировать</button>
        </div>
      </article>`;
    }).join('')}</div>`;
  }

  function segHtml(prefix, key, cur, opts) {
    return `<div class="seg">${opts.map(([v, l]) => `<button type="button" class="${String(cur) === String(v) ? 'on' : ''}" data-seg="${prefix}|${key}|${v}">${esc(l)}</button>`).join('')}</div>`;
  }

  /* ---------- All 12 Wizards (Rust API) ---------- */
  async function renderWizard(id) {
    const m = $('#mainView');
    const hdr = (t, d) => `<div class="page-head"><div><h1>${t}</h1><p>${d}</p></div><button type="button" class="btn sm" data-view="catalog">← к каталогу</button></div>`;

    if (id === 'signals') {
      const s = state.sig;
      const data = await api('/api/wiz/signals', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(s) });
      const kits = data.kits.filter(k => s.grp === 'all' ? true : (s.grp === 'import' ? k.id === 'siemens' : (s.grp === 'priced' ? k.unpriced === 0 : k.grp === s.grp)));
      m.innerHTML = `${hdr('Конфигуратор сигналов ПЛК (8 платформ)', 'ОВЕН, Regul, АБАК К2/К3, Siemens SIMATIC (S7-1200 / S7-1500 / LOGO! 8), ONI, Wiren Board, Segnetics')}
        <section class="panel">
          <div class="wiz-form">
            ${[['di','DI входы'],['do','DO выходы'],['ai','AI (U/I)'],['ait','AI (ТС/ТП)'],['ao','AO выходы'],['fdi','FDI счётные']].map(([k,l]) => `<div class="field"><label>${l}</label><input type="number" min="0" max="2000" value="${s[k]}" data-win="sig|${k}"></div>`).join('')}
          </div>
          <div class="wiz-opts">
            <div class="opt-grp"><span class="opt-lbl">Запас</span>${segHtml('sig','res',s.res,[[0,'0%'],[10,'10%'],[20,'20%'],[30,'30%']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Выходы DO</span>${segHtml('sig','out',s.out,[['trans','Транз.'],['relay','Реле']])}</div>
            <div class="opt-grp"><span class="opt-lbl">ОВЕН</span>${segHtml('sig','owen_arch',s.owen_arch,[['eth','Мх210'],['485','Мх110'],['pr','ПР+ПРМ']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Regul</span>${segHtml('sig','regul_mode',s.regul_mode,[['r500','R500'],['r400','R400'],['r050','R050'],['r200','R200']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Siemens</span>${segHtml('sig','si_mode',s.si_mode,[['s1200','S7-1200'],['s1500','S7-1500'],['logo','LOGO! 8']])}</div>
          </div>
          <div class="check-row">
            <label class="chk"><input type="checkbox" data-wchk="sig|onboard"${s.onboard?' checked':''}>Учитывать входы/выходы ПЛК</label>
            <label class="chk"><input type="checkbox" data-wchk="sig|red"${s.red?' checked':''}>Резервирование ЦПУ/БП</label>
            <label class="chk"><input type="checkbox" data-wchk="sig|paz"${s.paz?' checked':''}>АБАК K3 ПАЗ</label>
            <span style="margin-left:auto">${segHtml('sig','grp',s.grp,[['all','Все (8)'],['priced','С ценой'],['asu','АСУ ТП'],['import','Импорт (Siemens)'],['hvac','ОВиК']])}</span>
          </div>
        </section>
        ${renderKitCards(kits, data.target)}`;
    } else if (id === 'owen_plc') {
      const f = state.oplc;
      const data = await api('/api/wiz/owen_plc', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(f) });
      m.innerHTML = `${hdr('Подбор ПЛК ОВЕН и ПР', 'Контроллеры ПЛК210/200/110, СПК и ПР с автодобором Мх210/Мх110 и БП 24 В')}
        <section class="panel">
          <div class="wiz-form">
            ${[['di','DI'],['do','DO'],['ai','AI'],['ao','AO']].map(([k,l]) => `<div class="field"><label>${l}</label><input type="number" min="0" max="500" value="${f[k]}" data-win="oplc|${k}"></div>`).join('')}
          </div>
          <div class="wiz-opts">
            <div class="opt-grp"><span class="opt-lbl">Тип</span>${segHtml('oplc','kind',f.kind,[['all','Все'],['plc','ПЛК'],['spk','СПК'],['pr','ПР']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Питание</span>${segHtml('oplc','pwr',f.pwr,[['all','Любое'],['=24 В','=24 В'],['~230 В','~230 В']])}</div>
            <label class="chk"><input type="checkbox" data-wchk="oplc|eth"${f.eth?' checked':''}>Ethernet</label>
            <label class="chk"><input type="checkbox" data-wchk="oplc|rs485"${f.rs485?' checked':''}>RS-485</label>
            <label class="chk"><input type="checkbox" data-wchk="oplc|add_psu"${f.add_psu?' checked':''}>+ БП 24В</label>
          </div>
        </section>
        ${renderKitCards(data.kits)}`;
    } else if (id === 'drive') {
      const d = state.drv;
      const data = await api('/api/wiz/drive', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(d) });
      m.innerHTML = `${hdr('Привод и пуск двигателя (ПЧ / УПП / DOL)', 'Включая Siemens SINAMICS V20/G120, Delta VFD/C2000, VEDA MC, ОВЕН, ONI')}
        <div class="kpi-grid">
          <div class="kpi"><div class="kpi-lbl">Ток двигателя</div><div class="kpi-val">${data.in_motor} А</div></div>
          <div class="kpi"><div class="kpi-lbl">Целевая мощность</div><div class="kpi-val">${data.kw_target} кВт</div></div>
          <div class="kpi"><div class="kpi-lbl">Вводной автомат</div><div class="kpi-val">≥ ${data.cb_min_a} А</div></div>
          <div class="kpi"><div class="kpi-lbl">Найдено вариантов</div><div class="kpi-val">${data.kits.length}</div></div>
        </div>
        <section class="panel">
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0">
            <div class="field" style="width:120px"><label>Мощность, кВт</label><input type="number" step="0.1" min="0.1" value="${d.kw}" data-win="drv|kw"></div>
            <div class="opt-grp"><span class="opt-lbl">Сеть</span>${segHtml('drv','phs',d.phs,[['3Ф 380В','3Ф 380В'],['1Ф 220В','1Ф 220В']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Нагрузка</span>${segHtml('drv','duty',d.duty,[['norm','Нормальная'],['heavy','Тяжёлая (+1)']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Пуск</span>${segHtml('drv','mode',d.mode,[['vfd','ПЧ'],['ss','УПП'],['dol','Прямой пуск']])}</div>
            <label class="chk"><input type="checkbox" data-wchk="drv|add_cb"${d.add_cb?' checked':''}>+ Автомат</label>
            <label class="chk"><input type="checkbox" data-wchk="drv|add_motor"${d.add_motor?' checked':''}>+ Двигатель</label>
          </div>
        </section>
        ${renderKitCards(data.kits)}`;
    } else if (id === 'board') {
      const b = state.brd;
      const data = await api('/api/wiz/board', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(b) });
      m.innerHTML = `${hdr('Щит распределения (ЩР / ВРУ)', 'EKF, IEK, КЭАЗ, Chint, Systeme Electric, Dekraft')}
        <div class="kpi-grid">
          <div class="kpi"><div class="kpi-lbl">Базово модулей</div><div class="kpi-val">${data.mod_base}</div></div>
          <div class="kpi"><div class="kpi-lbl">С запасом ${b.spare}%</div><div class="kpi-val">${data.mod_total}</div></div>
          <div class="kpi"><div class="kpi-lbl">Рядов DIN-рейки</div><div class="kpi-val">${data.rows}</div></div>
          <div class="kpi"><div class="kpi-lbl">Брендов в расчёте</div><div class="kpi-val">${data.kits.length}</div></div>
        </div>
        <section class="panel">
          <div class="wiz-form">
            ${[['in_cur','Ввод, А'],['l16','Розетки C16'],['l10','Свет C10'],['l3p','3P линии'],['avdt','АВДТ'],['spare','Запас, %']].map(([k,l]) => `<div class="field"><label>${l}</label><input type="number" min="0" value="${b[k]}" data-win="brd|${k}"></div>`).join('')}
          </div>
          <div class="wiz-opts">
            <div class="opt-grp"><span class="opt-lbl">Сеть</span>${segHtml('brd','phs',b.phs,[['1p','1Ф'],['3p','3Ф']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Вводной</span>${segHtml('brd','in_type',b.in_type,[['mcb','АВ'],['vn','ВН']])}</div>
            <label class="chk"><input type="checkbox" data-wchk="brd|rcd"${b.rcd?' checked':''}>Общее УЗО</label>
            <label class="chk"><input type="checkbox" data-wchk="brd|spd"${b.spd?' checked':''}>УЗИП</label>
          </div>
        </section>
        ${renderKitCards(data.kits)}`;
    } else if (id === 'cable') {
      const c = state.cbl;
      const data = await api('/api/wiz/cable', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(c) });
      m.innerHTML = `${hdr('Подбор кабеля по ПУЭ-7', 'Нагрев, падение напряжения ΔU%, поправки T° и пучка + наконечники КВТ и гофра Промрукав')}
        <div class="kpi-grid">
          <div class="kpi"><div class="kpi-lbl">Рабочий ток</div><div class="kpi-val">${data.current_a} А</div></div>
          <div class="kpi"><div class="kpi-lbl">Расчётный с попр.</div><div class="kpi-val">${data.i_adj_a} А</div></div>
          <div class="kpi"><div class="kpi-lbl">Сечение (ПУЭ / ΔU)</div><div class="kpi-val">${data.s_rec} мм²</div></div>
          <div class="kpi"><div class="kpi-lbl">Потеря ΔU</div><div class="kpi-val">${data.du_pct}%</div></div>
        </div>
        <section class="panel">
          <div class="wiz-form">
            ${[['kw','Мощность, кВт'],['u','Напряжение, В'],['len','Длина, м'],['du_max','Макс. ΔU, %'],['temp','T° окр., °C'],['grp','Линий в пучке']].map(([k,l]) => `<div class="field"><label>${l}</label><input type="number" step="any" value="${c[k]}" data-win="cbl|${k}"></div>`).join('')}
          </div>
          <div class="wiz-opts">
            <div class="opt-grp"><span class="opt-lbl">Сеть</span>${segHtml('cbl','phs',c.phs,[['3p','3Ф'],['1p','1Ф']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Жила</span>${segHtml('cbl','mat',c.mat,[['cu','Медь Cu'],['al','Алюминий Al']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Огнестойкость</span>${segHtml('cbl','fire',c.fire,[['ls','ng(A)-LS'],['frls','ng(A)-FRLS'],['hf','ng(A)-HF']])}</div>
          </div>
        </section>
        ${renderKitCards([data.kit])}`;
    } else if (id === 'busbar') {
      const b = state.bus;
      const data = await api('/api/wiz/busbar', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(b) });
      const rows = data.options.map(o => `<tr><td><strong>${esc(o.mat)}</strong></td><td class="mono">${esc(o.size)}</td><td class="num">${o.i_max} А</td><td class="num">${o.mass_kg} кг</td><td class="num">${o.losses_w} Вт</td></tr>`).join('');
      m.innerHTML = `${hdr('Медная и алюминиевая шина (ПУЭ 1.3.31)', 'Сравнение М1Т и АД31Т, масса, потери и подбор изоляторов')}
        <section class="panel">
          <div class="wiz-form">
            <div class="field"><label>Ток нагрузки, А</label><input type="number" value="${b.cur}" data-win="bus|cur"></div>
            <div class="field"><label>Длина, м</label><input type="number" step="0.5" value="${b.len}" data-win="bus|len"></div>
            <div class="opt-grp"><span class="opt-lbl">Полос/фазу</span>${segHtml('bus','strips',b.strips,[[1,'1'],[2,'2'],[3,'3']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Материал</span>${segHtml('bus','mat',b.mat,[['both','Оба'],['cu','Cu М1Т'],['al','Al АД31Т']])}</div>
          </div>
        </section>
        <div class="tbl-panel" style="margin-bottom:16px"><table class="data"><thead><tr><th>Материал</th><th>Сечение</th><th class="num">Iдоп</th><th class="num">Масса (4 пол.)</th><th class="num">Потери</th></tr></thead><tbody>${rows}</tbody></table></div>
        ${renderKitCards([data.kit])}`;
    } else if (id === 'cabinet') {
      const c = state.cab;
      const data = await api('/api/wiz/cabinet', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(c) });
      m.innerHTML = `${hdr('Подбор шкафа НКУ / ЩА', 'Провенто, DKC, IPEX, EKF, IEK по габаритам В×Ш×Г и IP')}
        <section class="panel">
          <div class="wiz-form">
            <div class="field"><label>Высота ≥ мм</label><input type="number" value="${c.h}" data-win="cab|h"></div>
            <div class="field"><label>Ширина ≥ мм</label><input type="number" value="${c.w}" data-win="cab|w"></div>
            <div class="field"><label>Глубина ≥ мм</label><input type="number" value="${c.d}" data-win="cab|d"></div>
            <div class="opt-grp"><span class="opt-lbl">IP</span>${segHtml('cab','ip',c.ip,[['all','Любой'],['IP54','IP54'],['IP55','IP55'],['IP65','IP65']])}</div>
          </div>
        </section>
        ${renderKitCards(data.kits)}`;
    } else if (id === 'calcs') {
      const c = state.calcs;
      const data = await api('/api/wiz/calcs', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(c) });
      m.innerHTML = `${hdr('Инженерные калькуляторы (6 расчётов)', 'Мгновенный расчёт на Rust: ток, ΔU, УКРМ, вентиляция шкафа, Iкз, заполнение трубы')}
        <div class="kpi-grid">
          <div class="kpi"><div class="kpi-lbl">Ток 3Ф / 1Ф</div><div class="kpi-val">${data.current_3p_a} А</div><div class="kpi-sub">1Ф: ${data.current_1p_a} А</div></div>
          <div class="kpi"><div class="kpi-lbl">Падение ΔU</div><div class="kpi-val">${data.du_pct}%</div><div class="kpi-sub">${data.du_v} В</div></div>
          <div class="kpi"><div class="kpi-lbl">УКРМ (кВАр)</div><div class="kpi-val">${data.ukrm_kvar}</div><div class="kpi-sub">cos φ ${c.cos} → ${c.cos2}</div></div>
          <div class="kpi"><div class="kpi-lbl">Вентиляция / Iкз / Труба</div><div class="kpi-val">${data.airflow_m3h} м³/ч</div><div class="kpi-sub">Iкз≈${data.ik_ka} кА · ${data.pipe_fill_pct}%</div></div>
        </div>
        <section class="panel"><div class="wiz-form">
          ${[['kw','Мощность, кВт'],['u','Напряжение, В'],['cos','cos φ факт'],['cos2','cos φ цель'],['len','Длина линии, м'],['s','Сечение, мм²'],['p_loss','Потери шкафа, Вт'],['dt','ΔT шкафа, °C'],['kva','Трансф., кВА'],['cab_n','Кабелей в трубе'],['d_cab','Ø кабеля, мм'],['d_pipe','Ø трубы, мм']].map(([k,l]) => `<div class="field"><label>${l}</label><input type="number" step="any" value="${c[k]}" data-win="calcs|${k}"></div>`).join('')}
        </div></section>`;
    } else if (id === 'meter') {
      const r = state.mtr;
      const data = await api('/api/wiz/meter', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(r) });
      m.innerHTML = `${hdr('Учёт и защита (ЩУР / АВР)', 'Энергомера CE, Меркурий + ТТ + реле напряжения Меандр / Новатек-Электро')}
        <section class="panel"><div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0">
          <div class="opt-grp"><span class="opt-lbl">Сеть</span>${segHtml('mtr','phs',r.phs,[['3p','3Ф 380В'],['1p','1Ф 220В']])}</div>
          <div class="opt-grp"><span class="opt-lbl">Ток</span>${segHtml('mtr','cur',r.cur,[[40,'40 А'],[63,'63 А'],[100,'100 А (ТТ)'],[250,'250 А (ТТ)']])}</div>
          <div class="opt-grp"><span class="opt-lbl">Реле защиты</span>${segHtml('mtr','prot',r.prot,[['meandr','Меандр'],['novatek','Новатек']])}</div>
          <label class="chk"><input type="checkbox" data-wchk="mtr|add_box"${r.add_box?' checked':''}>+ Щит ЩУР</label>
        </div></section>
        ${renderKitCards(data.kits)}`;
    } else if (id === 'eui') {
      const e = state.eui;
      const data = await api('/api/wiz/eui', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(e) });
      m.innerHTML = `${hdr('ЭУИ и LED-питание (Arlight / Mean Well / Werkel)', 'Подбор розеток и рамок + расчёт БП 12/24В с запасом, диммером и кабелем')}
        ${e.tab === 'led' ? `<div class="kpi-grid">
          <div class="kpi"><div class="kpi-lbl">Мощность ленты</div><div class="kpi-val">${data.p_led} Вт</div></div>
          <div class="kpi"><div class="kpi-lbl">БП с запасом ${e.led_res}%</div><div class="kpi-val">${data.p_req} Вт</div></div>
          <div class="kpi"><div class="kpi-lbl">Ток нагрузки</div><div class="kpi-val">${data.i_load} А</div></div>
          <div class="kpi"><div class="kpi-lbl">Кабель (5 м, ΔU≤5%)</div><div class="kpi-val">2×${data.cable_mm2} мм²</div></div>
        </div>` : ''}
        <section class="panel">
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:12px">
            ${segHtml('eui','tab',e.tab,[['led','БП 12/24В для LED'],['eui','Розетки и рамки']])}
          </div>
          ${e.tab === 'led' ? `<div class="wiz-form">
            <div class="field"><label>Длина ленты, м</label><input type="number" step="0.5" value="${e.led_len}" data-win="eui|led_len"></div>
            <div class="field"><label>Вт/м</label><input type="number" step="0.1" value="${e.led_wpm}" data-win="eui|led_wpm"></div>
            <div class="field"><label>Запас, %</label><input type="number" value="${e.led_res}" data-win="eui|led_res"></div>
            <div class="opt-grp"><span class="opt-lbl">Напряжение</span>${segHtml('eui','led_v',e.led_v,[[12,'12 В'],[24,'24 В']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Тип БП</span>${segHtml('eui','psu_type',e.psu_type,[['din','DIN-рейка'],['ip20','IP20'],['ip67','IP67']])}</div>
          </div>` : `<div class="wiz-form">
            ${[['sock','Розетки 16А'],['sw1','Выкл. 1-кл.'],['sw2','Выкл. 2-кл.'],['f1','Рамки 1 пост'],['f2','Рамки 2 поста']].map(([k,l]) => `<div class="field"><label>${l}</label><input type="number" min="0" value="${e[k]}" data-win="eui|${k}"></div>`).join('')}
            <div class="opt-grp"><span class="opt-lbl">Цвет</span>${segHtml('eui','color',e.color,[['white','Белый'],['black','Чёрный'],['beige','Шампань']])}</div>
          </div>`}
        </section>
        ${renderKitCards(data.kits)}`;
    } else if (id === 'sec') {
      const s = state.sec;
      const data = await api('/api/wiz/sec', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(s) });
      m.innerHTML = `${hdr('АПС, ОС и СКУД (Болид / Рубеж / PERCo)', 'Расчёт АКБ по СП 484 и кабеля FRLS Паритет')}
        <div class="kpi-grid">
          <div class="kpi"><div class="kpi-lbl">Ёмкость АКБ (СП 484)</div><div class="kpi-val">${data.akb_ah} А·ч</div></div>
          <div class="kpi"><div class="kpi-lbl">Кабель FRLS (оценка)</div><div class="kpi-val">${data.cable_m} м</div></div>
          <div class="kpi"><div class="kpi-lbl">Дверей СКУД</div><div class="kpi-val">${s.doors}</div></div>
          <div class="kpi"><div class="kpi-lbl">Систем</div><div class="kpi-val">${data.kits.length}</div></div>
        </div>
        <section class="panel"><div class="wiz-form">
          ${[['smoke','Дымовых ИП'],['mcp','Ручных ИПР'],['doors','Дверей СКУД'],['turnstiles','Турникетов'],['sounders','Оповещателей']].map(([k,l]) => `<div class="field"><label>${l}</label><input type="number" min="0" value="${s[k]}" data-win="sec|${k}"></div>`).join('')}
        </div></section>
        ${renderKitCards(data.kits)}`;
    } else if (id === 'net') {
      const n = state.net;
      const data = await api('/api/wiz/net', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(n) });
      m.innerHTML = `${hdr('Пром. Ethernet и Телемеханика', 'Moxa, Kyland, Энергосервис (ЭНИП-2/ЭНМВ-1/ЭНКС-3) + БП Mean Well DIN')}
        <section class="panel">
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:12px">
            ${segHtml('net','tab',n.tab,[['eth','Ethernet / RS-485'],['tm','Телемеханика (ЭНИП-2)']])}
            <div class="opt-grp"><span class="opt-lbl">БП =24 В</span>${segHtml('net','psu_brand',n.psu_brand,[['mw','Mean Well'],['rf','ОВЕН/EKF']])}</div>
          </div>
          ${n.tab === 'eth' ? `<div class="wiz-opts" style="margin-top:0">
            <div class="field" style="width:96px"><label>RJ45</label><input type="number" min="1" value="${n.rj45}" data-win="net|rj45"></div>
            <div class="field" style="width:96px"><label>SFP</label><input type="number" min="0" value="${n.sfp}" data-win="net|sfp"></div>
            <div class="opt-grp"><span class="opt-lbl">Управление</span>${segHtml('net','mgmt',n.mgmt,[['unmanaged','Неупр.'],['managed','Упр. L2/L3']])}</div>
            <div class="opt-grp"><span class="opt-lbl">COM→Eth</span>${segHtml('net','ser_mode',n.ser_mode,[['none','Нет'],['nport','NPort'],['mgate','MGate']])}</div>
            <label class="chk"><input type="checkbox" data-wchk="net|poe"${n.poe?' checked':''}>PoE</label>
            <label class="chk"><input type="checkbox" data-wchk="net|add_psu"${n.add_psu?' checked':''}>+ БП</label>
          </div>` : `<div class="wiz-opts" style="margin-top:0">
            <div class="field" style="width:110px"><label>Фидеров</label><input type="number" min="1" value="${n.feeders}" data-win="net|feeders"></div>
            <div class="field" style="width:110px"><label>ТС (DI)</label><input type="number" min="0" value="${n.tm_di}" data-win="net|tm_di"></div>
            <div class="field" style="width:110px"><label>ТУ (DO)</label><input type="number" min="0" value="${n.tm_do}" data-win="net|tm_do"></div>
            <div class="opt-grp"><span class="opt-lbl">Коммутатор</span>${segHtml('net','tm_switch',n.tm_switch,[['mx','Moxa'],['ky','Kyland']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Протокол</span>${segHtml('net','proto',n.proto,[['104','МЭК 104'],['61850','МЭК 61850']])}</div>
          </div>`}
        </section>
        ${renderKitCards(data.kits)}`;
    }
  }

  /* ---------- Item Detail Modal ---------- */
  async function openDetail(brand, sku) {
    const dlg = $('#detailDlg');
    $('#detailTitle').textContent = `${sku}`;
    $('#detailBody').innerHTML = '<div class="loading-row">Загрузка карточки…</div>';
    if (!dlg.open) dlg.showModal();
    const d = await api(`/api/items/${encodeURIComponent(brand)}/${encodeURIComponent(sku)}`);
    const it = d.item;
    $('#detailTitle').innerHTML = `${brandBadge(it.b)} <span class="mono">${esc(it.s)}</span>`;

    const attrs = Object.entries(it.a || {}).map(([k, v]) => `<tr><th>${esc(k)}</th><td>${esc(v)}</td></tr>`).join('');
    const specs = (d.specs || []).map(p => `<tr><th>${esc(p.k)}</th><td>${esc(p.v)}</td></tr>`).join('');
    const ru = d.ru_supplier ? `
      <div class="ru-buy">
        <div class="row-gap"><strong>Где купить в РФ</strong><span class="tag ${d.ru_supplier.mode === 'official' ? 'ok' : 'warn'}">${esc(d.ru_supplier.badge)}</span></div>
        <p class="small muted" style="margin:0">${esc(d.ru_supplier.note)}</p>
        <div class="sup-links">${d.ru_supplier.dealers.map(dl => `<a href="${esc(dl.url)}" target="_blank" rel="noopener">${esc(dl.name)} (${esc(dl.city)}) ↗</a>`).join('')}</div>
        <div class="small muted" style="font-weight:600;margin-top:4px">Поиск артикула ${esc(it.s)} на складах РФ</div>
        <div class="row-gap">${META.ru_aggregators.map(ag => `<a class="btn sm" href="${esc(ag.tpl.replace('{SKU}', encodeURIComponent(it.s)))}" target="_blank" rel="noopener">${esc(ag.name)} ↗</a>`).join('')}</div>
      </div>` : '';

    const acc = (d.prof_sections || []).map(sec => `
      <details style="margin-top:8px"><summary style="cursor:pointer;font-weight:600;padding:6px 0">${esc(sec.title)} (${sec.items.length})</summary>
      <table class="kv-tbl">${sec.items.map(a => `<tr><td><span class="mono">${esc(a.s)}</span> — ${esc(a.n)}</td><td class="num" style="width:120px">${rub(a.p)}</td></tr>`).join('')}</table></details>
    `).join('');

    $('#detailBody').innerHTML = `
      <div style="font-size:16px;font-weight:600;margin-bottom:8px">${esc(it.n)}</div>
      <div class="row-gap" style="margin-bottom:12px">
        <strong style="font-size:20px" class="mono">${rub(it.p)}</strong>
        <span class="small muted">${esc(d.price_src)}</span>
        ${it.u ? `<a class="btn sm" href="${esc(it.u)}" target="_blank" rel="noopener">Открыть на сайте ↗</a>` : ''}
        <button type="button" class="btn sm primary" id="dlgAddSpec">＋ В спецификацию</button>
        <button type="button" class="btn sm" data-copy="${esc(it.s)}">Копировать арт.</button>
      </div>
      ${ru}
      ${attrs ? `<h4 style="margin:14px 0 4px">Атрибуты</h4><table class="kv-tbl">${attrs}</table>` : ''}
      ${specs ? `<h4 style="margin:14px 0 4px">Полные характеристики (${esc(d.specs_src)})</h4><table class="kv-tbl">${specs}</table>` : ''}
      ${acc ? `<h4 style="margin:14px 0 4px">Совместимые аксессуары</h4>${acc}` : ''}
    `;
    $('#dlgAddSpec').onclick = () => {
      addToSpec({ b: it.b, s: it.s, n: it.n, q: 1, p: it.p, u: it.u || '', role: '' });
      toast(`Добавлено: ${it.s}`);
    };
  }

  /* ---------- Info Dialog ---------- */
  function renderInfo() {
    const t = state.infoTab;
    document.querySelectorAll('#infoTabs .tab').forEach(b => b.classList.toggle('on', b.dataset.itab === t));
    const body = $('#infoBody');
    if (t === 'suppliers') {
      const aggr = META.ru_aggregators.map(a => `<a class="btn sm" href="${esc(a.tpl.replace('{SKU}', ''))}" target="_blank" rel="noopener">${esc(a.name)} ↗</a>`).join('');
      const cards = Object.entries(META.ru_suppliers).map(([bid, s]) => `
        <div class="sup-card">
          <div class="row-gap" style="justify-content:space-between">${brandBadge(bid)}<span class="tag ${s.mode === 'official' ? 'ok' : 'warn'}">${esc(s.badge)}</span></div>
          <p class="small muted" style="margin:0">${esc(s.note)}</p>
          <div class="sup-links">${s.dealers.map(dl => `<a href="${esc(dl.url)}" target="_blank" rel="noopener">${esc(dl.name)} (${esc(dl.city)}) ↗</a>`).join('')}</div>
        </div>
      `).join('');
      body.innerHTML = `<div class="row-gap" style="margin-bottom:8px"><span class="small muted">Агрегаторы наличия:</span>${aggr}</div><div class="sup-grid">${cards}</div>`;
    } else if (t === 'brands') {
      const rows = META.brands.map(b => `<tr><td>${brandBadge(b.id)}</td><td>${esc(b.price_src)}</td><td class="num">${nf.format(b.count)}</td><td><button type="button" class="btn sm" data-jumpbrand="${b.id}">Показать</button></td></tr>`).join('');
      body.innerHTML = `<table class="data"><thead><tr><th>Бренд</th><th>Источник цен</th><th class="num">Позиций</th><th></th></tr></thead><tbody>${rows}</tbody></table>`;
    } else if (t === 'profile') {
      const list = getProfiles();
      const cur = activeProfId();
      body.innerHTML = `
        <p class="small muted">Несколько пользователей могут работать с одним сервером ConfRust: профили, спецификации и избранное изолированы в браузере каждого пользователя.</p>
        <div class="row-gap" style="margin:10px 0">
          <input id="newProfName" type="text" placeholder="Имя нового профиля" style="height:32px;padding:0 10px;border:1px solid var(--line);border-radius:var(--r-md);background:var(--surface-2)">
          <button type="button" class="btn sm primary" id="createProfBtn">Создать</button>
          <button type="button" class="btn sm" id="guestProfBtn">${cur === '__guest__' ? 'Выйти из гостевого' : 'Гостевой режим'}</button>
        </div>
        <table class="data"><tbody>
          <tr><td><strong>Общий</strong></td><td class="num">${cur === 'default' ? '<span class="tag ok">Активен</span>' : '<button type="button" class="btn sm" data-swprof="default">Выбрать</button>'}</td></tr>
          ${list.map(p => `<tr><td>${esc(p.name)}</td><td class="num">${cur === p.id ? '<span class="tag ok">Активен</span>' : `<button type="button" class="btn sm" data-swprof="${esc(p.id)}">Выбрать</button>`} <button type="button" class="btn sm danger" data-delprof="${esc(p.id)}">×</button></td></tr>`).join('')}
        </tbody></table>`;
      $('#createProfBtn').onclick = () => {
        const name = ($('#newProfName').value || '').trim();
        if (!name) return;
        const id = 'p_' + Date.now();
        const l = getProfiles(); l.push({ id, name });
        localStorage.setItem(PROFILES_LIST_KEY, JSON.stringify(l));
        sessionStorage.removeItem('confrust-guest');
        localStorage.setItem(PROFILE_KEY, id);
        reloadProfileState(); renderInfo();
      };
      $('#guestProfBtn').onclick = () => {
        if (activeProfId() === '__guest__') sessionStorage.removeItem('confrust-guest');
        else sessionStorage.setItem('confrust-guest', '1');
        reloadProfileState(); renderInfo();
      };
    } else if (t === 'server') {
      body.innerHTML = `<table class="kv-tbl">
        <tr><th>Движок</th><td>ConfRust v${esc(META.engine_version)} (Rust + Axum + Tokio)</td></tr>
        <tr><th>Каталог</th><td>v${esc(META.data_version)} (${esc(META.date)})</td></tr>
        <tr><th>Позиций / с ценой</th><td>${nf.format(META.totals.items)} / ${nf.format(META.totals.priced)}</td></tr>
        <tr><th>Брендов / разделов</th><td>${META.totals.brands} / ${META.totals.cats}</td></tr>
        <tr><th>Аксессуаров / профилей</th><td>${nf.format(META.totals.acc)} / ${nf.format(META.totals.prof)}</td></tr>
        <tr><th>Индексация при старте</th><td>${META.load_ms} мс</td></tr>
        <tr><th>Файл базы</th><td class="mono small">${esc(META.source)}</td></tr>
      </table>`;
    } else {
      body.innerHTML = `<table class="kv-tbl">
        <tr><th><kbd>Ctrl+K</kbd></th><td>Быстрый переход</td></tr>
        <tr><th><kbd>/</kbd></th><td>Фокус в поиск</td></tr>
        <tr><th><kbd>Alt+0</kbd></th><td>Каталог</td></tr>
        <tr><th><kbd>Alt+1…9, L, B, N</kbd></th><td>12 инженерных конфигураторов</td></tr>
        <tr><th><kbd>Alt+F</kbd> / <kbd>Alt+C</kbd></th><td>Избранное / Сравнение</td></tr>
        <tr><th><kbd>Alt+T</kbd></th><td>Светлая / тёмная тема</td></tr>
      </table>`;
    }
  }

  /* ---------- Command Palette ---------- */
  function openCmd() {
    const dlg = $('#cmdDlg');
    $('#cmdInput').value = '';
    renderCmdList('');
    if (!dlg.open) dlg.showModal();
    $('#cmdInput').focus();
  }
  function renderCmdList(q) {
    const ql = (q || '').trim().toLowerCase();
    const items = [
      ...WIZARDS.map(w => ({ label: w.title, meta: w.key, act: () => navigate(w.id) })),
      ...META.cats.filter(c => c.count > 0).map(c => ({ label: c.name, meta: `${nf.format(c.count)} поз.`, act: () => { state.cat = c.id; state.brand = ''; state.series = ''; state.filters = {}; state.q = ''; $('#globalSearch').value = ''; navigate('catalog'); } })),
      ...META.brands.map(b => ({ label: `Бренд: ${b.name}`, meta: `${nf.format(b.count)} поз.`, act: () => { state.brand = b.id; state.cat = 'all'; state.q = ''; navigate('catalog'); } })),
    ].filter(x => !ql || x.label.toLowerCase().includes(ql)).slice(0, 20);
    $('#cmdList').innerHTML = items.map((x, i) => `<button type="button" class="cmd-item${i === 0 ? ' sel' : ''}" data-cmdi="${i}"><span>${esc(x.label)}</span><span class="small muted mono">${esc(x.meta)}</span></button>`).join('');
    $('#cmdList').querySelectorAll('[data-cmdi]').forEach((el, i) => {
      el.onclick = () => { $('#cmdDlg').close(); items[i].act(); };
    });
  }

  /* ---------- Router & Main Render ---------- */
  async function render() {
    renderSidebar();
    try {
      if (state.view === 'catalog') await renderCatalog();
      else if (state.view === 'favs') renderFavs();
      else if (state.view === 'cmp') renderCompare();
      else await renderWizard(state.view);
    } catch (e) {
      $('#mainView').innerHTML = `<div class="panel empty-row">Ошибка запроса к Rust-серверу: ${esc(e.message)}</div>`;
    }
  }

  function navigate(view) {
    state.view = view;
    $('#sidebar').classList.remove('open');
    $('#backdrop').hidden = true;
    location.hash = '#' + view;
    render();
  }

  /* ---------- Events ---------- */
  let searchTimer = null;
  $('#globalSearch').addEventListener('input', e => {
    const val = e.target.value;
    $('#searchClear').hidden = !val;
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => {
      state.q = val.trim();
      state.page = 1;
      state.view = 'catalog';
      render();
    }, 120);
  });
  $('#searchClear').onclick = () => {
    $('#globalSearch').value = '';
    $('#searchClear').hidden = true;
    state.q = '';
    state.page = 1;
    render();
  };
  $('#catFilter').addEventListener('input', renderSidebar);
  $('#themeBtn').onclick = () => {
    const dark = document.documentElement.classList.toggle('dark');
    try { localStorage.setItem('confrust-theme', dark ? 'dark' : 'light'); } catch {}
  };
  $('#cmdBtn').onclick = openCmd;
  $('#cmdInput').addEventListener('input', e => renderCmdList(e.target.value));
  $('#favNavBtn').onclick = () => navigate('favs');
  $('#cmpNavBtn').onclick = () => navigate('cmp');
  $('#brandHome').onclick = e => { e.preventDefault(); state.q = ''; $('#globalSearch').value = ''; navigate('catalog'); };
  $('#infoBtn').onclick = () => { state.infoTab = 'suppliers'; renderInfo(); $('#infoDlg').showModal(); };
  $('#profileBtn').onclick = () => { state.infoTab = 'profile'; renderInfo(); $('#infoDlg').showModal(); };
  $('#sideToggle').onclick = () => { $('#sidebar').classList.add('open'); $('#backdrop').hidden = false; };
  $('#specToggle').onclick = () => {
    if (window.innerWidth <= 1180) { $('#specPanel').classList.toggle('open'); $('#backdrop').hidden = !$('#specPanel').classList.contains('open'); }
  };
  $('#specClose').onclick = () => { $('#specPanel').classList.remove('open'); $('#backdrop').hidden = true; };
  $('#backdrop').onclick = () => { $('#sidebar').classList.remove('open'); $('#specPanel').classList.remove('open'); $('#backdrop').hidden = true; };

  $('#specMult').addEventListener('change', e => {
    specMult = Math.max(0.1, Number(e.target.value) || 1);
    saveJson('mult', specMult);
    renderSpec();
  });
  $('#clearSpecBtn').onclick = () => { spec = []; saveJson('spec', spec); renderSpec(); toast('Спецификация очищена'); };
  $('#copyTsvBtn').onclick = async () => {
    if (!spec.length) return;
    const tsv = ['Бренд\tАртикул\tНаименование\tКол-во\tЦена\tСумма\tСсылка',
      ...spec.map(r => `${BRAND_MAP[r.b]?.name || r.b}\t${r.s}\t${r.n}\t${r.q}\t${r.p != null ? (r.p * specMult).toFixed(2) : ''}\t${r.p != null ? (r.p * specMult * r.q).toFixed(2) : ''}\t${r.u || ''}`)
    ].join('\n');
    await navigator.clipboard.writeText(tsv);
    toast('Скопировано для Excel (TSV)');
  };
  $('#exportXlsxBtn').onclick = async () => {
    if (!spec.length) { toast('Добавьте позиции в спецификацию'); return; }
    const res = await fetch('/api/export/xlsx', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ title: 'ConfRust', mult: specMult, rows: spec }),
    });
    if (!res.ok) { toast('Ошибка экспорта .xlsx'); return; }
    const blob = await res.blob();
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = 'confrust_spec.xlsx';
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1500);
    toast('Файл .xlsx сформирован на Rust');
  };

  $('#bulkOpenBtn').onclick = () => { $('#bulkResult').innerHTML = ''; $('#bulkAddBtn').hidden = true; $('#bulkDlg').showModal(); };
  $('#bulkRunBtn').onclick = async () => {
    const data = await api('/api/lookup/bulk', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ text: $('#bulkText').value }) });
    BULK_HITS = data.rows.filter(r => r.item);
    $('#bulkAddBtn').hidden = !BULK_HITS.length;
    $('#bulkResult').innerHTML = `<div class="small muted" style="margin-bottom:6px">Найдено: <b>${data.matched}</b>, не найдено: <b>${data.missing}</b> (${(data.took_us / 1000).toFixed(2)} мс)</div>
      <table class="kv-tbl">${data.rows.map(r => `<tr><td class="mono">${esc(r.query)}</td><td>${r.item ? esc(r.item.n) : '<span class="tag err">не найдено</span>'}</td><td class="num">${r.qty}</td></tr>`).join('')}</table>`;
  };
  $('#bulkAddBtn').onclick = () => {
    for (const r of BULK_HITS) addToSpec({ b: r.item.b, s: r.item.s, n: r.item.n, q: r.qty, p: r.item.p, u: r.item.u || '' });
    toast(`Добавлено позиций: ${BULK_HITS.length}`);
    $('#bulkDlg').close();
  };

  document.addEventListener('click', e => {
    const el = e.target.closest('button, a');
    if (!el) return;
    const ds = el.dataset;
    if (ds.close) { document.getElementById(ds.close)?.close(); return; }
    if (ds.view) { navigate(ds.view); return; }
    if (ds.fam) {
      if (state.openFams.has(ds.fam)) state.openFams.delete(ds.fam); else state.openFams.add(ds.fam);
      renderSidebar(); return;
    }
    if (ds.cat) {
      state.cat = ds.cat; state.brand = ''; state.series = ''; state.filters = {}; state.page = 1; state.q = ''; $('#globalSearch').value = '';
      navigate('catalog'); return;
    }
    if (ds.brand) { state.brand = state.brand === ds.brand ? '' : ds.brand; state.page = 1; render(); return; }
    if (ds.series) { state.series = state.series === ds.series ? '' : ds.series; state.page = 1; render(); return; }
    if (ds.pf) {
      const [k, v] = ds.pf.split('|');
      if (state.filters[k] === v) delete state.filters[k]; else state.filters[k] = v;
      state.page = 1; render(); return;
    }
    if ('clearfilters' in ds) { state.brand = ''; state.series = ''; state.filters = {}; state.only_priced = false; state.hide_gone = false; state.page = 1; render(); return; }
    if (ds.pg) { state.page = Math.max(1, parseInt(ds.pg, 10)); render(); $('#mainView').scrollTop = 0; return; }
    if (ds.copy) { navigator.clipboard?.writeText(ds.copy); toast(`Скопирован артикул: ${ds.copy}`); return; }
    if (ds.open) { const [b, s] = ds.open.split('|'); openDetail(b, s); return; }
    if (ds.add) {
      const it = LAST_ITEMS.find(x => x.id === Number(ds.add));
      if (it) { addToSpec({ b: it.b, s: it.s, n: it.n, q: 1, p: it.p, u: it.u || '' }); toast(`Добавлено: ${it.s}`); }
      return;
    }
    if (ds.fav) {
      const it = LAST_ITEMS.find(x => x.id === Number(ds.fav));
      if (it) {
        const i = favs.findIndex(f => f.b === it.b && f.s === it.s);
        if (i >= 0) favs.splice(i, 1); else favs.unshift({ b: it.b, s: it.s, n: it.n, p: it.p, u: it.u || '' });
        saveJson('favs', favs); updateCounters(); render();
      }
      return;
    }
    if (ds.favadd != null) { const it = favs[Number(ds.favadd)]; if (it) { addToSpec({ ...it, q: 1 }); toast(`Добавлено: ${it.s}`); } return; }
    if (ds.favdel != null) { favs.splice(Number(ds.favdel), 1); saveJson('favs', favs); updateCounters(); renderFavs(); return; }
    if (ds.cmp) {
      const it = LAST_ITEMS.find(x => x.id === Number(ds.cmp));
      if (it) {
        const i = cmp.findIndex(c => c.b === it.b && c.s === it.s);
        if (i >= 0) cmp.splice(i, 1);
        else if (cmp.length >= 4) toast('Максимум 4 позиции в сравнении');
        else cmp.push(it);
        saveJson('cmp', cmp); updateCounters(); render();
      }
      return;
    }
    if (ds.cmpdel != null) { cmp.splice(Number(ds.cmpdel), 1); saveJson('cmp', cmp); updateCounters(); renderCompare(); return; }
    if (ds.sdel != null) { spec.splice(Number(ds.sdel), 1); saveJson('spec', spec); renderSpec(); return; }
    if (ds.sstep) {
      const [i, d] = ds.sstep.split('|').map(Number);
      if (spec[i]) { spec[i].q = Math.max(1, spec[i].q + d); saveJson('spec', spec); renderSpec(); }
      return;
    }
    if (ds.addkit) {
      const k = LAST_KITS.get(ds.addkit);
      if (k) { for (const r of k.bom) addToSpec(r); toast(`Комплект «${k.title}» добавлен (${k.bom.length} поз.)`); }
      return;
    }
    if (ds.copykit) {
      const k = LAST_KITS.get(ds.copykit);
      if (k) {
        const txt = `${k.title}\n` + k.bom.map(r => `${r.q}× ${r.s} — ${r.n}${r.p != null ? ` (${rub(r.p * r.q)})` : ''}`).join('\n');
        navigator.clipboard?.writeText(txt); toast('Комплект скопирован');
      }
      return;
    }
    if (ds.seg) {
      const [st, k, v] = ds.seg.split('|');
      const numVal = ['res', 'led_v', 'strips', 'cur'].includes(k) && !isNaN(Number(v)) ? Number(v) : v;
      state[st][k] = numVal;
      render(); return;
    }
    if (ds.itab) { state.infoTab = ds.itab; renderInfo(); return; }
    if (ds.jumpbrand) { state.brand = ds.jumpbrand; state.cat = 'all'; state.q = ''; $('#infoDlg').close(); navigate('catalog'); return; }
    if (ds.swprof) { sessionStorage.removeItem('confrust-guest'); localStorage.setItem(PROFILE_KEY, ds.swprof); reloadProfileState(); renderInfo(); return; }
    if (ds.delprof) {
      const l = getProfiles().filter(p => p.id !== ds.delprof);
      localStorage.setItem(PROFILES_LIST_KEY, JSON.stringify(l));
      if (activeProfId() === ds.delprof) localStorage.setItem(PROFILE_KEY, 'default');
      reloadProfileState(); renderInfo(); return;
    }
  });

  document.addEventListener('change', e => {
    const t = e.target;
    if (t.id === 'chkPriced') { state.only_priced = t.checked; state.page = 1; render(); return; }
    if (t.id === 'chkHideGone') { state.hide_gone = t.checked; state.page = 1; render(); return; }
    if (t.id === 'sortSel') { state.sort = t.value; state.page = 1; render(); return; }
    if (t.dataset.sqty != null) {
      const i = Number(t.dataset.sqty);
      if (spec[i]) { spec[i].q = Math.max(1, parseInt(t.value, 10) || 1); saveJson('spec', spec); renderSpec(); }
      return;
    }
    if (t.dataset.wchk) {
      const [st, k] = t.dataset.wchk.split('|');
      state[st][k] = t.checked; render(); return;
    }
    if (t.dataset.win) {
      const [st, k] = t.dataset.win.split('|');
      state[st][k] = parseFloat(String(t.value).replace(',', '.')) || 0; render(); return;
    }
  });

  document.addEventListener('keydown', e => {
    if ((e.ctrlKey || e.metaKey) && e.code === 'KeyK') { e.preventDefault(); openCmd(); return; }
    if (e.key === '/' && !['INPUT', 'TEXTAREA'].includes(document.activeElement?.tagName)) { e.preventDefault(); $('#globalSearch').focus(); return; }
    if (e.altKey) {
      const map = { Digit0: 'catalog', Digit1: 'signals', Digit2: 'owen_plc', Digit3: 'drive', Digit4: 'board', Digit5: 'cable', Digit6: 'busbar', Digit7: 'cabinet', Digit8: 'calcs', Digit9: 'meter', KeyL: 'eui', KeyB: 'sec', KeyN: 'net', KeyF: 'favs', KeyC: 'cmp' };
      if (map[e.code]) { e.preventDefault(); navigate(map[e.code]); return; }
      if (e.code === 'KeyT') { e.preventDefault(); $('#themeBtn').click(); return; }
    }
  });

  window.addEventListener('storage', () => reloadProfileState());

  async function boot() {
    META = await api('/api/meta');
    for (const b of META.brands) BRAND_MAP[b.id] = b;
    for (const c of META.cats) CAT_MAP[c.id] = c;
    $('#brandSub').textContent = `${META.totals.brands} бренда · ${nf.format(META.totals.items)} поз.`;
    reloadProfileState();
    const h = location.hash.slice(1);
    if (h && (WIZARDS.some(w => w.id === h) || ['catalog', 'favs', 'cmp'].includes(h))) state.view = h;
    await render();
  }

  boot().catch(err => {
    $('#mainView').innerHTML = `<div class="panel empty-row">Не удалось загрузить метаданные: ${esc(err.message)}</div>`;
  });
})();
