(() => {
  'use strict';

  const $ = s => document.querySelector(s);
  const esc = s => String(s == null ? '' : s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  const nf = new Intl.NumberFormat('ru-RU');
  const dec = v => String(v).replace('.', ',');

  const WIZARDS = [
    { id: 'signals', title: 'Сигналы ПЛК', short: 'Сигналы', dot: 'r', key: 'Alt+1' },
    { id: 'owen_plc', title: 'ПЛК ОВЕН', short: 'ПЛК ОВЕН', dot: 'o', key: 'Alt+2' },
    { id: 'drive', title: 'Привод / ПЧ', short: 'Привод', dot: 'v', key: 'Alt+3' },
    { id: 'board', title: 'Щит ЩР', short: 'Щит ЩР', dot: 'i', key: 'Alt+4' },
    { id: 'cable', title: 'Кабель', short: 'Кабель', dot: 'y', key: 'Alt+5' },
    { id: 'busbar', title: 'Шины Cu/Al', short: 'Шины', dot: 't', key: 'Alt+6' },
    { id: 'cabinet', title: 'Шкаф НКУ', short: 'Шкаф НКУ', dot: 'p', key: 'Alt+7' },
    { id: 'calcs', title: 'Калькуляторы', short: 'Кальк.', dot: 'f', key: 'Alt+8' },
    { id: 'meter', title: 'Учёт и АВР', short: 'Учёт/АВР', dot: 'q', key: 'Alt+9' },
    { id: 'eui', title: 'ЭУИ и LED', short: 'ЭУИ/LED', dot: 'wk', key: 'Alt+L' },
    { id: 'sec', title: 'АПС / СКУД', short: 'АПС/СКУД', dot: 'rb', key: 'Alt+B' },
    { id: 'net', title: 'Сети / ТМ', short: 'Сети/ТМ', dot: 'mx', key: 'Alt+N' },
    { id: 'analogs', title: 'Подбор аналогов РФ', short: 'Аналоги РФ', dot: 'k', key: 'Alt+A' },
    { id: 'layout', title: 'Компоновка шкафа 2D / 3D', short: 'Эскиз 2D / 3D', dot: 'p', key: 'Alt+G' },
    { id: 'sld', title: 'Однолинейная схема ГОСТ', short: 'Схема 1-лин.', dot: 'k', key: 'Alt+S' },
    { id: 'avr', title: 'АВР 2/3 ввода и ДГУ', short: 'АВР / ДГУ', dot: 'hy', key: 'Alt+V' },
    { id: 'selectivity', title: 'Селективность и ВТХ', short: 'ВТХ / Селект.', dot: 'lg', key: 'Alt+E' },
    { id: 'cablesched', title: 'Кабельный журнал ГОСТ', short: 'Каб. журнал', dot: 'y', key: 'Alt+J' },
    { id: 'wiring', title: 'Монтаж Э4, Бирки и Паспорт НКУ', short: 'Э4 / Бирки', dot: 't', key: 'Alt+W' },
    { id: 'lighting', title: 'Освещённость СП 52.13330', short: 'Освещение', dot: 'sv', key: 'Alt+O' },
    { id: 'grounding', title: 'Заземление и молниезащита (ПУЭ-7)', short: 'Заземление', dot: 'zz', key: 'Alt+Z' },
    { id: 'heating', title: 'Электрообогрев труб (ССТ / Теплолюкс)', short: 'Обогрев', dot: 'tl', key: 'Alt+H' },
    { id: 'terminals', title: 'Конфигуратор клемм DIN', short: 'Клеммы DIN', dot: 'cw', key: 'Alt+K' },
    { id: 'ups', title: 'ИБП и стабилизаторы питания', short: 'ИБП / Стаб.', dot: 'sl', key: 'Alt+U' },
    { id: 'hvac', title: 'Шкаф вентиляции и ИТП (HVAC)', short: 'Вент. / ИТП', dot: 'o', key: 'Alt+X' },
    { id: 'tkp', title: 'Совместное ТКП под процесс', short: 'ТКП / LAN', dot: 'td', key: 'Alt+P' },
  ];
  const WIZARD_GROUPS = [
    { id: 'asu', title: 'АСУ ТП и ПЛК', ids: ['signals', 'owen_plc', 'drive', 'hvac', 'net', 'sec'] },
    { id: 'nku', title: 'Электрика и НКУ', ids: ['board', 'cabinet', 'avr', 'ups', 'selectivity', 'terminals', 'meter', 'eui'] },
    { id: 'calc', title: 'Инженерные расчёты', ids: ['cable', 'busbar', 'lighting', 'grounding', 'heating', 'calcs'] },
    { id: 'docs', title: 'Документация и КП', ids: ['layout', 'sld', 'cablesched', 'wiring', 'analogs', 'tkp'] },
  ];
  const WIZ_MAP = Object.fromEntries(WIZARDS.map(w => [w.id, w]));

  const SIG_PRESETS = [
    { id: '60di', lbl: '60 DI', v: { di: 60, do: 0, ai: 0, ait: 0, ao: 0, fdi: 0 } },
    { id: 'std', lbl: 'Щит 24DI/16DO/8AI', v: { di: 24, do: 16, ai: 8, ait: 4, ao: 2, fdi: 0 } },
    { id: 'ctp', lbl: 'ЦТП / ИТП', v: { di: 16, do: 12, ai: 6, ait: 8, ao: 4, fdi: 2 } },
    { id: 'big', lbl: 'Крупный объект', v: { di: 120, do: 64, ai: 32, ait: 16, ao: 8, fdi: 4 } },
  ];
  const OPLC_PRESETS = [
    { id: 'small', lbl: 'ПР компакт', v: { kind: 'pr', di: 8, do: 6, ai: 2, ao: 0, fdi: 0, eth: false, rs485: true } },
    { id: 'std210', lbl: 'ПЛК210 Ethernet', v: { kind: 'plc', di: 24, do: 16, ai: 4, ao: 2, fdi: 2, eth: true, rs485: true } },
    { id: 'web', lbl: 'С Web-визуал.', v: { kind: 'all', di: 12, do: 8, ai: 0, ao: 0, fdi: 0, eth: true, web: true, rs485: false } },
  ];
  const DRV_KW_PRESETS = [0.75, 1.5, 2.2, 4, 5.5, 7.5, 11, 15, 22, 30, 45, 55, 75, 110];
  const BRD_PRESETS = [
    { id: 'apt', lbl: 'Квартира 1Ф', v: { phs: '1p', in_cur: 40, rcd: true, uzo_leak: 30, spd: false, l16: 6, l10: 3, l3p: 0, avdt: 2, spare: 25 } },
    { id: 'house', lbl: 'Дом 3Ф 15 кВт', v: { phs: '3p', in_cur: 25, rcd: true, uzo_leak: 30, spd: true, l16: 8, l10: 5, l3p: 2, avdt: 3, spare: 25 } },
    { id: 'office', lbl: 'Офис 3Ф', v: { phs: '3p', in_cur: 63, rcd: true, uzo_leak: 30, spd: true, l16: 12, l10: 6, l3p: 2, avdt: 2, spare: 30 } },
    { id: 'light', lbl: 'Щит освещения', v: { phs: '3p', in_cur: 32, rcd: true, uzo_leak: 100, spd: false, l16: 2, l10: 10, l3p: 0, avdt: 0, spare: 20 } },
  ];
  const CBL_PRESETS = [
    { id: 'p15', lbl: '15 кВт / 35 м', v: { purpose: 'power', mode: 'kw', phs: '3p', kw: 15, u: 400, len: 35, mat: 'cu', fire: 'ls' } },
    { id: 'p50', lbl: '50 кВт / 80 м Al', v: { purpose: 'power', mode: 'kw', phs: '3p', kw: 50, u: 400, len: 80, mat: 'al', armor: true, lay: 'ground' } },
    { id: 'ctrl', lbl: 'КИП 7×1.5', v: { purpose: 'ctrl', ctrl_cores: 7, ctrl_s: 1.5, screen: true, len: 50, u: 24 } },
    { id: 'rs', lbl: 'RS-485 120 м', v: { purpose: 'rs485', ctrl_cores: 2, len: 120, screen: true } },
    { id: 'fr', lbl: 'АПС FRLS 2×2×0.75', v: { purpose: 'fire', ctrl_cores: 4, ctrl_s: 0.75, screen: true, len: 150 } },
  ];
  const MTR_PRESETS = [
    { id: 'flat', lbl: '1Ф 40А квартира', v: { phs: '1p', cur: 40, tariff: 'multi', rs485: false, avr: 'none' } },
    { id: 'house', lbl: '3Ф 25А + ПЭФ', v: { phs: '3p', cur: 25, tariff: 'multi', rs485: true, avr: 'pef' } },
    { id: 'obj', lbl: '3Ф 160А (ТТ) + АВР', v: { phs: '3p', cur: 160, tariff: 'multi', rs485: true, avr: 'avr' } },
  ];
  const LED_PRESETS = [
    { id: 'niche', lbl: 'Ниша 10 м (12 В)', v: { tab: 'led', led_len: 10, led_wpm: 9.6, led_v: 12, psu_type: 'ip20' } },
    { id: 'ceil', lbl: 'Потолок 25 м (24 В)', v: { tab: 'led', led_len: 25, led_wpm: 14.4, led_v: 24, psu_type: 'din' } },
    { id: 'facade', lbl: 'Фасад 20 м (IP67)', v: { tab: 'led', led_len: 20, led_wpm: 19.2, led_v: 24, psu_type: 'ip67', led_dim: 'dali' } },
  ];
  const EUI_PRESETS = [
    { id: '1k', lbl: '1-комн. кв.', v: { tab: 'eui', sock: 16, sock_usb: 2, sw1: 4, sw2: 1, sw_pass: 2, dim: 0, therm: 1, f1: 6, f2: 4, f3: 2, f4: 1 } },
    { id: 'off', lbl: 'Офис 5 мест', v: { tab: 'eui', sock: 20, sock_usb: 4, sw1: 3, sw2: 2, sw_pass: 0, dim: 0, therm: 0, f1: 4, f2: 6, f3: 2, f4: 1 } },
    { id: 'garage', lbl: 'Гараж (накладн.)', v: { tab: 'eui', mount: 'out', sock: 6, sock_usb: 0, sw1: 2, sw2: 1, sw_pass: 0, dim: 0, therm: 0, f1: 0, f2: 0, f3: 0, f4: 0 } },
  ];
  const SEC_PRESETS = [
    { id: 'shop', lbl: 'Магазин / офис', v: { smoke: 20, mcp: 2, os_zones: 6, doors: 2, turnstiles: 0, sounders: 4, pwr_v: 12 } },
    { id: 'plant', lbl: 'Цеха + КПП', v: { smoke: 80, mcp: 8, os_zones: 12, doors: 6, turnstiles: 2, sounders: 12, pwr_v: 24 } },
  ];
  const NET_PRESETS = [
    { id: 'scada', lbl: 'Шкаф АСУ (8×RJ45)', v: { tab: 'eth', rj45: 8, sfp: 2, speed: '100', mgmt: 'managed', ser_mode: 'mgate', ser_ports: 2 } },
    { id: 'cctv', lbl: 'Камеры PoE (1 Гбит)', v: { tab: 'eth', rj45: 8, sfp: 2, speed: '1000', mgmt: 'managed', poe: true, ser_mode: 'none', ser_ports: 0 } },
    { id: 'sub', lbl: 'Подстанция (ТМ)', v: { tab: 'tm', feeders: 8, tm_di: 48, tm_do: 16, proto: '104', tm_switch: 'ky', add_enmi: true } },
  ];
  const UPS_PRESETS = [
    { id: 'plc500', lbl: 'Шкаф ПЛК 500 Вт / 30 мин', v: { mode: 'ups_online', phases: '1P', load_w: 500, cos_phi: 0.85, surge_k: 1.2, autonomy_min: 30, reserve_pct: 25, dc_bus_v: 0, redundancy_n1: false, add_bypass: true } },
    { id: 'srv2500', lbl: 'АСУ / Сервер 2.5 кВт / 30 мин', v: { mode: 'ups_online', phases: '1P', load_w: 2500, cos_phi: 0.9, surge_k: 1.2, autonomy_min: 30, reserve_pct: 25, dc_bus_v: 0, redundancy_n1: false, add_bypass: true } },
    { id: 'boiler', lbl: 'Котельная 1.5 кВт / 60 мин (N+1)', v: { mode: 'ups_online', phases: '1P', load_w: 1500, cos_phi: 0.8, surge_k: 1.5, autonomy_min: 60, reserve_pct: 25, dc_bus_v: 0, redundancy_n1: true, add_bypass: true } },
    { id: 'ups3p', lbl: '3Ф 8 кВт / 15 мин', v: { mode: 'ups_online', phases: '3P', load_w: 8000, cos_phi: 0.85, surge_k: 1.25, autonomy_min: 15, reserve_pct: 25, dc_bus_v: 0, redundancy_n1: false, add_bypass: true } },
    { id: 'stab10', lbl: 'Стаб. ИнСтаб 3Ф 7.5 кВт', v: { mode: 'stab', phases: '3P', load_w: 7500, cos_phi: 0.85, surge_k: 1.3, autonomy_min: 0, reserve_pct: 25, dc_bus_v: 0, redundancy_n1: false, add_bypass: true } },
  ];
  const HVAC_PRESETS = [
    { id: 'pvu_w', lbl: 'ПВУ (водяной калорифер)', v: { system_type: 'vent_water', supply_kw: 4.0, supply_vfd: true, exhaust_kw: 2.2, exhaust_vfd: true, heater_kw: 15.0, has_recup: true, has_cooler: false, pump_reserve: false, has_heat_meter: false, fire_stop: true, modbus: true } },
    { id: 'pv_el', lbl: 'Приточка (электро ТЭН 18 кВт)', v: { system_type: 'vent_elec', supply_kw: 2.2, supply_vfd: true, exhaust_kw: 0, exhaust_vfd: false, heater_kw: 18.0, has_recup: false, has_cooler: false, pump_reserve: false, has_heat_meter: false, fire_stop: true, modbus: true } },
    { id: 'pvu_cool', lbl: 'ПВУ + рекуператор + холод', v: { system_type: 'vent_water', supply_kw: 7.5, supply_vfd: true, exhaust_kw: 5.5, exhaust_vfd: true, heater_kw: 20.0, has_recup: true, has_cooler: true, pump_reserve: false, has_heat_meter: false, fire_stop: true, modbus: true } },
    { id: 'itp', lbl: 'ИТП (2 насоса + теплосчётчик Взлёт)', v: { system_type: 'itp_heat', supply_kw: 3.0, supply_vfd: true, exhaust_kw: 1.5, exhaust_vfd: false, heater_kw: 0, has_recup: false, has_cooler: false, pump_reserve: true, has_heat_meter: true, fire_stop: false, modbus: true } },
  ];

  const PROFILE_KEY = 'confrust-active-profile';
  const PROFILES_LIST_KEY = 'confrust-profiles';
  const VMODE_KEY = 'confrust-vmode';
  const CUSTOM_PRICES_KEY = 'confrust-custom-prices';
  const SAVED_FILTERS_KEY = 'confrust-saved-filters';
  const CAT_PAGE_LIMIT = 40;
  const MAX_UNDO = 50;

  const BOM_SECTIONS = ['Ввод и учёт', 'Защита', 'АСУ ТП / ПЛК', 'Корпус и монтаж'];

  const STARTER_TEMPLATES = [
    {
      id: 'pump_owen',
      title: 'ШУ насосной (ОВЕН ПЛК210 + ПЧ 4 кВт)',
      badge: 'АСУ ТП + Привод',
      desc: 'Контроллер ОВЕН ПЛК210, модули I/O, БП =24 В, частотный преобразователь 4 кВт с вводным автоматом, клеммы DIN и шкаф IP54.',
      meta: '3Ф ~400 В · ПЛК210 + ПЧ 4 кВт · IP54',
    },
    {
      id: 'board_63a',
      title: 'ЩР 3Ф 63А (IEK/КЭАЗ + УЗО + учёт)',
      badge: 'Электрика ЩР',
      desc: 'Вводной автомат 3P C63, общее УЗО 4P 30 мА, УЗИП, отходящие линии C16/C10/3P/АВДТ, 3Ф счётчик с RS-485 и реле напряжения УЗМ.',
      meta: '3Ф ~400 В · 63 А · Учёт + УЗО + УЗИП',
    },
    {
      id: 'kip_exi',
      title: 'Щит КИП Exi (КонтрАвт + ПЛК + БП 24В)',
      badge: 'КИПиА Exi',
      desc: 'Барьеры искрозащиты КонтрАвт КА5000Ex (AI/DI/AO [Ex ia Ga]), ПЛК ОВЕН, резервный БП =24 В Mean Well, клеммы DIN и корпус IP65.',
      meta: '=24 В DC · [Ex ia Ga] · КонтрАвт + ПЛК',
    },
    {
      id: 'avr_100a',
      title: 'АВР 2 ввода 100А (сеть + ДГУ)',
      badge: 'АВР / ДГУ',
      desc: 'Схема АВР Сеть + ДГУ 100 А 3P, контроллер логики ПР200, ИБП цепей управления СКАТ-2400 DIN, вводные аппараты и шкаф НКУ IP54.',
      meta: '3Ф ~400 В · 100 А · Сеть + ДГУ + ИБП',
    },
  ];

  let META = null;
  const BRAND_MAP = {};
  const CAT_MAP = {};
  let LAST_ITEMS = [];
  let LAST_ACC_HITS = [];
  const LAST_KITS = new Map();
  let LAST_BULK_ROWS = [];
  let CUSTOM_PRICES = loadCustomPrices();
  let DLG_CTX = null; // { detail, accSel, qty, editingIdx, kspecQ }
  let activeWizAbort = null;
  let activeSearchAbort = null;
  let wizDebounce = null;
  let searchTimer = null;
  let toastTimer = null;
  let undoFn = null;
  let undoTimer = null;
  let active3dCtrl = null;
  let LAST_LAYOUT_DATA = null;
  let specUndoStack = [];
  let specRedoStack = [];
  let specGrouped = false;
  const collapsedSections = new Set();
  let editingPriceIdx = null;
  let roleFocusSnap = null;
  const selectedCatMap = new Map(); // "b|s" -> item
  let recentTools = [];
  let sideFilterQ = '';
  let cmdEntries = [];
  let cmdSelIdx = 0;
  let cmdSearchAbort = null;
  let cmdSearchTimer = null;
  let tplMode = 'replace';
  let catRangeOpen = {};
  let catExpParam = {};
  let catPFilter = {};
  let showZeroBrands = false;
  let moreParams = false;
  let projDrawerOpen = false;
  let projTab = 'local';
  let SHARED_PROJECTS = [];
  let SHARED_PRICES = {};
  let LAST_MIGRATE = null;
  let LAST_DIFF = null;
  let LAST_LAYOUT_SVG = '';
  let LAST_DOOR_SVG = '';
  let LAST_SLD_SVG = '';
  let LAST_AVR_SVG = '';
  let LAST_SEL_SVG = '';
  let LAST_LABELS_SVG = '';
  let LAST_LIGHT_SVG = '';
  let LAST_GND_SVG = '';
  let LAST_HEAT_SVG = '';
  let LAST_UPS_SVG = '';
  let LAST_HVAC_SVG = '';
  let LAST_ANALOGS = [];
  let LAST_AUDIT = null;
  let LAST_HINTS = [];
  let DISMISSED_HINTS = new Set();
  let hintsTimer = null;
  let justAddedKey = '';
  let TKP_STATE = { list: [], templates: [], activeId: '', activeSecId: '', detail: null, role: 'Электрика НКУ', tplPick: 'pump_avr', pollTimer: null, lastRev: 0, q: '', hits: [] };
  let tkpSearchTimer = null;
  let DOC_META = (() => { try { return JSON.parse(localStorage.getItem('confrust-doc-meta') || '{}') || {}; } catch { return {}; } })();
  let DOC_MODE = 'kp';
  let tkpCalc = { open: false, vatMode: 'with_vat', disc: 0, margin: 0, assembly: 0 };
  let LAST_SPEC_BASE_TOTAL = 0;
  let LAST_SPEC_UNPRICED = 0;
  let savedFilters = loadSavedFilters();
  let sfSaveOpen = false;
  let quickPeekKey = '';
  let quickPeekItem = null;
  let quickPeekAbort = null;
  let QUICK_PEEK_ANALOGS = [];

  const state = {
    view: 'catalog',
    cat: 'mccb',
    brand: '',
    series: '',
    q: '',
    qInCat: false,
    only_priced: false,
    hide_gone: false,
    issues_only: false,
    pmin: null,
    pmax: null,
    used_acc: '',
    sort: 'def',
    page: 1,
    listMode: (() => { try { return localStorage.getItem(VMODE_KEY) === 'table' ? 'table' : 'list'; } catch { return 'list'; } })(),
    filters: {},
    ranges: {},
    openFams: new Set(['plc', 'auto', 'drive', 'cab']),
    openWizGrps: new Set(['asu', 'nku', 'calc', 'docs']),
    sideTab: 'tools',
    sideTabManual: false,
    density: (() => { try { return localStorage.getItem('confrust-density') === 'compact' ? 'compact' : 'std'; } catch { return 'std'; } })(),
    cmpDiffOnly: false,
    infoTab: 'copyright',
    specQ: '',

    sig: { di: 60, do: 16, ai: 8, ait: 4, ao: 2, fdi: 0, res: 20, out: 'trans', max16: false, onboard: true, owen_arch: 'eth', regul_mode: 'r500', si_mode: 's1200', red: false, paz: false, group: 'all' },
    owen_plc: { kind: 'all', env: 'all', pwr: 'all', scr: 'all', out: 'all', di: 16, do: 8, ai: 2, ao: 0, fdi: 0, eth: true, rs485: true, rs2: false, web: false, expand: true, add_psu: true, add_pm: false },
    drive: { kw: 4, phs: '3Ф 380В', duty: 'norm', mode: 'vfd', coil: '230', rpm: 1500, add_cb: true, add_motor: false },
    board: { phs: '3p', in_type: 'mcb', in_cur: 32, rcd: true, uzo_leak: 30, spd: false, l16: 6, l10: 4, l3p: 1, avdt: 2, spare: 25 },
    cable: { purpose: 'power', mode: 'kw', phs: '3p', kw: 15, amp: 32, u: 400, cosphi: 0.85, len: 35, du_max: 3, mat: 'cu', lay: 'air', temp: 25, grp: 1, fire: 'ls', armor: false, flex: false, ctrl_cores: 7, ctrl_s: 1.5, screen: true },
    busbar: { cur: 630, mat: 'both', strips: 1, len: 3, kind: 'ac', orient: 'edge', paint: 'painted', temp: 35, phases: 4, ik_ka: 25 },
    cabinet: { src: 'fill', h: 600, w: 400, d: 200, mod18: 24, plc_mods: 6, drives: 0, mccb: 1, spare: 30, tol: 'fit', mat: 'all', ip: 'all', brand: '' },
    calcs: { p_mode: 'kw_to_i', p_phs: '3p', kw: 15, amp: 32, u: 400, cos: 0.85, eta: 0.92, du_phs: '3p', du_mat: 'cu', du_i: 32, du_u: 400, len: 50, s: 6, uk_kw: 100, uk_cos1: 0.78, cos2: 0.95, h: 1800, w: 800, d: 500, cab_mount: 'free', p_loss: 350, dt: 10, kva: 630, uk_pct: 4.5, sc_len: 50, sc_s: 50, sc_mat: 'cu', cab_n: 4, d_cab: 12, d_pipe: 40, tray_w: 200, tray_h: 50, sig_ma: 12, scale_lo: 0, scale_hi: 100, psu_v: 24, u_drop_dev: 10, r_shunt: 250, bat_v: 24, i_stby: 0.45, t_stby_h: 24, i_alm: 1.2, t_alm_h: 1, psu_plc_n: 1, psu_io_n: 4, psu_hmi_n: 1, psu_sw_n: 1, psu_rel_n: 8, psu_sens_n: 12, psu_reserve_pct: 25, pe_phase_cs: 50, lsi_in_a: 250, lsi_load_a: 185, lsi_down_a: 63, ht_t_min_c: -25, ht_t_in_c: 5, ht_p_loss_w: 40, ht_outdoor: true, st_kw: 22, st_k_start: 6.5, st_tx_kva: 250, tx_p_kw: 320, tx_cos: 0.88, tx_kz_target: 0.75, tx_n_units: 1, gl_cable_od_mm: 14.5, gl_core_cs_mm2: 16, gl_core_mat: 'cu_flex', gl_thread: 'mg' },
    meter: { phs: '3p', cur: 63, tariff: 'multi', rs485: true, prot: 'meandr', avr: 'none', add_box: true },
    eui: { tab: 'led', mount: 'in', sock: 12, sock_usb: 0, sw1: 4, sw2: 2, sw_pass: 0, dim: 0, therm: 0, f1: 6, f2: 4, f3: 0, f4: 0, color: 'white', led_len: 15, led_wpm: 14.4, led_v: 24, led_res: 25, psu_type: 'din', led_dim: 'none' },
    sec: { smoke: 40, mcp: 4, os_zones: 8, doors: 4, turnstiles: 1, sounders: 6, pwr_v: 12, add_cable: true },
    net: { tab: 'eth', rj45: 8, sfp: 2, speed: '100', mgmt: 'managed', poe: false, ser_mode: 'mgate', ser_ports: 2, add_psu: true, psu_brand: 'mw', feeders: 6, proto: '104', tm_di: 32, tm_do: 16, add_enmi: true, tm_switch: 'ky' },
    analogs: { tab: 'migrate', target_brand: 'best_priced', only_priced: true },
    layout: { view_mode: 'panel', auto_size: true, cab_h: 800, cab_w: 600, cab_d: 250, ip: 'IP54', spare_pct: 25, add_ducts: true, add_terminals: true },
    sld: { title: 'ЩР-1 / ШУ-1', supply: '3P400', earthing: 'TN-S', ks: 0.75, cos_phi: 0.9 },
    avr: { scheme: '2to1', current_a: 63, poles: '3P', arch: 'auto', ctrl: 'plc', ups_ctrl: true, add_cab: true },
    selectivity: { up_kind: 'mccb_lsi', up_in_a: 250, up_isd_mult: 6, up_tsd_s: 0.2, dn_kind: 'mcb_c', dn_in_a: 16, ik3_ka: 3.5, ik1_ka: 0.85, cable_cs: 2.5, cable_mat: 'cu_pvc' },
    cablesched: { title: 'ЩР-1 / ШУ-1', supply: '3P400', fire: 'ls', mat: 'cu', default_len_m: 25, reserve_pct: 10, lengths: {} },
    wiring: { tab: 'e4', title: 'ШУН-1 / ЩР-1', supply: '3P400', ip: 'IP54', ctrl_v: '24DC' },
    lighting: { room_type: 'workshop', length_m: 18, width_m: 12, mount_h_m: 4.2, work_h_m: 0.8, target_lux: 300, refl: '50_30_10', kz: 1.3, fixture_kind: 'arctic50' },
    grounding: { rho: 100, climate_zone: 2, target_r: 4, layout: 'triangle', rod_len_m: 4.5, rod_dia_mm: 14, rod_count: 3, spacing_m: 5, depth_m: 0.7, add_lps: false, lps_mast_h_m: 12, lps_obj_h_m: 6 },
    heating: { dn_mm: 89, length_m: 35, insul_mm: 40, insul_type: 'mineral', t_maint_c: 5, t_amb_c: -30, kz: 1.25, valves: 3, flanges: 4, supports: 8, zone: 'ind' },
    terminals: { mode: 'strip', tech: 'all', power_cs: 4, power_l: 3, power_n: 2, power_pe: 2, dc_pairs: 6, sig_feed: 12, sig_2lvl: false, sig_fuse: 2, sig_disc: 2, spare_pct: 20, di: 16, do_ch: 8, ai_2w: 4, ai_rtd: 2, ao: 2, in_cur: 100, poles: 4, out_feeders: 8, out_cs: 4 },
    ups: { mode: 'ups_online', phases: '1P', load_w: 1500, cos_phi: 0.85, surge_k: 1.25, autonomy_min: 30, reserve_pct: 25, dc_bus_v: 0, redundancy_n1: false, add_bypass: true },
    hvac: { system_type: 'vent_water', supply_kw: 4.0, supply_vfd: true, exhaust_kw: 2.2, exhaust_vfd: false, heater_kw: 15.0, has_recup: true, has_cooler: false, pump_reserve: true, has_heat_meter: true, fire_stop: true, modbus: true },
  };

  /* ---------- Profile-scoped Storage ---------- */
  function activeProfId() {
    try { if (sessionStorage.getItem('confrust-guest') === '1') return '__guest__'; } catch {}
    try { return localStorage.getItem(PROFILE_KEY) || 'default'; } catch { return 'default'; }
  }
  function getProfiles() {
    try { return JSON.parse(localStorage.getItem(PROFILES_LIST_KEY) || '[]') || []; } catch { return []; }
  }
  const store = () => activeProfId() === '__guest__' ? sessionStorage : localStorage;
  const pKey = k => `confrust:${activeProfId()}:${k}`;
  const loadJson = (k, fb) => { try { const v = store().getItem(pKey(k)); return v ? JSON.parse(v) : fb; } catch { return fb; } };
  const saveJson = (k, v) => { try { store().setItem(pKey(k), JSON.stringify(v)); } catch {} };

  function loadCustomPrices() {
    try { return JSON.parse(localStorage.getItem(CUSTOM_PRICES_KEY) || '{}') || {}; } catch { return {}; }
  }
  function saveCustomPrices() {
    try { localStorage.setItem(CUSTOM_PRICES_KEY, JSON.stringify(CUSTOM_PRICES)); } catch {}
  }
  function defaultSavedFilters() {
    return [
      { id: 'sf_iek_3p', name: 'АВ IEK 3P с ценой', cat: 'mcb', brand: 'i', series: '', q: '', qInCat: false, only_priced: true, hide_gone: false, issues_only: false, pmin: null, pmax: null, sort: 'def', filters: { poles: '3P' }, ranges: {} },
      { id: 'sf_owen_plc', name: 'ПЛК ОВЕН', cat: 'plc', brand: 'o', series: '', q: '', qInCat: false, only_priced: true, hide_gone: false, issues_only: false, pmin: null, pmax: null, sort: 'def', filters: {}, ranges: {} },
      { id: 'sf_elemer_sens', name: 'Датчики ЭЛЕМЕР', cat: 'el_kip', brand: 'el', series: '', q: '', qInCat: false, only_priced: true, hide_gone: false, issues_only: false, pmin: null, pmax: null, sort: 'def', filters: {}, ranges: {} },
    ];
  }
  function loadSavedFilters() {
    try {
      const raw = localStorage.getItem(SAVED_FILTERS_KEY);
      if (raw == null) return defaultSavedFilters();
      const arr = JSON.parse(raw);
      return Array.isArray(arr) ? arr : defaultSavedFilters();
    } catch { return defaultSavedFilters(); }
  }
  function saveSavedFilters() {
    try { localStorage.setItem(SAVED_FILTERS_KEY, JSON.stringify(savedFilters)); } catch {}
  }
  function computeSpecFinancials(baseCatalogTotal) {
    const vatMode = tkpCalc.vatMode === 'no_vat' ? 'no_vat' : 'with_vat';
    const vatDiv = vatMode === 'no_vat' ? 1.2 : 1;
    const disc = Math.min(95, Math.max(0, Number(tkpCalc.disc) || 0));
    const margin = Math.max(0, Number(tkpCalc.margin) || 0);
    const assembly = Math.max(0, Number(tkpCalc.assembly) || 0);
    const rrp = baseCatalogTotal / vatDiv;
    const purchase = rrp * (1 - disc / 100);
    const equipSale = purchase * (1 + margin / 100);
    const saleTotal = equipSale + assembly;
    const profitRub = equipSale - purchase;
    const marginPct = equipSale > 0 ? (profitRub / equipSale) * 100 : 0;
    const unitFactor = (1 / vatDiv) * (1 - disc / 100) * (1 + margin / 100);
    const vatAmount = vatMode === 'with_vat' ? (saleTotal * 20 / 120) : (saleTotal * 0.2);
    const isCustom = vatMode === 'no_vat' || disc > 0 || margin > 0 || assembly > 0;
    return { rrp, purchase, equipSale, saleTotal, profitRub, marginPct, assembly, unitFactor, vatAmount, isCustom, vatMode, disc, margin };
  }
  function renderTkpCalc(baseTotal = LAST_SPEC_BASE_TOTAL, unpriced = LAST_SPEC_UNPRICED) {
    LAST_SPEC_BASE_TOTAL = baseTotal;
    LAST_SPEC_UNPRICED = unpriced;
    const fin = computeSpecFinancials(baseTotal);
    const drawer = $('#tkpCalcDrawer');
    const tgl = $('#tkpCalcToggle');
    if (drawer) drawer.hidden = !tkpCalc.open;
    if (tgl) {
      tgl.setAttribute('aria-expanded', tkpCalc.open ? 'true' : 'false');
      tgl.classList.toggle('on', Boolean(tkpCalc.open));
      tgl.classList.toggle('has-val', fin.isCustom);
      let lbl = 'Маржа / НДС';
      if (!tkpCalc.open && fin.isCustom) {
        const parts = [];
        if (fin.margin > 0) parts.push(`+${fin.margin}%`);
        if (fin.disc > 0) parts.push(`−${fin.disc}%`);
        if (fin.vatMode === 'no_vat') parts.push('б/НДС');
        if (fin.assembly > 0 && !parts.length) parts.push('+ПНР');
        if (parts.length) lbl = `КП: ${parts.join(' ')}`;
      }
      tgl.textContent = `${lbl} ${tkpCalc.open ? '▴' : '▾'}`;
    }
    document.querySelectorAll('[data-vatmode]').forEach(b => b.classList.toggle('on', b.dataset.vatmode === fin.vatMode));
    const ae = document.activeElement;
    if ($('#tkpDiscIn') && ae !== $('#tkpDiscIn')) $('#tkpDiscIn').value = fin.disc;
    if ($('#tkpMarginIn') && ae !== $('#tkpMarginIn')) $('#tkpMarginIn').value = fin.margin;
    if ($('#tkpAsmIn') && ae !== $('#tkpAsmIn')) $('#tkpAsmIn').value = fin.assembly;
    if ($('#tkpBuyVal')) $('#tkpBuyVal').textContent = rub(fin.purchase);
    if ($('#tkpSellVal')) $('#tkpSellVal').textContent = rub(fin.saleTotal);
    if ($('#tkpProfitVal')) $('#tkpProfitVal').textContent = `${rub(fin.profitRub)} (${fin.marginPct.toFixed(1)}%)`;
    if ($('#tkpProfitBox')) {
      $('#tkpProfitBox').classList.toggle('profit', fin.profitRub >= 0);
      $('#tkpProfitBox').classList.toggle('loss', fin.profitRub < 0);
    }
    if ($('#tkpVatInfo')) {
      $('#tkpVatInfo').textContent = fin.vatMode === 'with_vat'
        ? `в т.ч. НДС 20%: ${rub(fin.vatAmount)}`
        : `без НДС (+20%: ${rub(fin.vatAmount)})`;
    }
    const totLbl = $('#specTotalLbl');
    if (totLbl) {
      totLbl.textContent = fin.vatMode === 'no_vat'
        ? (fin.isCustom ? 'Продажа без НДС' : 'Итого без НДС')
        : (fin.isCustom ? 'Продажа с НДС' : 'Итого с НДС');
    }
    const totEl = $('#specTotal');
    if (totEl) {
      totEl.textContent = `${rub(fin.saleTotal)}${unpriced ? ` (+${unpriced} б/ц)` : ''}`;
    }
  }
  function effPrice(b, s, baseP) {
    const k1 = `${b}:${s}`.toLowerCase();
    const k2 = String(s || '').toLowerCase();
    if (Object.prototype.hasOwnProperty.call(CUSTOM_PRICES, k1)) return { p: CUSTOM_PRICES[k1], custom: true, shared: false };
    if (Object.prototype.hasOwnProperty.call(CUSTOM_PRICES, k2)) return { p: CUSTOM_PRICES[k2], custom: true, shared: false };
    if (Object.prototype.hasOwnProperty.call(SHARED_PRICES, k1)) return { p: SHARED_PRICES[k1], custom: true, shared: true };
    if (Object.prototype.hasOwnProperty.call(SHARED_PRICES, k2)) return { p: SHARED_PRICES[k2], custom: true, shared: true };
    return { p: baseP, custom: false, shared: false };
  }

  let spec = [];
  let favs = [];
  let recent = [];
  let cmp = [];
  let projects = {};
  let specMult = 1;

  function reloadProfileState() {
    spec = loadJson('spec', []);
    favs = loadJson('favs', []);
    recent = loadJson('recent', []);
    cmp = loadJson('cmp', []);
    projects = loadJson('proj', {});
    specMult = Number(loadJson('mult', 1)) || 1;
    specGrouped = Boolean(loadJson('specGrouped', false));
    const savedCalc = loadJson('tkpCalc', null);
    tkpCalc = Object.assign({ open: false, vatMode: 'with_vat', disc: 0, margin: 0, assembly: 0 }, savedCalc && typeof savedCalc === 'object' ? savedCalc : {});
    recentTools = loadJson('recentTools', []);
    if (!Array.isArray(recentTools)) recentTools = [];
    specUndoStack = [];
    specRedoStack = [];
    editingPriceIdx = null;
    $('#specMult').value = specMult;
    const pid = activeProfId();
    const pname = pid === '__guest__' ? 'Гость' : (pid === 'default' ? 'Общий' : (getProfiles().find(p => p.id === pid)?.name || 'Общий'));
    $('#profName').textContent = pname;
    $('#profAvatar').textContent = pname.charAt(0).toUpperCase();
    $('#profHint').textContent = pid === '__guest__' ? 'временная сессия' : 'локальный профиль';
    updateCounters();
    updateUndoButtons();
    renderSpec();
    renderProjectsDrawer();
    if (META) renderSidebar();
  }

  function updateCounters() {
    $('#favCount').textContent = favs.length;
    $('#cmpCount').textContent = cmp.length;
    const totQty = spec.reduce((a, r) => a + (Number(r.q) || 0), 0);
    $('#specCount').textContent = totQty;
    $('#specMeta').textContent = `${spec.length} поз. · ${totQty} шт.`;
    $('#projCount').textContent = `(${Object.keys(projects).length})`;
    document.querySelectorAll('.coef-chip').forEach(b => {
      b.classList.toggle('on', Math.abs(Number(b.dataset.mult) - specMult) < 0.005);
    });
  }

  const rub = v => v == null ? 'по запросу' : `${nf.format(Math.round(v))} ₽`;
  const rubHtml = (b, s, baseP) => {
    const ep = effPrice(b, s, baseP);
    if (ep.p == null) return '<span class="muted small">по запросу</span>';
    const badge = ep.shared
      ? '<span class="custom-p-badge" title="Общая цена LAN">LAN</span>'
      : (ep.custom ? '<span class="custom-p-badge" title="Пользовательская цена">своя</span>' : '');
    return `${nf.format(Math.round(ep.p))} ₽${badge}`;
  };
  const brandBadge = id => {
    const b = BRAND_MAP[id];
    const col = b ? b.color : '#475569';
    return `<span class="br" style="background:${col}">${esc(b ? b.name : id)}</span>`;
  };
  const statusTag = st => {
    if (!st || st === 'Регулярная') return '';
    if (/снят/i.test(st)) return '<span class="tag err">снят</span>';
    if (/вывод/i.test(st)) return '<span class="tag warn">выводится</span>';
    if (/заказ/i.test(st)) return '<span class="tag info">под заказ</span>';
    return `<span class="tag info">${esc(st.toLowerCase())}</span>`;
  };
  const flagTag = o => (o.f || []).some(f => f[0] === 'err') ? '<span class="tag err">⚠ проверить</span>' : (o.f || []).some(f => f[0] === 'warn') ? '<span class="tag warn">⚠ примечание</span>' : '';
  const itemTagsHtml = it => {
    const hideReq = /запрос/i.test(it.st || '') && effPrice(it.b, it.s, it.p).p != null;
    return (hideReq ? '' : statusTag(it.st)) + (it.alt ? '<span class="tag info">замена</span>' : '') + (it.inf ? '<span class="tag warn">расчётный код</span>' : '') + flagTag(it);
  };

  function itemSummary(x) {
    const a = x.a || {}, p = [];
    const bname = BRAND_MAP[x.b]?.name;
    if (a.group && a.group !== bname) p.push(a.group);
    if (a.frame && x.b !== 'a') p.push(a.frame);
    if (a.poles && x.b !== 'a') p.push(a.poles);
    if (a.cur != null && x.b !== 'a') p.push(a.curve ? `${a.curve}${dec(a.cur)}` : `${dec(a.cur)} А`);
    if (a.trip && x.b !== 'a') p.push(a.trip);
    if (a.leak && x.b !== 'a') p.push(`${a.leak} мА` + (a.type ? `, тип ${a.type}` : ''));
    if (a.coil && x.b !== 'a') p.push(`катушка ${a.coil}`);
    if (a.cnt) p.push(a.cnt);
    if (a.kind && x.b !== 'a') p.push(a.kind);
    if (a.range && x.b !== 'a') p.push(a.range);
    if (a.icu && x.b !== 'a') p.push(a.icu);
    if (a.w && a.h && a.d) p.push(`${a.w}×${a.h}×${a.d} мм`);
    else if (a.h && a.w) p.push(`${a.h}×${a.w} мм`);
    if (a.ip) p.push(a.ip);
    if (a.ik) p.push(`IK${a.ik}`);
    if (a.color) p.push(a.color);
    if (a.material) p.push(a.material);
    if (a.door) p.push(a.door);
    if (a.env) p.push(a.env);
    if (a.bus) p.push(a.bus);
    if (a.pwr) p.push(a.pwr);
    if (a.scr) p.push(`экран ${a.scr}`);
    if (a.di) p.push(`${a.di} DI`);
    if (a.do) p.push(`${a.do} DO${a.out_t ? ' (' + a.out_t + ')' : ''}`);
    if (a.ai) p.push(`${a.ai} AI`);
    if (a.ao) p.push(`${a.ao} AO`);
    if (a.kw != null) p.push(`${dec(a.kw)} кВт`);
    if (a.phs) p.push(a.phs);
    if (a.rpm) p.push(`${a.rpm} об/мин`);
    if (a.cores && a.cs) p.push(`${a.cores}×${dec(a.cs)} мм²`);
    if (a.fire) p.push(a.fire);
    return p.join(' · ');
  }

  /* ---------- URL Traceability & Clipboard Helpers ---------- */
  function resolveItemUrl(it) {
    if (!it) return '';
    const u = String(it.u || it.url || '').trim();
    if (/^https?:\/\//i.test(u)) return u;
    const site = BRAND_MAP[it.b || it.brand_id]?.site || '';
    return /^https?:\/\//i.test(site) ? site : '';
  }

  function inferUrlKind(url, uk) {
    if (uk === 'direct' || uk === 'sku') return uk;
    const u = String(url || '').toLowerCase();
    if (!u) return 'sku';
    if (/[?&](q|query|search|searchstring|find|text|s)=|\/search\/|\/search\?/i.test(u)) return 'sku';
    return 'direct';
  }

  function siteLinkHtml(it, opts = {}) {
    const u = resolveItemUrl(it);
    if (!u) return '';
    const uk = inferUrlKind(u, it.uk);
    const isDirect = uk === 'direct';
    const bName = opts.brandName || BRAND_MAP[it.b || it.brand_id]?.name || it.b || '';
    const tip = isDirect
      ? `Прямая карточка товара на официальном сайте${bName ? ` (${bName})` : ''}`
      : `Официальный поиск точного артикула на сайте${bName ? ` (${bName})` : ''}`;
    if (opts.detail) {
      const label = it.pg ? `PDF стр. ${it.pg}` : `На сайте (${bName ? `${bName}: ` : ''}${it.s || ''})`;
      return `<a class="site-link" href="${esc(u)}" target="_blank" rel="noopener noreferrer" title="${esc(tip)}">↗ ${esc(label)}</a><span class="url-badge ${uk}" title="${esc(tip)}">${isDirect ? 'прямая карточка' : 'SKU-ссылка'}</span>`;
    }
    if (opts.full) {
      return `<a class="site-link" href="${esc(u)}" target="_blank" rel="noopener noreferrer" title="${esc(tip)}">↗ Сайт</a><span class="url-badge ${uk}" title="${esc(tip)}">${isDirect ? 'прямая' : 'SKU'}</span>`;
    }
    return `<a class="url-badge ${uk}" href="${esc(u)}" target="_blank" rel="noopener noreferrer" title="${esc(tip)}">↗ Сайт</a>`;
  }

  async function copyToClipboard(text) {
    const s = String(text ?? '');
    try {
      if (navigator.clipboard && window.isSecureContext) {
        await navigator.clipboard.writeText(s);
        return true;
      }
    } catch {}
    try {
      const ta = document.createElement('textarea');
      ta.value = s;
      ta.style.cssText = 'position:fixed;left:-9999px;top:0;opacity:0';
      document.body.appendChild(ta);
      ta.select();
      const ok = document.execCommand('copy');
      ta.remove();
      return ok;
    } catch { return false; }
  }

  function toast(msg, opts) {
    const wrap = $('#toasts');
    const el = document.createElement('div');
    el.className = 'toast';
    if (opts && (opts.undo || opts.undoStack)) {
      if (opts.undo) {
        undoFn = opts.undo;
        clearTimeout(undoTimer);
        undoTimer = setTimeout(() => { undoFn = null; }, 10000);
        el.innerHTML = `<span>${esc(msg)}</span><button type="button" class="undo-btn" data-undo>Отменить</button>`;
      } else {
        el.innerHTML = `<span>${esc(msg)}</span><button type="button" class="undo-btn" data-undostack>Отменить</button>`;
      }
    } else {
      el.textContent = msg;
    }
    wrap.appendChild(el);
    clearTimeout(toastTimer);
    setTimeout(() => el.remove(), opts && (opts.undo || opts.undoStack) ? 8500 : 3000);
  }

  async function api(url, opts = {}) {
    const r = await fetch(url, opts);
    if (!r.ok) {
      const txt = await r.text().catch(() => '');
      throw new Error(txt || `HTTP ${r.status}`);
    }
    const data = await r.json();
    if (data && typeof data.took_us === 'number') {
      const ms = (data.took_us / 1000).toFixed(data.took_us < 1000 ? 2 : 1);
      $('#latencyPill').textContent = `${ms} мс`;
    }
    return data;
  }

  /* ---------- Deep-link Hash Sync ---------- */
  function readHash() {
    const h = (location.hash || '').slice(1);
    if (!h) return;
    if (!h.includes('=')) {
      if (WIZARDS.some(w => w.id === h) || ['catalog', 'favs', 'cmp'].includes(h)) state.view = h;
      return;
    }
    const p = new URLSearchParams(h);
    const v = p.get('view');
    if (v && (WIZARDS.some(w => w.id === v) || ['catalog', 'favs', 'cmp'].includes(v))) state.view = v;
    if (p.has('cat')) state.cat = p.get('cat') || 'mccb';
    if (p.has('brand')) state.brand = p.get('brand') || '';
    if (p.has('series')) state.series = p.get('series') || '';
    if (p.has('q')) { state.q = p.get('q') || ''; $('#globalSearch').value = state.q; $('#searchClear').hidden = !state.q; }
    if (p.has('priced')) state.only_priced = p.get('priced') === '1';
    if (p.has('gone')) state.hide_gone = p.get('gone') === '1';
    if (p.has('issues')) state.issues_only = p.get('issues') === '1';
  }
  function writeHash(replace = true) {
    const p = new URLSearchParams();
    p.set('view', state.view);
    if (state.view === 'catalog') {
      if (state.cat && state.cat !== 'all') p.set('cat', state.cat);
      if (state.brand) p.set('brand', state.brand);
      if (state.series) p.set('series', state.series);
      if (state.q) p.set('q', state.q);
      if (state.only_priced) p.set('priced', '1');
      if (state.hide_gone) p.set('gone', '1');
      if (state.issues_only) p.set('issues', '1');
    }
    const next = '#' + p.toString();
    if (location.hash !== next) {
      if (replace) history.replaceState(null, '', next);
      else location.hash = next;
    }
  }

  /* ---------- Sidebar (2-Tab Workbench: 4 Grouped Disciplines + 15 Catalog Families) ---------- */
  function syncSideTab() {
    if (!state.sideTabManual) {
      state.sideTab = state.view === 'catalog' ? 'catalog' : 'tools';
    }
    const isCat = state.sideTab === 'catalog';
    document.querySelectorAll('[data-sidetab]').forEach(b => b.classList.toggle('on', b.dataset.sidetab === state.sideTab));
    const tp = $('#sideToolsPane'), cp = $('#sideCatPane');
    if (tp) tp.hidden = isCat;
    if (cp) cp.hidden = !isCat;
  }

  function recordRecentTool(viewId) {
    if (!WIZ_MAP[viewId]) return;
    recentTools = [viewId, ...recentTools.filter(x => x !== viewId)].slice(0, 6);
    saveJson('recentTools', recentTools);
  }

  function renderSidebar() {
    if (!META) return;
    syncSideTab();
    const gq = (sideFilterQ || '').trim().toLowerCase();
    const clrBtn = $('#sideFilterClear');
    if (clrBtn) clrBtn.hidden = !gq;

    const recBox = $('#sideRecent');
    if (recBox) {
      if (gq) {
        // Unified live filter across all 24 tools + 80 brands + catalog categories
        const matchedWiz = WIZARDS.filter(w => {
          const grp = WIZARD_GROUPS.find(g => g.ids.includes(w.id));
          return `${w.title} ${w.short} ${w.id} ${grp ? grp.title : ''}`.toLowerCase().includes(gq);
        });
        const matchedBrands = (META.brands || []).filter(b => b.count > 0 && `${b.name} ${b.id}`.toLowerCase().includes(gq)).slice(0, 12);
        const matchedCats = (META.cats || []).filter(c => c.count > 0 && c.name.toLowerCase().includes(gq)).slice(0, 8);
        const blocks = [];
        if (matchedWiz.length) {
          blocks.push(`<div class="side-recent-lbl">Инструменты (${matchedWiz.length})</div><div class="side-recent-chips">${matchedWiz.map(w => `<button type="button" class="chip${state.view === w.id ? ' on' : ''}" data-view="${w.id}" title="${esc(w.title)}">${esc(w.short)}</button>`).join('')}</div>`);
        }
        if (matchedBrands.length) {
          blocks.push(`<div class="side-recent-lbl">Бренды (${matchedBrands.length})</div><div class="side-recent-chips">${matchedBrands.map(b => `<button type="button" class="chip${state.view === 'catalog' && state.brand === b.id ? ' on' : ''}" data-sidebrand="${esc(b.id)}"><span class="dot" style="background:${b.color}"></span>${esc(b.name)}<span class="cnt">${nf.format(b.count)}</span></button>`).join('')}</div>`);
        }
        if (matchedCats.length) {
          blocks.push(`<div class="side-recent-lbl">Разделы каталога (${matchedCats.length})</div><div class="side-recent-chips">${matchedCats.map(c => `<button type="button" class="chip${state.view === 'catalog' && state.cat === c.id ? ' on' : ''}" data-cat="${esc(c.id)}">${esc(c.name.slice(0, 28))}</button>`).join('')}</div>`);
        }
        recBox.hidden = false;
        recBox.innerHTML = blocks.length
          ? blocks.join('')
          : `<div class="small muted" style="padding:4px 6px">По «${esc(sideFilterQ)}» ничего не найдено. <button type="button" class="linkbtn" id="sideFilterResetBtn">Сбросить</button></div>`;
      } else {
        const recChips = recentTools.filter(id => WIZ_MAP[id]).slice(0, 4).map(id => {
          const w = WIZ_MAP[id];
          return `<button type="button" class="chip${state.view === w.id ? ' on' : ''}" data-view="${w.id}" title="${esc(w.title)}">${esc(w.short)}</button>`;
        });
        const favChips = favs.slice(0, 2).map(f => `<button type="button" class="chip" data-open="${esc(f.b)}|${esc(f.s)}" title="${esc(f.n)}">★ ${esc(f.s.slice(0, 14))}</button>`);
        if (favs.length > 2) {
          favChips.push(`<button type="button" class="chip" data-view="favs">★ Все (${favs.length})</button>`);
        }
        const blocks = [];
        if (recChips.length) blocks.push(`<div class="side-recent-lbl">Недавние</div><div class="side-recent-chips">${recChips.join('')}</div>`);
        if (favChips.length) blocks.push(`<div class="side-recent-lbl">Избранное</div><div class="side-recent-chips">${favChips.join('')}</div>`);
        recBox.hidden = !blocks.length;
        recBox.innerHTML = blocks.join('');
      }
    }

    $('#wizNav').innerHTML = WIZARD_GROUPS.map(g => {
      const grpIds = gq ? g.ids.filter(id => {
        const w = WIZ_MAP[id];
        return w && `${w.title} ${w.short} ${w.id} ${g.title}`.toLowerCase().includes(gq);
      }) : g.ids;
      if (gq && !grpIds.length) return '';
      const hasAct = grpIds.includes(state.view);
      if (hasAct) state.openWizGrps.add(g.id);
      const isOpen = !!gq || state.openWizGrps.has(g.id);
      const rows = isOpen ? grpIds.map(id => {
        const w = WIZ_MAP[id];
        if (!w) return '';
        return `<button type="button" class="wiz-nav-item${state.view === w.id ? ' active' : ''}" data-view="${w.id}" title="${esc(w.title)} (${w.key})">
          <span class="wiz-nav-l"><span>${esc(w.short)}</span></span>
          <span class="wiz-nav-key">${esc(w.key.replace('Alt+', '⌥'))}</span>
        </button>`;
      }).join('') : '';
      return `<div class="wiz-grp">
        <button type="button" class="wiz-grp-head" data-wgrp="${g.id}">
          <span>${isOpen ? '▾' : '▸'} ${esc(g.title)}</span>
          <span class="nav-cnt">${grpIds.length}</span>
        </button>
        ${isOpen ? `<div class="wiz-grp-items">${rows}</div>` : ''}
      </div>`;
    }).join('');

    const filt = (($('#catFilter')?.value || '') || gq).trim().toLowerCase();
    // Auto-open active category's family
    if (state.view === 'catalog' && state.cat !== 'all') {
      const fam = META.families.find(f => f.cats.includes(state.cat));
      if (fam) state.openFams.add(fam.id);
    }
    const parts = [];
    if (!filt) {
      parts.push(`<button type="button" class="nav-item${state.view === 'catalog' && state.cat === 'all' ? ' active' : ''}" data-cat="all">
        <span class="nav-item-l">Весь каталог</span><span class="nav-cnt">${nf.format(META.totals.items)}</span></button>`);
    }
    for (const fam of META.families) {
      const cats = fam.cats.map(id => CAT_MAP[id]).filter(c => c && c.count > 0 && (!filt || c.name.toLowerCase().includes(filt)));
      if (!cats.length) continue;
      const tot = cats.reduce((a, c) => a + c.count, 0);
      const isOpen = !!filt || state.openFams.has(fam.id);
      parts.push(`<button type="button" class="fam-head" data-fam="${fam.id}">
        <span>${isOpen ? '▾' : '▸'} ${esc(fam.title)}</span><span class="nav-cnt">${nf.format(tot)}</span></button>`);
      if (isOpen) {
        parts.push(`<div class="fam-cats">${cats.map(c => `<button type="button" class="nav-item${state.view === 'catalog' && state.cat === c.id && !state.used_acc ? ' active' : ''}" data-cat="${c.id}">
          <span class="nav-item-l">${esc(c.name)}</span><span class="nav-cnt">${nf.format(c.count)}</span></button>`).join('')}</div>`);
      }
    }
    $('#catTree').innerHTML = parts.join('') || '<div class="small muted" style="padding:6px">Разделы не найдены</div>';
    const activeCatBtn = $('#catTree').querySelector('.nav-item.active');
    if (activeCatBtn && !filt) activeCatBtn.scrollIntoView({ block: 'nearest' });
  }

  /* ---------- Multi-Level Undo/Redo, BOM Sections & Starter Templates ---------- */
  const deepClone = v => JSON.parse(JSON.stringify(v));

  function classifyBomSection(r) {
    const txt = `${r.role || ''} ${r.n || ''} ${r.s || ''}`.toLowerCase();
    const b = String(r.b || '').toLowerCase();
    if (/шкаф|корпус|бокс|щит(?!\s*управ)|клемм|рейк|din-рейк|перфокороб|короб|кабель|провод|вводн.*сальник|сальник|кабельный ввод|шина\s*(cu|al|n|pe|земл)|нагревател|термостат|вентилятор|решетк|светильник|ламп|заземл|штырь|молние|крышк|стопор|перемычк|маркиров|бирк|наконечн|нвш|ншви|тмл|гмл|тут-|гофро|лоток|труб|щорв|ква-|вк-м/.test(txt) || ['p', 'c', 'cw', 'st', 'kl', 'dg', 'mt', 'px', 'wg', 'wm', 'rt', 'sg', 'zz', 'tl', 'sp', 'sv', 'u', 'y', 't', 'vt', 'gt'].includes(b)) {
      if (/реле|узип|контактор|автомат/.test(txt) && !/термостат|клемм/.test(txt)) {
        // let protection check below handle relays/breakers from multi-category brands
      } else {
        return 'Корпус и монтаж';
      }
    }
    if (/ввод|счётчик|счетчик|учёт|учет|авр|дгу|узип|опс1|ограничитель перенапр|выключатель нагрузки|рубильник|вн-|реле напряж|узм|рн-|ркф|трансформатор тока|тт\s|мccb|ва50|ва55|ва57|ва88|optimat|hgm|nzm|dpx3|инстаб|стабилизатор|is550|is1000|is1500|is3500|is5000|is10000|is3310/.test(txt) || ['q', 'md', 'nv', 'hy', 'kn'].includes(b)) {
      return 'Ввод и учёт';
    }
    if (/плк|plc|plr-|пр200|пр103|пр102|пр100|мв210|му210|мк210|мв110|му110|пч|частот|преобразовател|упп|vlt|gd20|gd200|vf-|e4-8400|sinamics|isd|ibd|itd|a650|m680|бп\s|блок питан|hdr-|ndr-|edr-|ибп|ups|скат|skat|st110|st3310|bmt-|барьер|exi|ка5\d\d\d|бриз|нпси|hmi|etg-|панель оператор|weintek|коммутатор|switch|moxa|kyland|qsw|шлюз|mgate|nport|датчик|аир-|тсп-|тха-|ддм-|рд-2|су-01|бзк-|расходомер|тепловычисл|тсрв|эм-профи|эрсв|урсв|манометр|тм-510|тм-520|бт-51|термометр|пид|регулятор|рмт-|контар|mc8|mc12|komega|реле\s+промеж|реле\s+врем|ттр|твердотельн|вл-|ел-|рпо|рпм|my2n|my4n|g2r|finder/.test(txt) || ['o', 'si', 'r', 'abk', 'wb', 'on', 'm', 'v', 'dl', 'in', 'iv', 'vs', 'rd', 'eh', 'wt', 'mw', 'ba', 'im', 'sl', 'ka', 'em', 'me', 'wi', 'tk', 'kp', 'ra', 'h', 'fn', 'om', 'mx', 'ky', 'qt', 'td', 'el', 'pm', 'vz', 'rm', 'mz'].includes(b)) {
      return 'АСУ ТП / ПЛК';
    }
    return 'Защита';
  }

  function updateUndoButtons() {
    const uBtn = $('#specUndoBtn');
    const rBtn = $('#specRedoBtn');
    const gBtn = $('#specGroupBtn');
    if (uBtn) {
      uBtn.disabled = specUndoStack.length === 0;
      const top = specUndoStack[specUndoStack.length - 1];
      uBtn.title = top ? `Отменить: ${top.label} (Ctrl+Z)` : 'Отменить последнее изменение (Ctrl+Z)';
    }
    if (rBtn) {
      rBtn.disabled = specRedoStack.length === 0;
      const top = specRedoStack[specRedoStack.length - 1];
      rBtn.title = top ? `Повторить: ${top.label} (Ctrl+Shift+Z)` : 'Повторить изменение (Ctrl+Shift+Z)';
    }
    if (gBtn) {
      gBtn.classList.toggle('on', specGrouped);
      gBtn.textContent = specGrouped ? 'Разделы ✓' : 'Разделы';
      gBtn.title = specGrouped ? 'Показать плоским списком (разделы сохраняются)' : 'Автоматически разбить спецификацию по инженерным разделам';
    }
  }

  function commitSpecMutation(label, mutatorFn, opts = {}) {
    const snap = { spec: deepClone(spec), grouped: specGrouped, label };
    if (opts.withPrices) snap.customPrices = deepClone(CUSTOM_PRICES);
    specUndoStack.push(snap);
    if (specUndoStack.length > MAX_UNDO) specUndoStack.shift();
    specRedoStack = [];
    editingPriceIdx = null;
    mutatorFn();
    saveJson('spec', spec);
    saveJson('specGrouped', specGrouped);
    if (opts.withPrices) saveCustomPrices();
    updateCounters();
    updateUndoButtons();
    renderSpec();
    if (['layout', 'sld', 'cablesched', 'wiring'].includes(state.view)) scheduleWizRefresh(state.view);
    if (opts.toastUndo) {
      toast(opts.toastMsg || label, { undoStack: true });
    }
  }

  function undoSpec() {
    if (!specUndoStack.length) { toast('Нечего отменять'); return; }
    const snap = specUndoStack.pop();
    const redoSnap = { spec: deepClone(spec), grouped: specGrouped, label: snap.label };
    if (snap.customPrices) redoSnap.customPrices = deepClone(CUSTOM_PRICES);
    specRedoStack.push(redoSnap);
    spec = snap.spec;
    specGrouped = Boolean(snap.grouped);
    if (snap.customPrices) {
      CUSTOM_PRICES = snap.customPrices;
      saveCustomPrices();
    }
    editingPriceIdx = null;
    saveJson('spec', spec);
    saveJson('specGrouped', specGrouped);
    updateCounters();
    updateUndoButtons();
    renderSpec();
    if (state.view === 'catalog' && snap.customPrices) renderCatalog();
    if (['analogs', 'layout', 'sld', 'cablesched', 'wiring'].includes(state.view)) scheduleWizRefresh(state.view);
    toast(`Отменено: ${snap.label}`);
  }

  function redoSpec() {
    if (!specRedoStack.length) { toast('Нечего повторять'); return; }
    const snap = specRedoStack.pop();
    const undoSnap = { spec: deepClone(spec), grouped: specGrouped, label: snap.label };
    if (snap.customPrices) undoSnap.customPrices = deepClone(CUSTOM_PRICES);
    specUndoStack.push(undoSnap);
    spec = snap.spec;
    specGrouped = Boolean(snap.grouped);
    if (snap.customPrices) {
      CUSTOM_PRICES = snap.customPrices;
      saveCustomPrices();
    }
    editingPriceIdx = null;
    saveJson('spec', spec);
    saveJson('specGrouped', specGrouped);
    updateCounters();
    updateUndoButtons();
    renderSpec();
    if (state.view === 'catalog' && snap.customPrices) renderCatalog();
    if (['analogs', 'layout', 'sld', 'cablesched', 'wiring'].includes(state.view)) scheduleWizRefresh(state.view);
    toast(`Повторено: ${snap.label}`);
  }

  function pushSpecRowRaw(row) {
    const accSig = row.acc && row.acc.length ? row.acc.map(a => `${a.k}:${a.q}`).sort().join(',') : '';
    const u = resolveItemUrl(row);
    const uk = inferUrlKind(u, row.uk);
    const ex = spec.find(r => r.b === row.b && r.s === row.s && (r.accSig || '') === accSig);
    if (ex) {
      ex.q += (Number(row.q) || 1);
      if (!ex.u && u) { ex.u = u; ex.uk = uk; }
      if (!ex.sec && row.sec) ex.sec = row.sec;
    } else {
      const next = {
        b: row.b, s: row.s, n: row.n, q: Number(row.q) || 1, p: row.p ?? null,
        u, uk, role: row.role || '', k: row.k || '',
        sec: row.sec || (specGrouped ? classifyBomSection(row) : ''),
        acc: row.acc || null, accSig,
      };
      spec.push(next);
    }
    justAddedKey = `${row.b}|${row.s}`;
    setTimeout(() => { justAddedKey = ''; }, 1200);
    const badge = $('#specCount');
    if (badge) { badge.classList.remove('pop'); void badge.offsetWidth; badge.classList.add('pop'); }
  }

  function pushSpecRow(row, opts = {}) {
    if (opts.noUndo) {
      pushSpecRowRaw(row);
      return;
    }
    commitSpecMutation(`Добавлено: ${row.s}`, () => { pushSpecRowRaw(row); });
  }
  function addToSpec(item, opts) { pushSpecRow(item, opts); }

  function renderPresetCardsHtml(compact = false) {
    return `<div class="preset-grid">${STARTER_TEMPLATES.map(t => `<button type="button" class="preset-card" data-applytpl="${esc(t.id)}">
      <div class="preset-card-head">
        <strong>${esc(t.title)}</strong>
        <span class="tag info">${esc(t.badge)}</span>
      </div>
      ${compact ? '' : `<div class="preset-card-desc">${esc(t.desc)}</div>`}
      <div class="preset-card-meta"><span>${esc(t.meta)}</span><span>1 клик →</span></div>
    </button>`).join('')}</div>`;
  }

  function openTemplatesModal() {
    const dlg = $('#templatesDlg');
    const body = $('#templatesBody');
    if (!dlg || !body) return;
    tplMode = spec.length ? 'replace' : 'replace';
    const modeBar = spec.length ? `<div class="row-gap" style="justify-content:space-between;margin-bottom:12px">
      <span class="small muted">В спецификации уже есть <b>${spec.length}</b> поз. Выберите режим загрузки (отмена по <code>Ctrl+Z</code>):</span>
      <div class="seg" role="group" aria-label="Режим применения шаблона">
        <button type="button" class="${tplMode === 'replace' ? 'on' : ''}" data-tplmode="replace">Заменить текущую</button>
        <button type="button" class="${tplMode === 'append' ? 'on' : ''}" data-tplmode="append">Добавить к текущей</button>
      </div>
    </div>` : '<p class="small muted" style="margin:0 0 12px">Выберите типовой промышленный шкаф — ConfRust мгновенно соберёт спецификацию из реальных артикулов каталога с ценами, ссылками и разбивкой по разделам.</p>';
    body.innerHTML = `${modeBar}${renderPresetCardsHtml(false)}`;
    if (!dlg.open) dlg.showModal();
  }

  async function applyStarterTemplate(tplId, mode = 'replace') {
    const tpl = STARTER_TEMPLATES.find(t => t.id === tplId);
    if (!tpl) return;
    const post = (url, body) => api(url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
    const btns = document.querySelectorAll(`[data-applytpl="${tplId}"]`);
    btns.forEach(b => { b.disabled = true; });
    try {
      const built = [];
      const addBom = (rows, fallbackSec) => {
        for (const r of (rows || [])) {
          const u = resolveItemUrl(r);
          built.push({
            b: r.b, s: r.s, n: r.n, q: Number(r.q) || 1, p: r.p ?? null,
            u, uk: inferUrlKind(u, r.uk), role: r.role || '', k: r.k || '',
            sec: fallbackSec || classifyBomSection(r),
          });
        }
      };
      const addSearchHit = (res, q, role, sec) => {
        const it = (res?.items || [])[0];
        if (!it) return;
        const u = resolveItemUrl(it);
        built.push({ b: it.b, s: it.s, n: it.n, q, p: it.p ?? null, u, uk: inferUrlKind(u, it.uk), role, k: it.k || '', sec });
      };

      if (tplId === 'pump_owen') {
        const [plcR, drvR, cabR, termR] = await Promise.all([
          post('/api/wiz/owen_plc', { kind: 'plc', di: 16, do: 8, ai: 4, ao: 2, fdi: 0, eth: true, rs485: true, expand: true, add_psu: true, add_pm: false }),
          post('/api/wiz/drive', { kw: 4, phs: '3Ф 380В', duty: 'norm', mode: 'vfd', add_cb: true, add_motor: false }),
          post('/api/wiz/cabinet', { src: 'dim', h: 800, w: 600, d: 300, ip: 'IP54', mat: 'metal', tol: 'fit' }),
          api('/api/items?brand=cw&q=CTS2.5UN&limit=2'),
        ]);
        const plcKit = (plcR.kits || []).find(k => /плк210/i.test(k.title + (k.bom?.[0]?.n || ''))) || (plcR.kits || [])[0];
        const drvKit = (drvR.kits || []).find(k => k.brand === 'o' || k.brand === 'v') || (drvR.kits || [])[0];
        const cabKit = (cabR.kits || [])[0];
        if (drvKit) addBom(drvKit.bom);
        if (plcKit) addBom(plcKit.bom, 'АСУ ТП / ПЛК');
        addSearchHit(termR, 20, 'Клеммы DIN XT1', 'Корпус и монтаж');
        if (cabKit) addBom(cabKit.bom, 'Корпус и монтаж');
      } else if (tplId === 'board_63a') {
        const [brdR, mtrR, cabR] = await Promise.all([
          post('/api/wiz/board', { phs: '3p', in_type: 'mcb', in_cur: 63, rcd: true, uzo_leak: 30, spd: true, l16: 8, l10: 4, l3p: 2, avdt: 2, spare: 25 }),
          post('/api/wiz/meter', { phs: '3p', cur: 63, tariff: 'multi', rs485: true, prot: 'meandr', avr: 'none', add_box: false }),
          post('/api/wiz/cabinet', { src: 'fill', mod18: 48, plc_mods: 0, drives: 0, mccb: 0, spare: 25, ip: 'IP54', mat: 'metal', tol: 'fit' }),
        ]);
        const brdKit = (brdR.kits || []).find(k => k.brand === 'i' || k.brand === 'k') || (brdR.kits || [])[0];
        const mtrKit = (mtrR.kits || [])[0];
        const cabKit = (cabR.kits || [])[0];
        if (mtrKit) addBom(mtrKit.bom, 'Ввод и учёт');
        if (brdKit) addBom(brdKit.bom);
        if (cabKit) addBom(cabKit.bom, 'Корпус и монтаж');
      } else if (tplId === 'kip_exi') {
        const [exiR, plcR, psuR, termR, cabR] = await Promise.all([
          api('/api/items?brand=ka&cat=ka_exi&limit=6'),
          post('/api/wiz/owen_plc', { kind: 'plc', di: 16, do: 8, ai: 8, ao: 2, fdi: 0, eth: true, rs485: true, expand: true, add_psu: true, add_pm: false }),
          api('/api/items?brand=mw&q=HDR-60-24&limit=2'),
          api('/api/items?brand=cw&q=CTS2.5UN&limit=2'),
          post('/api/wiz/cabinet', { src: 'dim', h: 800, w: 600, d: 250, ip: 'IP65', mat: 'metal', tol: 'fit' }),
        ]);
        const exiItems = exiR.items || [];
        const pickExi = (re, qty, role) => {
          const it = exiItems.find(x => re.test(x.s + ' ' + x.n));
          if (it) addSearchHit({ items: [it] }, qty, role, 'АСУ ТП / ПЛК');
        };
        pickExi(/5131/i, 4, 'Барьер AI 4–20 мА [Ex ia]');
        pickExi(/5241/i, 4, 'Барьер DI NAMUR [Ex ia]');
        pickExi(/5331/i, 2, 'Барьер AO клапан [Ex ia]');
        pickExi(/НПСИ/i, 2, 'Нормирующий преобр. ТС');
        const plcKit = (plcR.kits || [])[0];
        if (plcKit) addBom(plcKit.bom, 'АСУ ТП / ПЛК');
        addSearchHit(psuR, 1, 'Резервный БП =24 В DC', 'АСУ ТП / ПЛК');
        addSearchHit(termR, 24, 'Клеммы искробезопасн. XT', 'Корпус и монтаж');
        const cabKit = (cabR.kits || [])[0];
        if (cabKit) addBom(cabKit.bom, 'Корпус и монтаж');
      } else if (tplId === 'avr_100a') {
        const avrR = await post('/api/wiz/avr', { scheme: 'grid_gen', current_a: 100, poles: '3P', arch: 'auto', ctrl: 'plc', ups_ctrl: true, add_cab: true });
        const avrKit = (avrR.kits || []).find(k => k.sum > 0) || (avrR.kits || [])[0];
        if (avrKit) addBom(avrKit.bom);
      }

      if (!built.length) {
        toast('Не удалось подобрать позиции для шаблона — попробуйте другой шаблон.');
        return;
      }

      const replace = mode === 'replace';
      commitSpecMutation(`Шаблон «${tpl.title}»`, () => {
        if (replace) spec = [];
        specGrouped = true;
        for (const r of built) pushSpecRowRaw(r);
      }, { toastUndo: true, toastMsg: `Собран шаблон «${tpl.title}» (${built.length} поз.)` });

      const dlg = $('#templatesDlg');
      if (dlg && dlg.open) dlg.close();
      if (state.view === 'layout') refreshWizardResults('layout');
      if (state.view === 'analogs') refreshWizardResults('analogs');
    } catch (e) {
      toast(`Не удалось собрать шаблон: ${e.message}`);
    } finally {
      btns.forEach(b => { b.disabled = false; });
    }
  }

  function renderProjectsDrawer() {
    const dr = $('#projDrawer');
    dr.hidden = !projDrawerOpen;
    if (!projDrawerOpen) return;
    dr.querySelectorAll('[data-projtab]').forEach(b => b.classList.toggle('on', b.dataset.projtab === projTab));
    if (projTab === 'lan') {
      $('#projList').innerHTML = SHARED_PROJECTS.length
        ? SHARED_PROJECTS.map(p => `<div class="proj-item">
            <button type="button" class="name" data-lanload="${esc(p.id)}" title="${esc(p.author || 'LAN')} · ${(p.rows || []).length} поз.">${esc(p.name)} <span class="muted">(${(p.rows || []).length})</span></button>
            <div class="proj-item-acts">
              <button type="button" class="icon-btn" style="width:22px;height:22px;font-size:12px" data-projdiff="lan|${esc(p.id)}" title="Сравнить ревизию с текущей спецификацией (BOM Diff)">⇄</button>
              <button type="button" class="icon-btn" style="width:22px;height:22px;font-size:14px" data-landel="${esc(p.id)}" title="Удалить с сервера">×</button>
            </div>
          </div>`).join('')
        : '<div class="small muted" style="padding:4px 2px">На сервере LAN пока нет общих проектов. Нажмите «В LAN».</div>';
      return;
    }
    const names = Object.keys(projects).sort();
    $('#projList').innerHTML = names.length
      ? names.map(nm => {
          const rows = projects[nm] || [];
          return `<div class="proj-item">
            <button type="button" class="name" data-projload="${esc(nm)}" title="Загрузить проект (${rows.length} поз.)">${esc(nm)} <span class="muted">(${rows.length})</span></button>
            <div class="proj-item-acts">
              <button type="button" class="icon-btn" style="width:22px;height:22px;font-size:12px" data-projdiff="local|${esc(nm)}" title="Сравнить с текущей спецификацией (BOM Diff)">⇄</button>
              <button type="button" class="icon-btn" style="width:22px;height:22px;font-size:14px" data-projdel="${esc(nm)}" title="Удалить">×</button>
            </div>
          </div>`;
        }).join('')
      : '<div class="small muted" style="padding:4px 2px">Нет сохранённых проектов — нажмите «📸 Рев.» чтобы снять ревизию</div>';
  }

  async function refreshWorkspace() {
    try {
      const ws = await api('/api/workspace');
      SHARED_PROJECTS = ws.shared_projects || [];
      SHARED_PRICES = ws.shared_prices || {};
      renderSpec();
      if (projDrawerOpen && projTab === 'lan') renderProjectsDrawer();
    } catch {}
  }

  function docMetaObj() {
    return {
      project: DOC_META.project || '',
      object: DOC_META.object || '',
      customer: DOC_META.customer || '',
      author: DOC_META.author || $('#profName')?.textContent || '',
    };
  }

  function flattenArbitraryRows(arr) {
    const out = [];
    for (const r of (arr || [])) {
      const ep = effPrice(r.b, r.s, r.p);
      out.push({ b: r.b, s: r.s, n: r.n, role: r.role || '', q: Number(r.q) || 1, p: ep.p, u: r.u || '' });
      if (r.acc && r.acc.length) {
        for (const a of r.acc) {
          const aep = effPrice(a.b, a.s, a.p);
          out.push({ b: a.b, s: a.s, n: `  ↳ ${a.n}`, role: `к ${r.s}`, q: (Number(a.q) || 1) * (Number(r.q) || 1), p: aep.p, u: a.u || '' });
        }
      }
    }
    return out;
  }

  async function openBomDiff(baseName, baseRawRows, baseMult = 1) {
    const dlg = $('#diffDlg');
    $('#diffBody').innerHTML = '<div class="loading-row">Сравнение ревизий на Rust…</div>';
    if (!dlg.open) dlg.showModal();
    const d = await api('/api/bom/diff', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        base_name: baseName,
        curr_name: 'Текущая спецификация',
        base_rows: flattenArbitraryRows(baseRawRows),
        curr_rows: flattenSpecForExport(),
        base_mult: baseMult,
        curr_mult: specMult,
      }),
    });
    LAST_DIFF = d;
    const allRows = [
      ...(d.added || []).map(r => ({ ...r, badge: '+ Добавлено', cls: 'diff-tr-added', tag: 'ok' })),
      ...(d.removed || []).map(r => ({ ...r, badge: '− Удалено', cls: 'diff-tr-removed', tag: 'err' })),
      ...(d.changed || []).map(r => ({ ...r, badge: 'Δ Изменено', cls: 'diff-tr-changed', tag: 'warn' })),
    ];
    const tbl = allRows.length
      ? `<div class="tbl-wrap"><table class="data"><thead><tr><th>Статус</th><th>Позиция</th><th class="num">Было → Стало</th><th class="num">Δ суммы</th></tr></thead><tbody>
          ${allRows.map(r => `<tr class="${r.cls}">
            <td><span class="tag ${r.tag}">${r.badge}</span></td>
            <td>${brandBadge(r.b)} <span class="mono small">${esc(r.s)}</span><div class="t-sub">${esc(r.n)}</div></td>
            <td class="num mono">${r.old_q} → <strong>${r.new_q}</strong></td>
            <td class="num mono"><strong>${r.delta_sum > 0 ? '+' : ''}${rub(r.delta_sum)}</strong></td>
          </tr>`).join('')}
        </tbody></table></div>`
      : '<div class="flag-box ok">Изменений нет — спецификации полностью идентичны!</div>';

    $('#diffBody').innerHTML = `
      <div class="row-gap" style="justify-content:space-between;margin-bottom:10px">
        <span class="small muted">База: <b>${esc(d.base_name)}</b> (${d.base_count} поз.) → Текущая (${d.curr_count} поз.)</span>
        <button type="button" class="btn sm primary" id="diffCopyBtn">📋 Копировать отчёт изменений</button>
      </div>
      ${kpiHtml([
        ['Базовая сумма', rub(d.base_total), `${d.base_count} поз.`],
        ['Текущая сумма', rub(d.curr_total), `${d.curr_count} поз.`],
        ['Разница Δ', `${d.delta_total > 0 ? '+' : ''}${rub(d.delta_total)}`, `${d.delta_pct > 0 ? '+' : ''}${d.delta_pct}%`],
        ['Изменений', `+${d.added.length} / −${d.removed.length} / Δ${d.changed.length}`, `без изм.: ${d.unchanged_count}`],
      ])}
      ${tbl}`;
  }

  async function openProjectDashboard() {
    const dlg = $('#dashDlg');
    $('#dashBody').innerHTML = '<div class="loading-row">Расчёт готовности проекта на Rust…</div>';
    if (!dlg.open) dlg.showModal();
    const d = await api('/api/project/dashboard', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ rows: flattenSpecForExport(), mult: specMult, meta: docMetaObj() }),
    });
    const col = d.score >= 85 && d.errors_count === 0 ? '#16a34a' : d.score >= 60 ? '#d97706' : '#dc2626';
    const r = 38, circ = 2 * Math.PI * r;
    const dashOff = circ * (1 - Math.min(100, Math.max(0, d.score)) / 100);
    const savedNames = Object.keys(projects).sort();
    const quickDiffBtns = savedNames.slice(0, 4).map(nm => `<button type="button" class="btn sm" data-projdiff="local|${esc(nm)}">⇄ Diff с «${esc(nm)}»</button>`).join('');

    const bundleCnt = (d.bundle_files || []).length || 11;
    $('#dashBody').innerHTML = `
      <div class="dash-hero">
        <div class="dash-gauge">
          <svg viewBox="0 0 92 92">
            <circle cx="46" cy="46" r="${r}" fill="none" stroke="var(--line)" stroke-width="8"/>
            <circle cx="46" cy="46" r="${r}" fill="none" stroke="${col}" stroke-width="8" stroke-linecap="round" stroke-dasharray="${circ.toFixed(1)}" stroke-dashoffset="${dashOff.toFixed(1)}"/>
          </svg>
          <div class="dash-gauge-val"><strong style="color:${col}">${d.score}%</strong><span>готовность</span></div>
        </div>
        <div style="flex:1;min-width:220px">
          <h4 style="margin:0 0 4px;font-size:16px">${esc(d.grade)}</h4>
          <div class="small muted">Позиций: <b>${d.total_rows}</b> · Сумма с НДС: <b class="mono">${rub(d.total_sum)}</b> · РФ-доля: <b>${d.rf_share_pct}%</b> · DIN: ~${d.est_din_mods} мод. · Тепло: ~${d.est_heat_w} Вт</div>
          <div class="row-gap" style="margin-top:10px">
            <button type="button" class="btn sm primary" id="dashZipBtn"${spec.length ? '' : ' disabled'}>⬇ Скачать комплект .ZIP (${bundleCnt} файлов)</button>
            <button type="button" class="btn sm" id="dashSnapBtn"${spec.length ? '' : ' disabled'}>📸 Снять ревизию</button>
            ${quickDiffBtns}
          </div>
        </div>
      </div>
      <div class="dash-checks">
        ${(d.checks || []).map(c => `<div class="dash-chk ${c.status}">
          <div style="min-width:0">
            <strong style="font-size:13px">${c.status === 'ok' ? '✓ ' : c.status === 'err' ? '⚠ ' : '• '}${esc(c.title)}</strong>
            <div class="small muted" style="margin-top:2px">${esc(c.detail)}</div>
          </div>
          ${c.action_view ? `<button type="button" class="btn sm" data-dashgo="${esc(c.action_view)}">Открыть</button>` : ''}
        </div>`).join('')}
      </div>
      <div class="small muted" style="font-weight:700;text-transform:uppercase;margin-bottom:6px">Состав пакетного экспорта .ZIP (${bundleCnt} файлов в 1 клик)</div>
      <div class="dash-bundle-grid">
        ${(d.bundle_files || []).map(([fn, desc]) => `<div class="dash-bundle-item"><code>${esc(fn)}</code><span class="muted">${esc(desc)}</span></div>`).join('')}
      </div>`;
  }

  async function openAudit() {
    const dlg = $('#auditDlg');
    $('#auditBody').innerHTML = '<div class="loading-row">Выполняю инженерный аудит на Rust…</div>';
    if (!dlg.open) dlg.showModal();
    if (!spec.length) {
      $('#auditBody').innerHTML = '<div class="empty-row">Добавьте позиции в спецификацию для запуска аудита.</div>';
      return;
    }
    const d = await api('/api/bom/audit', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ rows: flattenSpecForExport(), mult: specMult }),
    });
    LAST_AUDIT = d;
    const shareBar = d.brand_shares.length ? `<div class="share-bar">${d.brand_shares.map(s => `<div class="share-seg" style="width:${Math.max(2, s.pct)}%;background:${s.color}" title="${esc(s.brand_name)}: ${rub(s.sum)} (${s.pct}%)"></div>`).join('')}</div>
      <div class="row-gap small">${d.brand_shares.map(s => `<span><span class="dot" style="background:${s.color};margin-right:4px"></span>${esc(s.brand_name)}: <b>${s.pct}%</b> (${s.items})</span>`).join('')}</div>` : '';
    const findingsHtml = d.findings.length ? d.findings.map((f, i) => `
      <div class="audit-item ${f.severity}">
        <div style="flex:1;min-width:220px">
          <strong style="font-size:13.5px">${esc(f.title)}</strong>
          <div class="small" style="margin-top:2px;color:var(--ink-2)">${esc(f.detail)}</div>
        </div>
        <div class="row-gap">
          ${f.suggest_item ? `<button type="button" class="btn sm primary" data-audadd="${i}">＋ Добавить ${esc(f.suggest_item.s)} (${f.suggest_qty} шт.)</button>` : ''}
          ${f.action_view ? `<button type="button" class="btn sm" data-audgo="${esc(f.action_view)}">Открыть</button>` : ''}
        </div>
      </div>`).join('') : '<div class="flag-box ok" style="margin-top:10px">Критичных замечаний не выявлено! Состав спецификации сбалансирован.</div>';

    $('#auditBody').innerHTML = kpiHtml([
      ['Итого с НДС', rub(d.total_sum), `с ценой: ${d.priced_rows} · б/ц: ${d.unpriced_rows}`],
      ['Загрузка DIN', `~${d.est_din_mods} мод.`, 'оценка'],
      ['Тепловыделение', `${d.est_heat_w} Вт`, 'оценка'],
      ['Замечаний', d.findings.length, d.findings.some(f => f.severity === 'err') ? 'есть критичные' : 'проверка'],
    ]) + (shareBar ? `<div class="panel" style="padding:10px 12px;margin-bottom:12px"><div class="small muted" style="font-weight:600">Распределение стоимости по брендам</div>${shareBar}</div>` : '') + findingsHtml;
  }

  function buildChecklistPlainText() {
    const m = docMetaObj();
    const lines = [];
    lines.push(`ЧЕК-ЛИСТ СБОРКИ И ПРОВЕРКИ НКУ${m.project ? ` — ${m.project}` : ''}`);
    if (m.object || m.customer) lines.push([m.object && `Объект: ${m.object}`, m.customer && `Заказчик: ${m.customer}`].filter(Boolean).join(' | '));
    lines.push(`Дата: ${new Date().toLocaleDateString('ru-RU')} | Позиций: ${spec.length}`);
    lines.push('');
    const bySec = new Map();
    for (const s of BOM_SECTIONS) bySec.set(s, []);
    for (const r of spec) {
      const sec = r.sec || classifyBomSection(r);
      if (!bySec.has(sec)) bySec.set(sec, []);
      bySec.get(sec).push(r);
    }
    let idx = 0;
    for (const [sec, rows] of bySec.entries()) {
      if (!rows.length) continue;
      lines.push(`=== ${sec} ===`);
      for (const r of rows) {
        idx += 1;
        const bName = BRAND_MAP[r.b]?.name || r.b;
        lines.push(`[ ] ${idx}. ${bName} ${r.s} — ${r.n}${r.role ? ` (${r.role})` : ''} — ${r.q} шт.`);
        for (const a of (r.acc || [])) {
          lines.push(`    [ ] ↳ ${a.s} — ${a.n} — ${a.q * r.q} шт.`);
        }
      }
      lines.push('');
    }
    lines.push('Собрал: _______________  Проверил ОТК: _______________');
    return lines.join('\n');
  }

  function renderDocPreview() {
    const m = docMetaObj();
    const exp = flattenSpecForExport();
    const baseTot = exp.reduce((s, r) => s + (r.p != null ? r.p * specMult * r.q : 0), 0);
    const fin = computeSpecFinancials(baseTot);
    let bodyHtml = '';
    if (DOC_MODE === 'gost') {
      bodyHtml = `<h4>СПЕЦИФИКАЦИЯ ОБОРУДОВАНИЯ, ИЗДЕЛИЙ И МАТЕРИАЛОВ (ГОСТ Р 21.1101-2013, Форма 7)</h4>
         <p>${[m.project && `Шифр: ${m.project}`, m.object && `Объект: ${m.object}`, m.customer && `Заказчик: ${m.customer}`, m.author && `Разработал: ${m.author}`].filter(Boolean).map(esc).join(' &nbsp;|&nbsp; ')}</p>
         <table><thead><tr><th>Поз.</th><th>Наименование и техническая характеристика</th><th>Тип, марка</th><th>Код</th><th>Изготовитель</th><th>Ед.</th><th>Кол.</th><th>Масса, кг</th><th>Примечание</th></tr></thead><tbody>
         ${exp.map((r, i) => `<tr><td style="text-align:center">${i + 1}</td><td>${esc(r.n)}</td><td>${esc(BRAND_MAP[r.b]?.name || r.b)} ${esc(r.s)}</td><td style="text-align:center">${esc(r.s)}</td><td style="text-align:center">${esc(BRAND_MAP[r.b]?.name || r.b)}</td><td style="text-align:center">${/кабель|гофротруб/i.test(r.n) ? 'м' : 'шт.'}</td><td style="text-align:center">${r.q}</td><td></td><td>${esc(r.role)}</td></tr>`).join('')}
         </tbody></table>`;
    } else if (DOC_MODE === 'checklist') {
      const bySec = new Map();
      for (const s of BOM_SECTIONS) bySec.set(s, []);
      for (const r of spec) {
        const sec = r.sec || classifyBomSection(r);
        if (!bySec.has(sec)) bySec.set(sec, []);
        bySec.get(sec).push(r);
      }
      let pos = 0;
      const rowsHtml = [];
      for (const [sec, items] of bySec.entries()) {
        if (!items.length) continue;
        rowsHtml.push(`<tr class="chk-sec-tr"><td colspan="8">${esc(sec)} (${items.length})</td></tr>`);
        for (const r of items) {
          pos += 1;
          const bName = BRAND_MAP[r.b]?.name || r.b;
          rowsHtml.push(`<tr>
            <td style="text-align:center">${pos}</td>
            <td><strong>${esc(bName)}</strong><br><span class="mono">${esc(r.s)}</span></td>
            <td>${esc(r.n)}${r.role ? `<br><span style="color:#475569">Роль: ${esc(r.role)}</span>` : ''}</td>
            <td style="text-align:center;font-weight:700">${r.q}</td>
            <td class="chk-box-cell">☐</td>
            <td class="chk-box-cell">☐</td>
            <td class="chk-box-cell">☐</td>
            <td></td>
          </tr>`);
          for (const a of (r.acc || [])) {
            rowsHtml.push(`<tr>
              <td></td>
              <td class="mono">↳ ${esc(a.s)}</td>
              <td>↳ ${esc(a.n)}</td>
              <td style="text-align:center">${a.q * r.q}</td>
              <td class="chk-box-cell">☐</td>
              <td class="chk-box-cell">☐</td>
              <td class="chk-box-cell">☐</td>
              <td>к ${esc(r.s)}</td>
            </tr>`);
          }
        }
      }
      const totQty = spec.reduce((a, r) => a + (Number(r.q) || 0), 0);
      bodyHtml = `<h4>ЧЕК-ЛИСТ СБОРКИ, КОМПЛЕКТАЦИИ И ПСИ ШКАФА НКУ</h4>
        <p>${[m.project && `Шифр: ${m.project}`, m.object && `Объект: ${m.object}`, m.customer && `Заказчик: ${m.customer}`, `Дата: ${new Date().toLocaleDateString('ru-RU')}`, `Позиций: ${spec.length} (${totQty} шт.)`].filter(Boolean).map(esc).join(' &nbsp;|&nbsp; ')}</p>
        <table><thead><tr><th>№</th><th>Бренд / Артикул</th><th>Наименование и назначение</th><th>Кол.</th><th>Наличие</th><th>Монтаж</th><th>Прозвонка</th><th>Примечание</th></tr></thead><tbody>
        ${rowsHtml.length ? rowsHtml.join('') : '<tr><td colspan="8" style="text-align:center;padding:16px">Спецификация пуста</td></tr>'}
        </tbody></table>
        <div class="chk-signoff">
          <div><strong>Комплектация проверена:</strong><br><br>________________ / _______________</div>
          <div><strong>Монтаж и прозвонка выполнены:</strong><br><br>________________ / _______________</div>
          <div><strong>ОТК / Приёмка ПСИ:</strong><br><br>________________ / «___» ______ 2026</div>
        </div>`;
    } else {
      const vatLbl = fin.vatMode === 'no_vat' ? 'без НДС' : 'с НДС';
      const metaParts = [
        m.project && `Проект: ${m.project}`,
        m.object && `Объект: ${m.object}`,
        m.customer && `Заказчик: ${m.customer}`,
        m.author && `Менеджер/инженер: ${m.author}`,
        `Коэф.: ${specMult}`,
        fin.vatMode === 'no_vat' ? 'Режим: без НДС' : 'НДС 20% включён',
      ].filter(Boolean);
      let equipTot = 0;
      const itemRows = exp.map((r, i) => {
        const unit = r.p != null ? r.p * specMult * fin.unitFactor : null;
        const sum = unit != null ? unit * r.q : null;
        if (sum != null) equipTot += sum;
        return `<tr><td style="text-align:center">${i + 1}</td><td>${esc(BRAND_MAP[r.b]?.name || r.b)}</td><td>${esc(r.s)}</td><td>${esc(r.n)}</td><td style="text-align:center">${r.q}</td><td style="text-align:right">${unit != null ? nf.format(Math.round(unit)) : 'по запросу'}</td><td style="text-align:right">${sum != null ? nf.format(Math.round(sum)) : '—'}</td></tr>`;
      }).join('');
      const asmRow = fin.assembly > 0
        ? `<tr><td style="text-align:center">${exp.length + 1}</td><td>Услуги</td><td>ПНР</td><td>Сборка шкафа, монтаж и пусконаладочные работы (ПНР)</td><td style="text-align:center">1</td><td style="text-align:right">${nf.format(Math.round(fin.assembly))}</td><td style="text-align:right">${nf.format(Math.round(fin.assembly))}</td></tr>`
        : '';
      const grand = equipTot + fin.assembly;
      const vatTxt = fin.vatMode === 'no_vat'
        ? `ИТОГО без НДС (НДС 20% сверху: ${nf.format(Math.round(grand * 0.2))} ₽; всего с НДС: ${nf.format(Math.round(grand * 1.2))} ₽):`
        : `ИТОГО с НДС (в т.ч. НДС 20%: ${nf.format(Math.round(grand * 20 / 120))} ₽):`;
      bodyHtml = `<h4>КОММЕРЧЕСКОЕ ПРЕДЛОЖЕНИЕ</h4>
         <p>${metaParts.map(esc).join(' &nbsp;|&nbsp; ')}</p>
         <table><thead><tr><th>№</th><th>Бренд</th><th>Артикул</th><th>Наименование</th><th>Кол.</th><th>Цена ${vatLbl}, ₽</th><th>Сумма, ₽</th></tr></thead><tbody>
         ${itemRows}${asmRow}
         <tr><td colspan="6" style="text-align:right;font-weight:700">${vatTxt}</td><td style="text-align:right;font-weight:700">${nf.format(Math.round(grand))} ₽</td></tr>
         </tbody></table>`;
    }
    const el = $('#docPreviewBox');
    if (el) el.innerHTML = bodyHtml;
    const chkCopyBtn = $('#docCopyChecklistBtn');
    if (chkCopyBtn) chkCopyBtn.hidden = DOC_MODE !== 'checklist';
  }

  function openDocModal(forceMode = null) {
    if (forceMode) DOC_MODE = forceMode;
    const dlg = $('#docDlg');
    const m = docMetaObj();
    $('#docBody').innerHTML = `
      <div class="no-print">
        <div class="wiz-form" style="grid-template-columns:repeat(auto-fill,minmax(190px,1fr));margin-bottom:10px">
          <div class="field"><label>Проект / Шифр</label><input type="text" id="dmProject" value="${esc(m.project)}" placeholder="АСУ-01/2026"></div>
          <div class="field"><label>Объект</label><input type="text" id="dmObject" value="${esc(m.object)}" placeholder="Щит автоматики ЦТП"></div>
          <div class="field"><label>Заказчик</label><input type="text" id="dmCustomer" value="${esc(m.customer)}" placeholder="ООО «...»"></div>
          <div class="field"><label>Разработал</label><input type="text" id="dmAuthor" value="${esc(m.author)}" placeholder="Инженер"></div>
        </div>
        <div class="row-gap" style="justify-content:space-between;margin-bottom:6px">
          <div class="seg">
            <button type="button" class="${DOC_MODE === 'kp' ? 'on' : ''}" data-docmode="kp">КП (цены и НДС)</button>
            <button type="button" class="${DOC_MODE === 'gost' ? 'on' : ''}" data-docmode="gost">ГОСТ Р 21.1101</button>
            <button type="button" class="${DOC_MODE === 'checklist' ? 'on' : ''}" data-docmode="checklist">Чек-лист сборки</button>
          </div>
          <div class="row-gap">
            <button type="button" class="btn sm" id="docCopyChecklistBtn"${DOC_MODE === 'checklist' ? '' : ' hidden'}>Копировать чек-лист</button>
            <button type="button" class="btn sm primary" id="docDocxBtn">Word .docx (ГОСТ)</button>
            <button type="button" class="btn sm primary" id="docXlsxBtn">Excel .xlsx (2 листа)</button>
            <button type="button" class="btn sm" id="docPrintBtn">🖨 Печать / PDF</button>
          </div>
        </div>
      </div>
      <div class="doc-preview" id="docPreviewBox"></div>`;
    renderDocPreview();
    if (!dlg.open) dlg.showModal();
  }

  let HINTS_COLLAPSED = false;

  function renderSmartHints() {
    const box = $('#specSmartHints');
    if (!box) return;
    const active = (LAST_HINTS || []).filter(h => !DISMISSED_HINTS.has(h.id));
    if (!spec.length || !active.length) {
      box.hidden = true;
      box.innerHTML = '';
      return;
    }
    box.hidden = false;
    const cards = active.map(h => `<div class="smart-hint-card ${h.severity}">
      <div class="smart-hint-head"><span>${h.severity === 'err' ? '⚠ ' : ''}${esc(h.title)}</span><button type="button" class="icon-btn" style="width:18px;height:18px;font-size:13px" data-hdismiss="${esc(h.id)}" title="Скрыть">×</button></div>
      <div class="smart-hint-why">${esc(h.why)}</div>
      <div class="smart-hint-fixes">${(h.fixes || []).map((f, fi) => `<button type="button" class="hint-fix-btn" data-hfix="${esc(h.id)}|${fi}">＋ ${esc(f.label)}</button>`).join('')}</div>
    </div>`).join('');
    box.innerHTML = `<div class="smart-hints-bar"><span>⚡ Умный контроль (${active.length})</span><button type="button" class="linkbtn" style="font-size:11px;padding:0" data-htoggle="1">${HINTS_COLLAPSED ? 'Развернуть ▾' : 'Свернуть ▴'}</button></div>${HINTS_COLLAPSED ? '' : `<div class="smart-hints-list">${cards}</div>`}`;
  }

  function scheduleHintsRefresh() {
    clearTimeout(hintsTimer);
    if (!spec.length) { LAST_HINTS = []; renderSmartHints(); return; }
    hintsTimer = setTimeout(async () => {
      try {
        const res = await api('/api/bom/hints', {
          method: 'POST', headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ rows: flattenSpecForExport() }),
        });
        LAST_HINTS = res.hints || [];
        renderSmartHints();
      } catch {}
    }, 120);
  }

  function renderSpecTkpBar() {
    const bar = $('#specTkpBar');
    if (!bar) return;
    if (!TKP_STATE.activeId || !TKP_STATE.detail) {
      bar.hidden = true; bar.innerHTML = ''; return;
    }
    const sec = (TKP_STATE.detail.project.sections || []).find(s => s.id === TKP_STATE.activeSecId);
    bar.hidden = false;
    bar.innerHTML = `<strong title="${esc(TKP_STATE.detail.project.name)}">ТКП: ${esc(sec ? sec.title : TKP_STATE.detail.project.name)}</strong>
      <button type="button" class="btn sm" id="pushSpecToTkpBtn" style="height:22px;padding:0 6px;font-size:10.5px">→ В узел</button>`;
  }

  function renderSpecBulkBar() {
    const bar = $('#specBulkBar');
    if (!bar) return;
    if (!spec.length) {
      bar.hidden = true;
      bar.innerHTML = '';
      return;
    }
    bar.hidden = false;
    bar.innerHTML = `
      <span class="small muted" style="font-weight:600">Пакет:</span>
      <div class="row-gap" style="gap:4px">
        <button type="button" class="btn sm" data-specbulk="rf" title="Заменить все позиции на аналоги РФ в 1 клик (с Undo)">РФ-аналоги</button>
        <button type="button" class="btn sm" data-specbulk="x2" title="Умножить кол-во всех позиций ×2 (2 шкафа)">×2</button>
        <button type="button" class="btn sm" data-specbulk="x3" title="Умножить кол-во всех позиций ×3 (3 шкафа)">×3</button>
        <button type="button" class="btn sm" data-specbulk="tsv" title="Скопировать таблицу для Excel (TSV)">TSV</button>
        <button type="button" class="btn sm" data-specbulk="links" title="Скопировать прямые ссылки поставщикам">↗ Ссылки</button>
      </div>`;
  }

  async function copySpecLinks() {
    if (!spec.length) { toast('Спецификация пуста'); return; }
    const lines = [];
    let idx = 0;
    const fmtRow = (r, isAcc = false, qtyOverride = null) => {
      const q = qtyOverride != null ? qtyOverride : r.q;
      const u = resolveItemUrl(r) || '—';
      const bName = BRAND_MAP[r.b]?.name || r.b;
      if (isAcc) return `   ↳ ${r.n} — ${r.s} (${bName}) — ${q} шт. — ${u}`;
      idx += 1;
      return `${idx}. ${r.n} — ${r.s} (${bName}) — ${q} шт. — ${u}`;
    };
    if (specGrouped) {
      const groups = new Map();
      for (const s of BOM_SECTIONS) groups.set(s, []);
      for (const r of spec) {
        const sec = r.sec || classifyBomSection(r);
        if (!groups.has(sec)) groups.set(sec, []);
        groups.get(sec).push(r);
      }
      for (const [sec, items] of groups.entries()) {
        if (!items.length) continue;
        lines.push(`=== ${sec} ===`);
        for (const r of items) {
          lines.push(fmtRow(r));
          for (const a of (r.acc || [])) lines.push(fmtRow(a, true, a.q * r.q));
        }
      }
    } else {
      for (const r of spec) {
        lines.push(fmtRow(r));
        for (const a of (r.acc || [])) lines.push(fmtRow(a, true, a.q * r.q));
      }
    }
    const ok = await copyToClipboard(lines.join('\n'));
    toast(ok ? `Скопировано ссылок для закупки: ${idx} поз.` : 'Не удалось скопировать в буфер обмена');
  }

  function findAdjacentSpecIdx(idx, dir) {
    if (!specGrouped) {
      const t = idx + dir;
      return t >= 0 && t < spec.length ? t : -1;
    }
    const mySec = spec[idx]?.sec || classifyBomSection(spec[idx]);
    for (let j = idx + dir; j >= 0 && j < spec.length; j += dir) {
      if ((spec[j].sec || classifyBomSection(spec[j])) === mySec) return j;
    }
    return -1;
  }

  function renderSpecRowHtml(r, i) {
    const ep = effPrice(r.b, r.s, r.p);
    const unitP = ep.p;
    const lineBase = unitP != null ? unitP * specMult * r.q : null;
    const accSum = (r.acc || []).reduce((s, a) => s + ((effPrice(a.b, a.s, a.p).p || 0) * specMult * a.q * r.q), 0);
    const accCount = (r.acc || []).length;
    const accNote = accCount ? `<div class="spec-acc-tag">＋ ${accCount} аксесс. (${rub(accSum)})</div>` : '';
    const flash = justAddedKey === `${r.b}|${r.s}` ? ' just-added' : '';
    const secSel = specGrouped ? `<select class="spec-role-in" style="margin-top:2px;cursor:pointer" data-ssec="${i}" aria-label="Раздел спецификации">${BOM_SECTIONS.map(sn => `<option value="${esc(sn)}"${(r.sec || classifyBomSection(r)) === sn ? ' selected' : ''}>${esc(sn)}</option>`).join('')}</select>` : '';

    let priceCtrl = '';
    if (editingPriceIdx === i) {
      const curVal = unitP != null ? Math.round(unitP) : '';
      priceCtrl = `<span class="row-gap" style="gap:3px;flex-wrap:nowrap">
        <input type="text" inputmode="decimal" class="spec-price-in" id="specPriceInput" data-spricein="${i}" value="${curVal}" placeholder="₽/шт" style="width:72px;height:22px;padding:0 5px;border:1px solid var(--accent);border-radius:var(--r-sm);background:var(--surface);font:600 12px var(--font-mono);text-align:right">
        <button type="button" class="btn sm primary" style="height:22px;padding:0 6px;font-size:11px" data-spriceok="${i}" title="Сохранить свою цену">✓</button>
        <button type="button" class="btn sm" style="height:22px;padding:0 5px;font-size:11px" data-spricecancel title="Отмена">×</button>
      </span>`;
    } else {
      const pTxt = lineBase != null ? rub(lineBase + accSum) : 'по запросу';
      const cBadge = ep.shared ? '<span class="custom-p-badge" title="Общая цена LAN">LAN</span>' : (ep.custom ? '<span class="custom-p-badge" title="Своя цена (нажмите для изменения)">своя</span>' : '');
      priceCtrl = `<button type="button" class="spec-price-btn" data-sprice="${i}" title="Изменить цену за единицу (своя цена)">${pTxt}${cBadge}</button>`;
    }

    return `<div class="spec-row spec-item${flash}">
      <div class="spec-row-top">
        <div style="min-width:0;flex:1">
          <div class="row-gap" style="gap:4px;margin-bottom:2px">
            ${brandBadge(r.b)}
            <button type="button" class="sku-btn" style="font-size:11px;padding:1px 5px" data-copy="${esc(r.s)}" title="Скопировать артикул">${esc(r.s)}</button>
            ${siteLinkHtml(r, { compact: true })}
          </div>
          <button type="button" class="spec-row-link" data-open="${esc(r.b)}|${esc(r.s)}">${esc(r.n)}</button>
          ${accNote}
          <input type="text" class="spec-role-in" value="${esc(r.role || '')}" data-srole="${i}" placeholder="Примечание / роль…">
          ${secSel}
        </div>
        <div class="spec-row-ctrls">
          <button type="button" data-smove="${i}|-1" title="Переместить выше"${findAdjacentSpecIdx(i, -1) < 0 ? ' disabled' : ''}>↑</button>
          <button type="button" data-smove="${i}|1" title="Переместить ниже"${findAdjacentSpecIdx(i, 1) < 0 ? ' disabled' : ''}>↓</button>
          <button type="button" data-sdup="${i}" title="Дублировать строку (×2)">×2</button>
          ${(r.k || accCount) ? `<button type="button" data-sedit="${i}" title="Настроить аксессуары">⚙</button>` : ''}
          <button type="button" class="danger" data-sdel="${i}" title="Удалить позицию">×</button>
        </div>
      </div>
      <div class="spec-row-bot">
        <div class="stepper">
          <button type="button" data-sstep="${i}|-1" aria-label="Меньше">−</button>
          <input type="number" min="1" value="${r.q}" data-sqty="${i}" aria-label="Количество">
          <button type="button" data-sstep="${i}|1" aria-label="Больше">+</button>
        </div>
        ${priceCtrl}
      </div>
    </div>`;
  }

  function renderSpec() {
    const body = $('#specBody');
    const q = (state.specQ || '').trim().toLowerCase();
    $('#specFilterWrap').hidden = spec.length < 5;
    const qa = $('#specQuickAnalog');
    if (qa) qa.hidden = !spec.length;
    renderSpecBulkBar();
    renderSpecTkpBar();
    updateUndoButtons();
    if (!spec.length) {
      body.innerHTML = `<div class="spec-empty-card">
        <strong>Спецификация пока пуста</strong>
        <p>Выберите готовый шаблон шкафа в 1 клик или добавьте позиции из каталога (${META?.totals?.brands || 88} брендов):</p>
        ${renderPresetCardsHtml(true)}
        <div class="spec-empty-acts">
          <button type="button" class="btn sm" data-view="signals">＋ Подобрать ПЛК по сигналам</button>
          <button type="button" class="btn sm" id="specEmptyBulkBtn">＋ Вставить артикулы / Excel</button>
        </div>
      </div>`;
      renderTkpCalc(0, 0);
      updateCounters();
      scheduleHintsRefresh();
      return;
    }

    let total = 0, unpriced = 0;
    const matchedEntries = [];
    spec.forEach((r, i) => {
      const ep = effPrice(r.b, r.s, r.p);
      const unitP = ep.p;
      let rowSum = 0;
      if (unitP != null) { rowSum += unitP * specMult * r.q; total += unitP * specMult * r.q; } else unpriced += 1;
      if (r.acc && r.acc.length) {
        for (const a of r.acc) {
          const aep = effPrice(a.b, a.s, a.p);
          if (aep.p != null) { rowSum += aep.p * specMult * a.q * r.q; total += aep.p * specMult * a.q * r.q; } else unpriced += 1;
        }
      }
      if (q && !`${r.s} ${r.n} ${r.role || ''} ${r.sec || ''} ${BRAND_MAP[r.b]?.name || ''}`.toLowerCase().includes(q)) return;
      matchedEntries.push({ r, i, rowSum });
    });

    if (!matchedEntries.length) {
      body.innerHTML = `<div class="spec-empty">По фильтру «${esc(state.specQ)}» ничего не найдено<div style="margin-top:8px"><button type="button" class="btn sm" id="clearSpecQBtn">Сбросить фильтр</button></div></div>`;
    } else if (specGrouped) {
      const secOrder = [...BOM_SECTIONS];
      const bySec = new Map();
      for (const s of secOrder) bySec.set(s, []);
      for (const entry of matchedEntries) {
        const sec = entry.r.sec || classifyBomSection(entry.r);
        if (!bySec.has(sec)) { bySec.set(sec, []); secOrder.push(sec); }
        bySec.get(sec).push(entry);
      }
      const chunks = [];
      for (const sec of secOrder) {
        const list = bySec.get(sec) || [];
        if (!list.length) continue;
        const secTotal = list.reduce((acc, e) => acc + e.rowSum, 0);
        const isCol = collapsedSections.has(sec);
        chunks.push(`<button type="button" class="spec-sec-hdr${isCol ? ' collapsed' : ''}" data-spectglsec="${esc(sec)}">
          <span class="spec-sec-title"><span>${isCol ? '▸' : '▾'}</span><span>${esc(sec)}</span><span class="spec-sec-cnt">(${list.length})</span></span>
          <span class="spec-sec-sub">${secTotal > 0 ? rub(secTotal) : 'б/ц'}</span>
        </button>`);
        if (!isCol) {
          chunks.push(`<div class="spec-sec-body">${list.map(e => renderSpecRowHtml(e.r, e.i)).join('')}</div>`);
        }
      }
      body.innerHTML = chunks.join('');
    } else {
      body.innerHTML = matchedEntries.map(e => renderSpecRowHtml(e.r, e.i)).join('');
    }

    if (editingPriceIdx != null) {
      const inp = $('#specPriceInput');
      if (inp) { inp.focus(); inp.select(); }
    }

    renderTkpCalc(total, unpriced);
    updateCounters();
    scheduleHintsRefresh();
  }

  function flattenSpecForExport() {
    const out = [];
    for (const r of spec) {
      const ep = effPrice(r.b, r.s, r.p);
      out.push({ b: r.b, s: r.s, n: r.n, role: r.role || '', q: r.q, p: ep.p, u: resolveItemUrl(r) });
      if (r.acc && r.acc.length) {
        for (const a of r.acc) {
          const aep = effPrice(a.b, a.s, a.p);
          out.push({ b: a.b, s: a.s, n: `  ↳ ${a.n}`, role: `к ${r.s}`, q: a.q * r.q, p: aep.p, u: resolveItemUrl(a) });
        }
      }
    }
    return out;
  }

  /* ---------- Catalog View ---------- */
  function activeFilterChipsHtml() {
    const chips = [];
    if (state.used_acc) chips.push([`Для аксессуара: ${state.used_acc}`, 'data-unusedacc']);
    if (state.brand) chips.push([`Бренд: ${BRAND_MAP[state.brand]?.name || state.brand}`, 'data-unbrand']);
    if (state.series) chips.push([`Серия: ${state.series}`, 'data-unseries']);
    if (state.pmin != null || state.pmax != null) {
      const pt = state.pmin != null && state.pmax != null ? `${nf.format(state.pmin)}–${nf.format(state.pmax)} ₽` : state.pmin != null ? `от ${nf.format(state.pmin)} ₽` : `до ${nf.format(state.pmax)} ₽`;
      chips.push([`Цена: ${pt}`, 'data-unprice']);
    }
    for (const [k, v] of Object.entries(state.filters)) {
      const lbl = (META.param_labels[k] || k).replace(/, .*/, '');
      chips.push([`${lbl}: ${v}`, `data-unpf="${esc(k)}"`]);
    }
    for (const [k, r] of Object.entries(state.ranges)) {
      if (r.lo == null && r.hi == null) continue;
      const lbl = (META.param_labels[k] || k).replace(/, .*/, '');
      const txt = r.lo != null && r.hi != null ? `${r.lo}…${r.hi}` : r.lo != null ? `от ${r.lo}` : `до ${r.hi}`;
      chips.push([`${lbl}: ${txt}`, `data-unrng="${esc(k)}"`]);
    }
    if (!chips.length) return '';
    return `<div class="active-bar">${chips.map(([t, attr]) => `<span class="afchip">${esc(t)}<button type="button" ${attr} aria-label="Снять">×</button></span>`).join('')}<button type="button" class="linkbtn" data-clearfilters>Сбросить всё</button></div>`;
  }

  const catSelKey = it => `${it.b}|${it.s}`;
  const EYE_ICON_SVG = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/></svg>';

  /* ---------- Saved Search Filter Presets ---------- */
  function suggestPresetName() {
    const parts = [];
    if (state.cat && state.cat !== 'all') {
      const cname = CAT_MAP[state.cat]?.name || state.cat;
      parts.push(cname.split(/[,(]/)[0].trim().slice(0, 18));
    }
    if (state.brand) parts.push(BRAND_MAP[state.brand]?.name || state.brand);
    if (state.series) parts.push(state.series);
    if (state.q) parts.push(`«${state.q.slice(0, 14)}»`);
    const fk = Object.entries(state.filters || {}).slice(0, 2).map(([, v]) => String(v));
    if (fk.length) parts.push(fk.join(' '));
    if (state.only_priced) parts.push('с ценой');
    return (parts.join(' ') || 'Мой фильтр').slice(0, 44);
  }

  function isSavedFilterActive(p) {
    return (p.cat || 'all') === state.cat
      && (p.brand || '') === state.brand
      && (p.series || '') === state.series
      && (p.q || '') === state.q
      && Boolean(p.only_priced) === Boolean(state.only_priced)
      && Boolean(p.hide_gone) === Boolean(state.hide_gone)
      && (p.pmin ?? null) === (state.pmin ?? null)
      && (p.pmax ?? null) === (state.pmax ?? null)
      && JSON.stringify(p.filters || {}) === JSON.stringify(state.filters || {})
      && JSON.stringify(p.ranges || {}) === JSON.stringify(state.ranges || {});
  }

  function applySavedFilter(id) {
    const p = savedFilters.find(x => x.id === id);
    if (!p) return;
    state.cat = p.cat || 'all';
    state.brand = p.brand || '';
    state.series = p.series || '';
    state.q = p.q || '';
    state.qInCat = Boolean(p.qInCat);
    state.only_priced = Boolean(p.only_priced);
    state.hide_gone = Boolean(p.hide_gone);
    state.issues_only = Boolean(p.issues_only);
    state.pmin = p.pmin ?? null;
    state.pmax = p.pmax ?? null;
    state.sort = p.sort || 'def';
    state.filters = deepClone(p.filters || {});
    state.ranges = deepClone(p.ranges || {});
    state.used_acc = '';
    state.page = 1;
    $('#globalSearch').value = state.q;
    $('#searchClear').hidden = !state.q;
    if (state.view !== 'catalog') navigate('catalog');
    else { renderSidebar(); writeHash(true); renderCatalog(); }
    toast(`Применён фильтр «${p.name}»`);
  }

  function saveCurrentFilterPreset(rawName) {
    const name = String(rawName || '').trim() || suggestPresetName();
    const entry = {
      id: 'sf_' + Date.now().toString(36),
      name: name.slice(0, 48),
      cat: state.cat,
      brand: state.brand,
      series: state.series,
      q: state.q,
      qInCat: state.qInCat,
      only_priced: state.only_priced,
      hide_gone: state.hide_gone,
      issues_only: state.issues_only,
      pmin: state.pmin,
      pmax: state.pmax,
      sort: state.sort,
      filters: deepClone(state.filters),
      ranges: deepClone(state.ranges),
    };
    savedFilters = [entry, ...savedFilters.filter(x => x.name.toLowerCase() !== entry.name.toLowerCase())].slice(0, 20);
    saveSavedFilters();
    sfSaveOpen = false;
    renderCatalog();
    toast(`Фильтр «${entry.name}» сохранён`);
  }

  function savedPresetsBarHtml() {
    const pills = savedFilters.map(p => `<span class="saved-preset-pill${isSavedFilterActive(p) ? ' on' : ''}">
      <button type="button" class="saved-preset-apply" data-sfapply="${esc(p.id)}" title="Применить пресет «${esc(p.name)}»">★ ${esc(p.name)}</button>
      <button type="button" class="saved-preset-del" data-sfdel="${esc(p.id)}" aria-label="Удалить пресет ${esc(p.name)}" title="Удалить пресет">×</button>
    </span>`).join('');
    const formHtml = sfSaveOpen ? `<div class="save-preset-inline" id="sfSaveForm">
      <input type="text" id="sfNameInput" value="${esc(suggestPresetName())}" placeholder="Название фильтра (напр. АВ IEK 3P с ценой)…" maxlength="48" aria-label="Название пресета фильтра">
      <button type="button" class="btn sm primary" id="sfConfirmSaveBtn">Сохранить</button>
      <button type="button" class="btn sm" id="sfCancelSaveBtn">Отмена</button>
    </div>` : '';
    return `<div class="saved-presets-bar">
      <span class="saved-presets-lbl">★ Пресеты</span>
      ${pills || '<span class="small muted">Нет сохранённых фильтров</span>'}
      <button type="button" class="btn sm" id="sfOpenSaveBtn" style="margin-left:auto" title="Сохранить текущую комбинацию раздела, бренда и параметров">★ Сохранить фильтр</button>
      ${formHtml}
    </div>`;
  }

  /* ---------- Non-Blocking Quick Peek Drawer (Button / Space Key) ---------- */
  function closeQuickPeek() {
    if (quickPeekAbort) { quickPeekAbort.abort(); quickPeekAbort = null; }
    quickPeekKey = '';
    quickPeekItem = null;
    QUICK_PEEK_ANALOGS = [];
    const el = $('#quickPeekDrawer');
    if (el) { el.hidden = true; el.innerHTML = ''; }
    document.querySelectorAll('.peek-btn.on').forEach(b => b.classList.remove('on'));
  }

  function extractItemDims(it, specs = null) {
    const a = it?.a || {};
    if (a.w && a.h && a.d) return `${a.w} × ${a.h} × ${a.d} мм`;
    if (a.h && a.w) return `${a.w} × ${a.h} мм`;
    if (Array.isArray(specs) && specs.length) {
      let w = '', h = '', d = '';
      for (const p of specs) {
        const k = String(p.k || '').toLowerCase();
        if (!w && /ширин/i.test(k)) w = String(p.v).replace(/\s*мм.*/i, '').trim();
        if (!h && /высот/i.test(k)) h = String(p.v).replace(/\s*мм.*/i, '').trim();
        if (!d && /глубин|длин/i.test(k)) d = String(p.v).replace(/\s*мм.*/i, '').trim();
      }
      if (w && h && d) return `${w} × ${h} × ${d} мм`;
      if (w && h) return `${w} × ${h} мм`;
    }
    return '';
  }

  function renderQuickPeekContent(it, opts = {}) {
    const el = $('#quickPeekDrawer');
    if (!el || !it) return;
    const isFav = favs.some(f => f.b === it.b && f.s === it.s);
    const inCmp = cmp.some(c => c.b === it.b && c.s === it.s);
    const dims = extractItemDims(it, opts.specs);
    const attrEntries = Object.entries(it.a || {}).filter(([k, v]) => v != null && String(v).trim() !== '' && !['w', 'h', 'd'].includes(k)).slice(0, 8);
    const attrsHtml = attrEntries.length ? `<div class="quick-peek-attrs">${attrEntries.map(([k, v]) => `<div class="quick-peek-attr">
      <span>${esc((META?.param_labels?.[k] || k).replace(/, .*/, ''))}</span>
      <strong title="${esc(v)}">${esc(v)}</strong>
    </div>`).join('')}</div>` : '';
    el.hidden = false;
    el.innerHTML = `
      <div class="quick-peek-head">
        <div class="quick-peek-head-l">
          ${brandBadge(it.b)}
          <button type="button" class="sku-btn" data-copy="${esc(it.s)}" title="Скопировать артикул">${esc(it.s)}</button>
          <span class="small muted">Space / Esc</span>
        </div>
        <button type="button" class="icon-btn" id="qpCloseBtn" aria-label="Закрыть быстрый просмотр">×</button>
      </div>
      <div class="quick-peek-body">
        <div class="quick-peek-title">${esc(it.n)}</div>
        <div class="row-gap" style="gap:5px">${itemTagsHtml(it) || '<span class="tag ok">актуальна</span>'}${dims ? `<span class="quick-peek-dims" id="qpDimsBadge">Ш×В×Г: ${esc(dims)}</span>` : '<span class="quick-peek-dims" id="qpDimsBadge" hidden></span>'}</div>
        <div class="quick-peek-price-row">
          <div class="quick-peek-price">${rubHtml(it.b, it.s, it.p)}</div>
          <div class="row-gap" style="gap:5px">${siteLinkHtml(it, { full: true })}</div>
        </div>
        ${attrsHtml}
        <div class="quick-peek-analogs" id="qpAnalogsBox">
          <div class="quick-peek-analogs-hdr">Топ-3 РФ-аналога</div>
          <div class="small muted">Подбор аналогов на Rust…</div>
        </div>
      </div>
      <div class="quick-peek-foot">
        <div class="row-gap" style="gap:5px">
          <button type="button" class="btn sm primary" id="qpAddBtn">＋ В спец.</button>
          <button type="button" class="btn sm star-btn${isFav ? ' on' : ''}" id="qpFavBtn" title="В избранное">${isFav ? '★' : '☆'}</button>
          <button type="button" class="btn sm${inCmp ? ' on' : ''}" id="qpCmpBtn" title="Сравнить">${inCmp ? '✓' : '⇄'}</button>
        </div>
        <button type="button" class="btn sm" data-open="${esc(it.b)}|${esc(it.s)}">Карточка →</button>
      </div>`;
  }

  function openQuickPeek(it) {
    if (!it) return;
    const key = catSelKey(it);
    if (quickPeekKey === key) {
      closeQuickPeek();
      return;
    }
    if (quickPeekAbort) quickPeekAbort.abort();
    quickPeekAbort = new AbortController();
    const signal = quickPeekAbort.signal;
    quickPeekKey = key;
    quickPeekItem = it;
    QUICK_PEEK_ANALOGS = [];
    document.querySelectorAll('.peek-btn').forEach(b => b.classList.toggle('on', Number(b.dataset.peek) === it.id));
    renderQuickPeekContent(it);

    // Fetch top-3 RF analogs & optional detail dimensions asynchronously without losing scroll
    api(`/api/items/${encodeURIComponent(it.b)}/${encodeURIComponent(it.s)}/analogs?limit=3`, { signal }).then(res => {
      if (quickPeekKey !== key) return;
      const box = $('#qpAnalogsBox');
      if (!box) return;
      QUICK_PEEK_ANALOGS = res.analogs || [];
      if (!QUICK_PEEK_ANALOGS.length) {
        box.innerHTML = '<div class="quick-peek-analogs-hdr">Топ-3 РФ-аналога</div><div class="small muted">Близкие аналоги других брендов не найдены.</div>';
        return;
      }
      box.innerHTML = `<div class="quick-peek-analogs-hdr">Топ-${QUICK_PEEK_ANALOGS.length} РФ-аналога (${(res.took_us / 1000).toFixed(1)} мс)</div>
        ${QUICK_PEEK_ANALOGS.map((a, idx) => `<div class="quick-peek-analog-row">
          <div class="quick-peek-analog-info">
            <div class="row-gap" style="gap:4px;flex-wrap:nowrap">${brandBadge(a.item.b)}<button type="button" class="sku-btn" style="font-size:11px;padding:1px 4px" data-copy="${esc(a.item.s)}">${esc(a.item.s)}</button><span class="analog-score${a.score < 70 ? ' mid' : ''}" style="min-width:36px;height:18px;font-size:10.5px">${a.score}%</span></div>
            <div class="quick-peek-analog-sub" title="${esc(a.item.n)}">${esc(a.item.n)}</div>
          </div>
          <div class="row-gap" style="gap:4px;flex:none">
            <span class="mono xs" style="font-weight:700">${rubHtml(a.item.b, a.item.s, a.item.p)}</span>
            ${siteLinkHtml(a.item, { compact: true })}
            <button type="button" class="btn sm primary" style="height:24px;padding:0 7px" data-qpanadd="${idx}" title="Добавить аналог в спецификацию">＋</button>
          </div>
        </div>`).join('')}`;
    }).catch(() => {});

    if (!extractItemDims(it)) {
      api(`/api/items/${encodeURIComponent(it.b)}/${encodeURIComponent(it.s)}`, { signal }).then(d => {
        if (quickPeekKey !== key) return;
        const dims = extractItemDims(d.item || it, d.specs);
        const badge = $('#qpDimsBadge');
        if (badge && dims) { badge.textContent = `Ш×В×Г: ${dims}`; badge.hidden = false; }
      }).catch(() => {});
    }
  }

  function renderCatBulkBar() {
    const bar = $('#catBulkBar');
    if (!bar) return;
    const n = selectedCatMap.size;
    if (!n) {
      bar.hidden = true;
      bar.innerHTML = '';
      return;
    }
    bar.hidden = false;
    bar.innerHTML = `
      <span class="cat-bulk-count">Выбрано позиций: <span class="count-pill">${n}</span></span>
      <div class="cat-bulk-acts">
        <button type="button" class="btn sm primary" id="catBulkAddBtn">＋ Добавить ${n} в спец.</button>
        <button type="button" class="btn sm" id="catBulkClearBtn">Снять выбор</button>
      </div>`;
  }

  function syncCatSelectAll() {
    const chk = $('#catSelAll');
    if (!chk || !LAST_ITEMS.length) return;
    const onPage = LAST_ITEMS.filter(it => selectedCatMap.has(catSelKey(it))).length;
    chk.checked = onPage === LAST_ITEMS.length;
    chk.indeterminate = onPage > 0 && onPage < LAST_ITEMS.length;
  }

  function renderCatalogList(items) {
    if (!items.length) return '<div class="empty-row">Ничего не найдено — попробуйте ослабить фильтры или область поиска.</div>';
    return `<div class="res-list">${items.map(it => {
      const sum = itemSummary(it);
      const isFav = favs.some(f => f.b === it.b && f.s === it.s);
      const inCmp = cmp.some(c => c.b === it.b && c.s === it.s);
      const isSel = selectedCatMap.has(catSelKey(it));
      const isPeek = quickPeekKey === catSelKey(it);
      return `<div class="res-row${isSel ? ' selected' : ''}" data-catrow="${it.id}" tabindex="0">
        <input type="checkbox" class="cat-sel-chk" style="margin-top:4px" data-catsel="${it.id}" aria-label="Выбрать ${esc(it.s)}"${isSel ? ' checked' : ''}>
        <div class="res-main">
          <button type="button" class="res-title" data-open="${esc(it.b)}|${esc(it.s)}">${esc(it.n)}</button>
          <div class="res-meta">
            ${brandBadge(it.b)}
            <button type="button" class="sku-btn" data-copy="${esc(it.s)}" title="Скопировать артикул">${esc(it.s)}</button>
            ${siteLinkHtml(it, { full: true })}
            ${sum ? `<span>${esc(sum)}</span>` : ''}
            ${itemTagsHtml(it)}
          </div>
        </div>
        <div class="res-side">
          <div class="res-price">${rubHtml(it.b, it.s, it.p)}</div>
          <div class="row-acts">
            <button type="button" class="btn sm peek-btn${isPeek ? ' on' : ''}" data-peek="${it.id}" title="Быстрый просмотр (Space)" aria-label="Быстрый просмотр ${esc(it.s)}">${EYE_ICON_SVG}</button>
            <button type="button" class="btn sm star-btn${isFav ? ' on' : ''}" data-fav="${it.id}" title="В избранное">${isFav ? '★' : '☆'}</button>
            <button type="button" class="btn sm${inCmp ? ' on' : ''}" data-cmp="${it.id}" title="Сравнить">${inCmp ? '✓' : '⇄'}</button>
            <button type="button" class="btn sm primary" data-add="${it.id}" title="Добавить в спецификацию">＋ В спец.</button>
          </div>
        </div>
      </div>`;
    }).join('')}</div>`;
  }

  function renderCatalogTable(items) {
    if (!items.length) return '<div class="empty-row">Ничего не найдено — попробуйте ослабить фильтры.</div>';
    const rows = items.map(it => {
      const sum = itemSummary(it);
      const isFav = favs.some(f => f.b === it.b && f.s === it.s);
      const inCmp = cmp.some(c => c.b === it.b && c.s === it.s);
      const isSel = selectedCatMap.has(catSelKey(it));
      const isPeek = quickPeekKey === catSelKey(it);
      return `<tr class="${isSel ? 'selected' : ''}" data-catrow="${it.id}" tabindex="0">
        <td style="width:32px"><input type="checkbox" class="cat-sel-chk" data-catsel="${it.id}" aria-label="Выбрать ${esc(it.s)}"${isSel ? ' checked' : ''}></td>
        <td>${brandBadge(it.b)}</td>
        <td style="white-space:nowrap"><div class="row-gap" style="gap:4px;flex-wrap:nowrap"><button type="button" class="sku-btn" data-copy="${esc(it.s)}" title="Скопировать артикул">${esc(it.s)}</button>${siteLinkHtml(it, { compact: true })}</div></td>
        <td class="cell-name"><button type="button" class="name-btn" data-open="${esc(it.b)}|${esc(it.s)}">${esc(it.n)}</button>${sum ? `<div class="t-sub">${esc(sum)}</div>` : ''}</td>
        <td>${itemTagsHtml(it) || '<span class="tag ok">актуальна</span>'}</td>
        <td class="num mono">${rubHtml(it.b, it.s, it.p)}</td>
        <td><div class="row-acts">
          <button type="button" class="btn sm peek-btn${isPeek ? ' on' : ''}" data-peek="${it.id}" title="Быстрый просмотр (Space)" aria-label="Быстрый просмотр ${esc(it.s)}">${EYE_ICON_SVG}</button>
          <button type="button" class="btn sm star-btn${isFav ? ' on' : ''}" data-fav="${it.id}" title="В избранное">${isFav ? '★' : '☆'}</button>
          <button type="button" class="btn sm${inCmp ? ' on' : ''}" data-cmp="${it.id}" title="Сравнить">${inCmp ? '✓' : '⇄'}</button>
          <button type="button" class="btn sm primary" data-add="${it.id}" title="Добавить в спецификацию">＋</button>
        </div></td>
      </tr>`;
    }).join('');
    return `<div class="tbl-wrap"><table class="data"><thead><tr>
      <th style="width:32px"><input type="checkbox" class="cat-sel-chk" id="catSelAll" aria-label="Выбрать все на странице"></th>
      <th>Бренд</th><th>Артикул / Сайт</th><th>Наименование и параметры</th><th>Статус</th><th class="num">Цена с НДС</th><th style="text-align:right">Действия</th>
    </tr></thead><tbody>${rows}</tbody></table></div>`;
  }

  async function renderCatalog() {
    if (activeSearchAbort) activeSearchAbort.abort();
    activeSearchAbort = new AbortController();
    const effectiveCat = state.used_acc ? 'all' : (state.q && !state.qInCat ? 'all' : state.cat);
    const qs = new URLSearchParams({
      q: state.q,
      cat: effectiveCat,
      brand: state.brand,
      series: state.series,
      only_priced: state.only_priced ? 'true' : 'false',
      hide_gone: state.hide_gone ? 'true' : 'false',
      issues_only: state.issues_only ? 'true' : 'false',
      sort: state.sort,
      page: String(state.page),
      limit: String(CAT_PAGE_LIMIT),
      filters: JSON.stringify(state.filters),
      ranges: JSON.stringify(state.ranges),
      used_acc: state.used_acc,
    });
    if (state.pmin != null) qs.set('pmin', String(state.pmin));
    if (state.pmax != null) qs.set('pmax', String(state.pmax));
    const data = await api(`/api/items?${qs}`, { signal: activeSearchAbort.signal });
    LAST_ITEMS = data.items;
    LAST_ACC_HITS = data.acc_hits || [];

    const catTitle = state.used_acc
      ? `Совместимые аппараты для ${state.used_acc}`
      : state.q
        ? `Поиск: «${state.q}»`
        : (state.cat === 'all' ? 'Весь каталог' : (CAT_MAP[state.cat]?.name || state.cat));

    const searchScopeHtml = state.q ? `
      <div class="row-gap" style="margin-bottom:10px">
        <div class="seg">
          <button type="button" class="${!state.qInCat ? 'on' : ''}" data-qscope="all">Весь каталог</button>
          <button type="button" class="${state.qInCat ? 'on' : ''}" data-qscope="cat">В разделе «${esc(CAT_MAP[state.cat]?.name || 'все')}»</button>
        </div>
        <button type="button" class="btn sm" data-resetq>← Сбросить поиск</button>
      </div>` : '';

    // Brands (hide zero unless toggled)
    const nonZeroB = data.facets.brands.filter(b => b.count > 0);
    const zeroB = data.facets.brands.filter(b => b.count === 0);
    const visB = showZeroBrands ? [...nonZeroB, ...zeroB] : nonZeroB.slice(0, 22);
    const brandChips = `<button type="button" class="chip${!state.brand ? ' on' : ''}" data-brand="">Все</button>` +
      visB.map(b => `<button type="button" class="chip${state.brand === b.value ? ' on' : ''}" data-brand="${b.value}"><span class="dot" style="background:${BRAND_MAP[b.value]?.color || '#64748b'}"></span>${esc(BRAND_MAP[b.value]?.name || b.value)}<span class="cnt">${nf.format(b.count)}</span></button>`).join('') +
      (nonZeroB.length > 22 ? `<button type="button" class="linkbtn" data-togglezerob>${showZeroBrands ? 'свернуть' : `ещё ${nonZeroB.length - 22}`}</button>` : '');

    // Series (expandable)
    let seriesHtml = '';
    if (data.facets.series.length > 1 || state.series) {
      const exp = !!catExpParam._series;
      const shown = exp ? data.facets.series : data.facets.series.filter((s, i) => i < 8 || s.value === state.series);
      const hid = data.facets.series.length - shown.length;
      seriesHtml = `<div class="filter-row"><span class="filter-lbl">Серия</span><div class="chips">` +
        shown.map(s => `<button type="button" class="chip${state.series === s.value ? ' on' : ''}" data-series="${esc(s.value)}">${esc(s.value)}<span class="cnt">${s.count}</span></button>`).join('') +
        (hid > 0 ? `<button type="button" class="linkbtn" data-expp="_series">Показать все (${data.facets.series.length})</button>` : (exp && data.facets.series.length > 8 ? `<button type="button" class="linkbtn" data-expp="_series">Свернуть</button>` : '')) +
        `</div></div>`;
    }

    // Params (primary 3 + "Ещё параметры" so product rows appear cleanly above the fold)
    const rangeKeys = new Set(META.range_keys || ['cur', 'kw', 'leak', 'h', 'w', 'd']);
    const primaryP = [];
    const extraP = [];
    data.facets.params.forEach((pf, idx) => {
      const isAct = (pf.key in state.filters) || (pf.key in state.ranges);
      if (isAct || idx < 3) primaryP.push(pf);
      else extraP.push(pf);
    });
    const renderParamBox = pf => {
      const exp = !!catExpParam[pf.key];
      const filterTxt = (catPFilter[pf.key] || '').trim().toLowerCase();
      const matched = filterTxt ? pf.values.filter(v => v.value.toLowerCase().includes(filterTxt)) : pf.values;
      const activeV = state.filters[pf.key];
      const shown = (exp || filterTxt) ? matched : matched.filter((v, i) => i < 10 || v.value === activeV);
      const hid = matched.length - shown.length;
      const isRng = rangeKeys.has(pf.key);
      const rngVal = state.ranges[pf.key] || {};
      const numVals = isRng ? pf.values.map(v => Number(String(v.value).replace(',', '.'))).filter(n => !isNaN(n)).sort((a, b) => a - b) : [];
      const uniqNums = [...new Set(numVals)];
      const wide = shown.length > 10 || exp;
      const rngHtml = (isRng && catRangeOpen[pf.key]) ? `
        <div class="rng-row">
          <label>от <select data-rlo="${pf.key}"><option value="">любой</option>${uniqNums.map(n => `<option value="${n}"${rngVal.lo === n ? ' selected' : ''}>${n}</option>`).join('')}</select></label>
          <label>до <select data-rhi="${pf.key}"><option value="">любой</option>${uniqNums.map(n => `<option value="${n}"${rngVal.hi === n ? ' selected' : ''}>${n}</option>`).join('')}</select></label>
        </div>` : '';
      const tripTip = (pf.key === 'trip' && activeV && META.trip_help?.[activeV]) ? `<div class="trip-help">${esc(activeV)} — ${esc(META.trip_help[activeV])}</div>` : '';
      return `<div class="param-box${wide ? ' wide' : ''}">
        <div class="param-head">
          <span>${esc(pf.label)}</span>
          <div class="row-gap" style="gap:6px">
            ${isRng && uniqNums.length >= 2 ? `<button type="button" class="linkbtn" data-trng="${pf.key}">${catRangeOpen[pf.key] ? 'скрыть' : 'диапазон'}</button>` : ''}
            ${exp && pf.values.length > 20 ? `<input class="pfilter" type="search" data-pfilter="${pf.key}" value="${esc(catPFilter[pf.key] || '')}" placeholder="фильтр…">` : ''}
          </div>
        </div>
        <div class="chips">
          ${shown.map(v => `<button type="button" class="chip${activeV === v.value ? ' on' : ''}" data-pf="${esc(pf.key)}|${esc(v.value)}">${esc(v.value)}<span class="cnt">${v.count}</span></button>`).join('')}
          ${hid > 0 ? `<button type="button" class="linkbtn" data-expp="${pf.key}">Показать все (${pf.values.length})</button>` : (exp && pf.values.length > 10 ? `<button type="button" class="linkbtn" data-expp="${pf.key}">Свернуть</button>` : '')}
        </div>
        ${rngHtml}${tripTip}
      </div>`;
    };
    const paramBoxes = primaryP.map(renderParamBox).join('') + (moreParams ? extraP.map(renderParamBox).join('') : '');

    // Accessory hits panel during global search
    const accPanel = LAST_ACC_HITS.length ? `
      <section class="panel">
        <div class="panel-head"><h2>Найденные аксессуары (${LAST_ACC_HITS.length})</h2></div>
        <div class="res-list">${LAST_ACC_HITS.map((a, idx) => `
          <div class="res-row" style="padding:8px 0">
            <div class="res-main">
              <div style="font-weight:600;font-size:13.5px">${esc(a.n)}</div>
              <div class="res-meta">
                ${brandBadge(a.b)}
                <button type="button" class="sku-btn" data-copy="${esc(a.s)}">${esc(a.s)}</button>
                ${siteLinkHtml(a, { compact: true })}
                ${statusTag(a.st)}${flagTag(a)}
                ${a.used_count ? `<button type="button" class="linkbtn" data-usedacc="${esc(a.key)}">подходит к ${a.used_count} апп.</button>` : ''}
              </div>
            </div>
            <div class="res-side" style="flex-direction:row;align-items:center">
              <span class="mono small">${rubHtml(a.b, a.s, a.p)}</span>
              <button type="button" class="btn sm primary" data-addacc="${idx}">＋ В спец.</button>
            </div>
          </div>`).join('')}
        </div>
      </section>` : '';

    const pagesHtml = data.pages > 1 ? `
      <button type="button" class="btn sm" data-pg="${data.page - 1}"${data.page <= 1 ? ' disabled' : ''}>←</button>
      <span class="mono">Стр. ${data.page} из ${data.pages}</span>
      <button type="button" class="btn sm" data-pg="${data.page + 1}"${data.page >= data.pages ? ' disabled' : ''}>→</button>` : '';

    const kbdFixHtml = data.auto_corrected_q ? `<div class="kbd-fix-bar"><span>⌨ Автоисправление раскладки клавиатуры: «<b>${esc(state.q)}</b>» → «<b>${esc(data.auto_corrected_q)}</b>»</span><button type="button" class="btn sm" data-applyfix="${esc(data.auto_corrected_q)}">Подставить в поиск</button></div>` : '';
    const priceChipsHtml = `<div class="filter-row" style="margin-top:6px"><span class="filter-lbl">Цена ₽</span><div class="chips">
      <button type="button" class="chip${state.pmin == null && state.pmax == null ? ' on' : ''}" data-prng="|">Любая</button>
      <button type="button" class="chip${state.pmin == null && state.pmax === 2000 ? ' on' : ''}" data-prng="|2000">до 2 000 ₽</button>
      <button type="button" class="chip${state.pmin === 2000 && state.pmax === 10000 ? ' on' : ''}" data-prng="2000|10000">2 – 10 тыс. ₽</button>
      <button type="button" class="chip${state.pmin === 10000 && state.pmax === 50000 ? ' on' : ''}" data-prng="10000|50000">10 – 50 тыс. ₽</button>
      <button type="button" class="chip${state.pmin === 50000 && state.pmax == null ? ' on' : ''}" data-prng="50000|">от 50 000 ₽</button>
    </div></div>`;

    $('#mainView').innerHTML = `
      <div class="page-head">
        <div>
          <h1>${esc(catTitle)}</h1>
          <p>Найдено ${nf.format(data.total)} поз. · ${(data.took_us / 1000).toFixed(2)} мс на Rust${data.total === 0 ? '' : ` · база v${esc(META.data_version)}`}</p>
        </div>
        <div class="head-acts">
          <label class="chk"><input type="checkbox" id="chkPriced"${state.only_priced ? ' checked' : ''}>Только с ценой</label>
          <label class="chk"><input type="checkbox" id="chkHideGone"${state.hide_gone ? ' checked' : ''}>Скрыть снятые</label>
          <label class="chk"><input type="checkbox" id="chkIssues"${state.issues_only ? ' checked' : ''}>⚠ Замечания</label>
          <button type="button" class="btn sm" id="copyLinkBtn" title="Скопировать ссылку на текущий вид и фильтры">🔗 Ссылка</button>
        </div>
      </div>
      ${kbdFixHtml}
      ${searchScopeHtml}
      ${activeFilterChipsHtml()}
      ${savedPresetsBarHtml()}
      <section class="panel" style="padding:12px 14px">
        <div class="filter-row"><span class="filter-lbl">Бренд</span><div class="chips">${brandChips}</div></div>
        ${priceChipsHtml}
        ${seriesHtml}
        ${paramBoxes ? `<div class="param-grid">${paramBoxes}</div>` : ''}
        ${extraP.length ? `<div style="margin-top:8px"><button type="button" class="linkbtn" id="moreParamsBtn">${moreParams ? 'Меньше параметров ▴' : `Ещё параметры (${extraP.length}) ▾`}</button></div>` : ''}
      </section>
      ${accPanel}
      <section class="tbl-panel">
        <div class="tbl-toolbar">
          <div class="row-gap" style="gap:10px">
            ${state.listMode === 'list' && data.items.length ? '<label class="chk" style="font-size:12.5px"><input type="checkbox" class="cat-sel-chk" id="catSelAll">Выбрать все на стр.</label>' : ''}
            <span class="small muted">Показано ${data.items.length} из ${nf.format(data.total)}</span>
          </div>
          <div class="row-gap">
            <div class="seg" role="group" aria-label="Плотность строк">
              <button type="button" class="${state.density === 'std' ? 'on' : ''}" data-density="std" title="Стандартная плотность">Комфорт</button>
              <button type="button" class="${state.density === 'compact' ? 'on' : ''}" data-density="compact" title="Компактная плотность таблицы и списка">Компакт</button>
            </div>
            <div class="seg" role="group" aria-label="Вид списка">
              <button type="button" class="${state.listMode === 'list' ? 'on' : ''}" data-vmode="list">Список</button>
              <button type="button" class="${state.listMode === 'table' ? 'on' : ''}" data-vmode="table">Таблица</button>
            </div>
            <select id="sortSel" style="height:30px;padding:0 8px;border:1px solid var(--line);border-radius:var(--r-md);background:var(--surface-2);font-size:12.5px">
              <option value="def"${state.sort === 'def' ? ' selected' : ''}>По релевантности</option>
              <option value="price_asc"${state.sort === 'price_asc' ? ' selected' : ''}>Сначала дешевле</option>
              <option value="price_desc"${state.sort === 'price_desc' ? ' selected' : ''}>Сначала дороже</option>
              <option value="cur_asc"${state.sort === 'cur_asc' ? ' selected' : ''}>Ток ↑</option>
              <option value="cur_desc"${state.sort === 'cur_desc' ? ' selected' : ''}>Ток ↓</option>
              <option value="sku"${state.sort === 'sku' ? ' selected' : ''}>По артикулу</option>
              <option value="name"${state.sort === 'name' ? ' selected' : ''}>По названию</option>
            </select>
          </div>
        </div>
        ${state.listMode === 'table' ? renderCatalogTable(data.items) : renderCatalogList(data.items)}
        <div class="tbl-foot"><span>${nf.format(data.total)} позиций</span><div class="row-gap">${pagesHtml}</div></div>
      </section>
      <div class="cat-bulk-bar" id="catBulkBar" hidden></div>`;
    syncCatSelectAll();
    renderCatBulkBar();
  }

  /* ---------- Favorites + Recently Viewed ---------- */
  function renderFavs() {
    const favRows = favs.length ? favs.map((it, i) => `
      <tr><td>${brandBadge(it.b)}</td><td style="white-space:nowrap"><div class="row-gap" style="gap:4px;flex-wrap:nowrap"><button type="button" class="sku-btn" data-copy="${esc(it.s)}">${esc(it.s)}</button>${siteLinkHtml(it, { compact: true })}</div></td>
      <td><button type="button" class="name-btn" data-open="${esc(it.b)}|${esc(it.s)}">${esc(it.n)}</button></td>
      <td class="num mono">${rubHtml(it.b, it.s, it.p)}</td>
      <td class="num"><button type="button" class="btn sm primary" data-favadd="${i}">＋</button> <button type="button" class="btn sm danger" data-favdel="${i}">×</button></td></tr>`).join('')
      : '<tr><td colspan="5" class="empty-row">Нажмите ☆ в каталоге или карточке товара, чтобы сохранить позицию.</td></tr>';

    const recRows = recent.length ? recent.map((it, i) => `
      <tr><td>${brandBadge(it.b)}</td><td style="white-space:nowrap"><div class="row-gap" style="gap:4px;flex-wrap:nowrap"><button type="button" class="sku-btn" data-copy="${esc(it.s)}">${esc(it.s)}</button>${siteLinkHtml(it, { compact: true })}</div></td>
      <td><button type="button" class="name-btn" data-open="${esc(it.b)}|${esc(it.s)}">${esc(it.n)}</button></td>
      <td class="num mono">${rubHtml(it.b, it.s, it.p)}</td>
      <td class="num"><button type="button" class="btn sm primary" data-recadd="${i}">＋</button></td></tr>`).join('')
      : '<tr><td colspan="5" class="empty-row">Здесь появятся недавно открытые карточки товаров.</td></tr>';

    $('#mainView').innerHTML = `
      <div class="page-head"><div><h1>Избранное и недавние</h1><p>Сохранённые позиции изолированы в вашем локальном профиле</p></div>
        <button type="button" class="btn sm" data-view="catalog">← В каталог</button>
      </div>
      <section class="tbl-panel" style="margin-bottom:16px">
        <div class="tbl-toolbar"><strong>★ Избранное (${favs.length})</strong></div>
        <div class="tbl-wrap"><table class="data"><thead><tr><th>Бренд</th><th>Артикул / Сайт</th><th>Наименование</th><th class="num">Цена</th><th></th></tr></thead><tbody>${favRows}</tbody></table></div>
      </section>
      <section class="tbl-panel">
        <div class="tbl-toolbar"><strong>Недавно просмотренные (${recent.length})</strong>${recent.length ? '<button type="button" class="btn sm" id="clearRecentBtn">Очистить недавние</button>' : ''}</div>
        <div class="tbl-wrap"><table class="data"><thead><tr><th>Бренд</th><th>Артикул / Сайт</th><th>Наименование</th><th class="num">Цена</th><th></th></tr></thead><tbody>${recRows}</tbody></table></div>
      </section>`;
  }

  /* ---------- Compare (with "Только различия" & Russian Labels) ---------- */
  function renderCompare() {
    if (!cmp.length) {
      $('#mainView').innerHTML = `<div class="page-head"><div><h1>Сравнение</h1></div><button type="button" class="btn sm" data-view="catalog">← В каталог</button></div><section class="panel empty-row">Нажмите ⇄ в каталоге или карточке товара (до 4 позиций).</section>`;
      return;
    }
    const keys = [...new Set(cmp.flatMap(x => Object.keys(x.a || {})))];
    const head = `<tr><th>Параметр</th>${cmp.map((x, i) => `<th><div class="row-gap" style="justify-content:space-between;flex-wrap:nowrap">${brandBadge(x.b)}<button type="button" class="btn sm danger" data-cmpdel="${i}">×</button></div><div class="row-gap" style="margin-top:4px;gap:4px"><button type="button" class="name-btn" style="font-size:12.5px" data-open="${esc(x.b)}|${esc(x.s)}">${esc(x.s)}</button>${siteLinkHtml(x, { compact: true })}</div></th>`).join('')}</tr>`;
    const priceVals = cmp.map(x => effPrice(x.b, x.s, x.p).p ?? null);
    const priceDiff = new Set(priceVals.map(v => String(v))).size > 1;
    let body = `<tr class="${priceDiff ? 'diff-row' : ''}"><th>Название</th>${cmp.map(x => `<td style="max-width:220px;font-size:12.5px">${esc(x.n)}</td>`).join('')}</tr>`;
    body += `<tr class="${priceDiff ? 'diff-row' : ''}"><th>Цена с НДС</th>${cmp.map(x => `<td class="mono"><strong>${rubHtml(x.b, x.s, x.p)}</strong></td>`).join('')}</tr>`;
    body += `<tr><th>Официальный сайт</th>${cmp.map(x => `<td><div class="row-gap" style="gap:4px">${siteLinkHtml(x, { full: true }) || '<span class="muted small">—</span>'}</div></td>`).join('')}</tr>`;
    body += `<tr><th>В спецификацию</th>${cmp.map((x, i) => `<td><button type="button" class="btn sm primary" data-cmpadd="${i}">＋ В спец.</button></td>`).join('')}</tr>`;
    for (const k of keys) {
      const vals = cmp.map(x => x.a?.[k] != null ? String(x.a[k]) : '—');
      const isDiff = new Set(vals).size > 1;
      if (state.cmpDiffOnly && !isDiff) continue;
      const lbl = META.param_labels[k] || k;
      body += `<tr class="${isDiff ? 'diff-row' : ''}"><th>${esc(lbl)}</th>${vals.map(v => `<td>${esc(v)}</td>`).join('')}</tr>`;
    }
    $('#mainView').innerHTML = `
      <div class="page-head">
        <div><h1>Сравнение (${cmp.length}/4)</h1><p>Различающиеся строки подсвечены</p></div>
        <div class="head-acts">
          <label class="chk"><input type="checkbox" id="chkCmpDiff"${state.cmpDiffOnly ? ' checked' : ''}>Только различия</label>
          <button type="button" class="btn sm danger" id="clearCmpBtn">Очистить</button>
          <button type="button" class="btn sm" data-view="catalog">← В каталог</button>
        </div>
      </div>
      <section class="tbl-panel"><div class="tbl-wrap"><table class="data"><thead>${head}</thead><tbody>${body}</tbody></table></div></section>`;
  }

  /* ---------- Wizard Shared UI Helpers ---------- */
  const wizTabsHtml = active => {
    const grp = WIZARD_GROUPS.find(g => g.ids.includes(active)) || WIZARD_GROUPS[0];
    const sibs = grp.ids.map(id => {
      const w = WIZ_MAP[id];
      return w ? `<button type="button" class="chip${w.id === active ? ' on' : ''}" role="tab" aria-selected="${w.id === active}" data-view="${w.id}" title="${esc(w.title)} (${w.key})">${esc(w.short)}</button>` : '';
    }).join('');
    return `<nav class="wiz-crumb-bar" aria-label="Навигация по разделу">
      <button type="button" class="btn sm ghost" data-view="catalog" style="height:27px;padding:0 8px">← Каталог</button>
      <span class="wiz-crumb-sep">│</span>
      <span class="wiz-crumb-grp">${esc(grp.title)}</span>
      <div class="wiz-crumb-siblings" role="tablist">${sibs}</div>
    </nav>`;
  };

  const segHtml = (st, key, cur, opts, rerenderShell = false) =>
    `<div class="seg">${opts.map(([v, l]) => `<button type="button" class="${String(cur) === String(v) ? 'on' : ''}" data-seg="${st}|${key}|${esc(v)}"${rerenderShell ? ' data-shell="1"' : ''}>${esc(l)}</button>`).join('')}</div>`;

  const numFieldHtml = (wiz, key, label, val, opts = {}) => {
    const step = opts.step ?? 1;
    const min = opts.min ?? 0;
    const extra = opts.sub ? `<span class="field-hint" data-sig-tgt="${esc(opts.sub)}"></span>` : (opts.hint ? `<span class="field-hint">${esc(opts.hint)}</span>` : '');
    return `<div class="field">
      <label for="w_${wiz}_${key}">${esc(label)}</label>
      <div class="num-ctrl">
        <button type="button" data-wstep="${wiz}|${key}|-${step}" aria-label="Уменьшить ${esc(label)}">−</button>
        <input id="w_${wiz}_${key}" type="text" inputmode="decimal" autocomplete="off" value="${val}" data-win="${wiz}|${key}" data-step="${step}" data-min="${min}">
        <button type="button" data-wstep="${wiz}|${key}|${step}" aria-label="Увеличить ${esc(label)}">+</button>
      </div>${extra}
    </div>`;
  };

  const presetsHtml = (wiz, items) => `<div class="wiz-presets"><span>Примеры:</span>${items.map(p => `<button type="button" class="chip" data-preset="${wiz}|${p.id}">${esc(p.lbl)}</button>`).join('')}</div>`;

  const kpiHtml = cards => `<div class="kpi-grid">${cards.map(([lbl, val, sub]) => `<div class="kpi"><div class="kpi-lbl">${esc(lbl)}</div><div class="kpi-val">${esc(val)}</div>${sub ? `<div class="kpi-sub">${esc(sub)}</div>` : ''}</div>`).join('')}</div>`;

  function covPillsHtml(prov, tgt) {
    if (!prov || !tgt) return '';
    return [['di', 'DI'], ['do', 'DO'], ['ai', 'AI'], ['ait', 'ТС/ТП'], ['ao', 'AO'], ['fdi', 'FDI']].map(([k, lbl]) => {
      const r = tgt[k] || 0, p = prov[k] || 0;
      if (!r && !p) return '';
      if (r > 0) return `<span class="cov-pill${p < r ? ' warn' : ''}">${lbl}: ${p}/${r}${p >= r ? ` (+${p - r})` : ''}</span>`;
      return `<span class="cov-pill extra">${lbl}: +${p} бонус</span>`;
    }).join('');
  }
  function sparePct(prov, tgt) {
    if (!prov || !tgt) return 0;
    let cov = 0, used = 0;
    for (const k of ['di', 'do', 'ai', 'ait', 'ao', 'fdi']) {
      if (tgt[k] > 0) { cov += tgt[k]; used += Math.max(tgt[k], prov[k] || 0); }
    }
    return cov ? Math.round(((used - cov) / cov) * 100) : 0;
  }

  function renderKitCards(kits, target) {
    if (!kits || !kits.length) return '<div class="panel empty-row">Под заданные параметры готовых комплектов не найдено — ослабьте ограничения.</div>';
    return `<div class="kit-grid">${kits.map(k => {
      LAST_KITS.set(k.id, k);
      let kSum = 0, kUnp = 0;
      const bomRows = (k.bom || []).map(r => {
        const ep = effPrice(r.b, r.s, r.p);
        if (ep.p != null) kSum += ep.p * r.q; else kUnp += 1;
        return `<tr>
          <td class="bom-qty">${r.q}×</td>
          <td><button type="button" class="bom-link" data-open="${esc(r.b)}|${esc(r.s)}">${esc(r.n)}</button>
            <div class="small muted row-gap" style="gap:5px;margin-top:2px"><button type="button" class="sku-btn" style="font-size:11px;padding:1px 5px" data-copy="${esc(r.s)}" title="Скопировать артикул">${esc(r.s)}</button>${siteLinkHtml(r, { compact: true })}<span>· ${esc(r.role)}</span></div></td>
          <td class="bom-price">${ep.p != null ? rub(ep.p * r.q) : 'по запросу'}</td>
        </tr>`;
      }).join('');
      const cov = (k.prov && target) ? `<div class="cov-strip">${covPillsHtml(k.prov, target)}</div>` : '';
      return `<article class="kit-card${k.id === 'owen' ? ' best' : ''}">
        <div class="kit-head">
          <div class="kit-title">${brandBadge(k.brand)}<strong>${esc(k.title)}</strong><span class="small muted">${esc(k.sub)}</span></div>
          <div class="kit-price"><strong>${kUnp && kSum === 0 ? 'по запросу' : rub(kSum)}</strong><small>${k.modules} шт.${kUnp ? ` · ${kUnp} б/ц` : ''}</small></div>
        </div>
        ${cov}
        <table class="bom-tbl"><tbody>${bomRows}</tbody></table>
        ${k.notes && k.notes.length ? `<div class="kit-notes">${k.notes.map(esc).join(' ')}</div>` : ''}
        <div class="kit-acts">
          <button type="button" class="btn sm primary" data-addkit="${esc(k.id)}">＋ В спецификацию</button>
          <button type="button" class="btn sm" data-copykit="${esc(k.id)}">Копировать</button>
        </div>
      </article>`;
    }).join('')}</div>`;
  }

  function destroy3dViewer() {
    if (active3dCtrl) {
      try { active3dCtrl.destroy(); } catch {}
      active3dCtrl = null;
    }
  }

  /* ---------- Render Wizard Shell (called ONCE per tab/view switch) ---------- */
  function renderWizardShell(id) {
    destroy3dViewer();
    let html = '';
    if (id === 'signals') {
      const s = state.sig;
      html = `${wizTabsHtml('signals')}
        <section class="panel">
          <div class="panel-head"><h2>Конфигуратор сигналов ПЛК (8 платформ)</h2><span class="small muted">ОВЕН (DP) · Regul · АБАК К2/К3 · Siemens · ONI · Wiren Board · Segnetics</span></div>
          ${presetsHtml('sig', SIG_PRESETS)}
          <div class="wiz-form">
            ${numFieldHtml('sig', 'di', 'DI (дискр. вх.)', s.di, { step: 4, sub: 'di' })}
            ${numFieldHtml('sig', 'do', 'DO (дискр. вых.)', s.do, { step: 4, sub: 'do' })}
            ${numFieldHtml('sig', 'ai', 'AI (4–20 мА/В)', s.ai, { step: 2, sub: 'ai' })}
            ${numFieldHtml('sig', 'ait', 'AI ТС/ТП (темп.)', s.ait, { step: 2, sub: 'ait' })}
            ${numFieldHtml('sig', 'ao', 'AO (анал. вых.)', s.ao, { step: 2, sub: 'ao' })}
            ${numFieldHtml('sig', 'fdi', 'FDI (счётные)', s.fdi, { step: 1, sub: 'fdi' })}
          </div>
          <div class="wiz-opts">
            <div class="opt-grp"><span class="opt-lbl">Запас</span>${segHtml('sig', 'res', s.res, [[0, '0%'], [10, '10%'], [20, '20%'], [30, '30%']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Выходы DO</span>${segHtml('sig', 'out', s.out, [['trans', 'Транз.'], ['relay', 'Реле']])}</div>
            <div class="opt-grp"><span class="opt-lbl">ОВЕН</span>${segHtml('sig', 'owen_arch', s.owen_arch, [['eth', 'Мх210 Eth'], ['485', 'Мх110 485'], ['pr', 'ПР+ПРМ']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Regul</span>${segHtml('sig', 'regul_mode', s.regul_mode, [['r500', 'R500'], ['r400', 'R400'], ['r050', 'R050'], ['r200', 'R200']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Siemens</span>${segHtml('sig', 'si_mode', s.si_mode, [['s1200', 'S7-1200'], ['s1500', 'S7-1500'], ['logo', 'LOGO! 8']])}</div>
          </div>
          <div class="check-row">
            <label class="chk"><input type="checkbox" data-wchk="sig|onboard"${s.onboard ? ' checked' : ''}>Учитывать встр. I/O</label>
            <label class="chk"><input type="checkbox" data-wchk="sig|max16"${s.max16 ? ' checked' : ''}>Макс. 16 кан./модуль</label>
            <label class="chk"><input type="checkbox" data-wchk="sig|red"${s.red ? ' checked' : ''}>Резерв ЦПУ/БП</label>
            <label class="chk"><input type="checkbox" data-wchk="sig|paz"${s.paz ? ' checked' : ''}>АБАК K3 ПАЗ (SIL)</label>
          </div>
        </section>`;
    } else if (id === 'owen_plc') {
      const o = state.owen_plc;
      html = `${wizTabsHtml('owen_plc')}
        <section class="panel">
          <div class="panel-head"><h2>Подбор ПЛК и ПР ОВЕН</h2><span class="small muted">С автодобором модулей расширения (DP) и шлюза ПМ210</span></div>
          ${presetsHtml('owen_plc', OPLC_PRESETS)}
          <div class="wiz-form">
            ${numFieldHtml('owen_plc', 'di', 'DI', o.di, { step: 4 })}
            ${numFieldHtml('owen_plc', 'do', 'DO', o.do, { step: 4 })}
            ${numFieldHtml('owen_plc', 'ai', 'AI', o.ai, { step: 2 })}
            ${numFieldHtml('owen_plc', 'ao', 'AO', o.ao, { step: 2 })}
            ${numFieldHtml('owen_plc', 'fdi', 'FDI (счётн.)', o.fdi, { step: 1 })}
          </div>
          <div class="wiz-opts">
            <div class="opt-grp"><span class="opt-lbl">Семейство</span>${segHtml('owen_plc', 'kind', o.kind, [['all', 'Все'], ['plc', 'ПЛК'], ['pr', 'ПР']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Среда</span>${segHtml('owen_plc', 'env', o.env, [['all', 'Любая'], ['CODESYS V3.5', 'CS V3.5'], ['CODESYS V2.3', 'CS V2.3'], ['Owen Logic', 'Owen Logic']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Питание</span>${segHtml('owen_plc', 'pwr', o.pwr, [['all', 'Любое'], ['=24 В', '=24 В'], ['~230 В', '~230 В']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Экран</span>${segHtml('owen_plc', 'scr', o.scr, [['all', 'Не важно'], ['yes', 'Есть'], ['no', 'Нет']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Выходы DO</span>${segHtml('owen_plc', 'out', o.out, [['all', 'Любые'], ['relay', 'Реле'], ['trans', 'Транз.']])}</div>
          </div>
          <div class="check-row">
            <label class="chk"><input type="checkbox" data-wchk="owen_plc|eth"${o.eth ? ' checked' : ''}>Ethernet</label>
            <label class="chk"><input type="checkbox" data-wchk="owen_plc|rs485"${o.rs485 ? ' checked' : ''}>RS-485</label>
            <label class="chk"><input type="checkbox" data-wchk="owen_plc|rs2"${o.rs2 ? ' checked' : ''}>2×RS-485</label>
            <label class="chk"><input type="checkbox" data-wchk="owen_plc|web"${o.web ? ' checked' : ''}>Web-визуал.</label>
            <label class="chk"><input type="checkbox" data-wchk="owen_plc|expand"${o.expand ? ' checked' : ''}>Автодобор модулей</label>
            <label class="chk"><input type="checkbox" data-wchk="owen_plc|add_psu"${o.add_psu ? ' checked' : ''}>+ БП =24 В</label>
            <label class="chk"><input type="checkbox" data-wchk="owen_plc|add_pm"${o.add_pm ? ' checked' : ''}>+ Шлюз ПМ210</label>
          </div>
        </section>`;
    } else if (id === 'drive') {
      const d = state.drive;
      html = `${wizTabsHtml('drive')}
        <section class="panel">
          <div class="panel-head"><h2>Привод: ПЧ / УПП / Прямой пуск</h2><span class="small muted">VEDA MC · Siemens SINAMICS · Delta · ОВЕН · ONI · КЭАЗ · EKF</span></div>
          <div class="wiz-presets"><span>Мощность, кВт:</span>${DRV_KW_PRESETS.map(kw => `<button type="button" class="chip${Number(d.kw) === kw ? ' on' : ''}" data-drvkw="${kw}">${kw}</button>`).join('')}</div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0">
            <div style="width:150px">${numFieldHtml('drive', 'kw', 'Мощность, кВт', d.kw, { step: 0.5, min: 0.1 })}</div>
            <div class="opt-grp"><span class="opt-lbl">Сеть</span>${segHtml('drive', 'phs', d.phs, [['3Ф 380В', '3Ф 380В'], ['1Ф 220В', '1Ф 220В']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Режим</span>${segHtml('drive', 'duty', d.duty, [['norm', 'Нормальный'], ['heavy', 'Тяжёлый (+1 ступ.)']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Пуск</span>${segHtml('drive', 'mode', d.mode, [['vfd', 'ПЧ'], ['ss', 'УПП'], ['dol', 'Прямой (DOL)']], true)}</div>
            ${d.mode === 'dol' ? `<div class="opt-grp"><span class="opt-lbl">Катушка</span>${segHtml('drive', 'coil', d.coil, [['230', '~230 В'], ['24', '=24 В']])}</div>` : ''}
            <div class="opt-grp"><span class="opt-lbl">Обороты</span>${segHtml('drive', 'rpm', d.rpm, [[1500, '1500'], [3000, '3000'], [1000, '1000']])}</div>
          </div>
          <div class="check-row">
            <label class="chk"><input type="checkbox" data-wchk="drive|add_cb"${d.add_cb ? ' checked' : ''}>+ Вводной автомат защиты</label>
            <label class="chk"><input type="checkbox" data-wchk="drive|add_motor"${d.add_motor ? ' checked' : ''}>+ Электродвигатель</label>
          </div>
        </section>`;
    } else if (id === 'board') {
      const b = state.board;
      html = `${wizTabsHtml('board')}
        <section class="panel">
          <div class="panel-head"><h2>Конфигуратор щита ЩР</h2><span class="small muted">Сравнение сборок по 6 брендам</span></div>
          ${presetsHtml('board', BRD_PRESETS)}
          <div class="wiz-form">
            ${numFieldHtml('board', 'in_cur', 'Вводной ток, А', b.in_cur, { step: 8, min: 6 })}
            ${numFieldHtml('board', 'l16', 'Розетки C16', b.l16, { step: 1 })}
            ${numFieldHtml('board', 'l10', 'Освещение C10', b.l10, { step: 1 })}
            ${numFieldHtml('board', 'l3p', '3Ф линии 16А', b.l3p, { step: 1 })}
            ${numFieldHtml('board', 'avdt', 'АВДТ мокрые', b.avdt, { step: 1 })}
            ${numFieldHtml('board', 'spare', 'Запас DIN, %', b.spare, { step: 5 })}
          </div>
          <div class="wiz-opts">
            <div class="opt-grp"><span class="opt-lbl">Ввод</span>${segHtml('board', 'phs', b.phs, [['3p', '3Ф'], ['1p', '1Ф']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Аппарат ввода</span>${segHtml('board', 'in_type', b.in_type, [['mcb', 'Автомат'], ['vn', 'Выкл. нагр.']])}</div>
            <div class="opt-grp"><span class="opt-lbl">УЗО, мА</span>${segHtml('board', 'uzo_leak', b.uzo_leak, [[30, '30'], [100, '100'], [300, '300']])}</div>
            <label class="chk"><input type="checkbox" data-wchk="board|rcd"${b.rcd ? ' checked' : ''}>Общее УЗО</label>
            <label class="chk"><input type="checkbox" data-wchk="board|spd"${b.spd ? ' checked' : ''}>УЗИП</label>
          </div>
        </section>`;
    } else if (id === 'cable') {
      const c = state.cable;
      const isPwr = c.purpose === 'power';
      html = `${wizTabsHtml('cable')}
        <section class="panel">
          <div class="panel-head"><h2>Подбор кабеля по ПУЭ-7</h2><span class="small muted">Силовой · Контрольный КИП · RS-485 · Пожарный FRLS</span></div>
          ${presetsHtml('cable', CBL_PRESETS)}
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:12px">
            <div class="opt-grp"><span class="opt-lbl">Назначение</span>${segHtml('cable', 'purpose', c.purpose, [['power', 'Силовой'], ['ctrl', 'Контр. КИП'], ['rs485', 'RS-485'], ['fire', 'Пожарный FRLS']], true)}</div>
            ${isPwr ? `<div class="opt-grp"><span class="opt-lbl">Ввод</span>${segHtml('cable', 'mode', c.mode, [['kw', 'По кВт'], ['amp', 'По току А']], true)}</div>` : ''}
            ${isPwr ? `<div class="opt-grp"><span class="opt-lbl">Фазы</span>${segHtml('cable', 'phs', c.phs, [['3p', '3Ф 5×S'], ['1p', '1Ф 3×S']])}</div>` : ''}
            ${isPwr ? `<div class="opt-grp"><span class="opt-lbl">Жила</span>${segHtml('cable', 'mat', c.mat, [['cu', 'Медь Cu'], ['al', 'Алюминий Al']])}</div>` : ''}
          </div>
          <div class="wiz-form">
            ${isPwr && c.mode === 'kw' ? numFieldHtml('cable', 'kw', 'Мощность, кВт', c.kw, { step: 1, min: 0.1 }) : ''}
            ${isPwr && c.mode === 'amp' ? numFieldHtml('cable', 'amp', 'Ток нагрузки, А', c.amp, { step: 2, min: 0.5 }) : ''}
            ${isPwr ? numFieldHtml('cable', 'u', 'Напряжение, В', c.u, { step: 10, min: 12 }) : ''}
            ${isPwr ? numFieldHtml('cable', 'cosphi', 'cos φ', c.cosphi, { step: 0.05, min: 0.3 }) : ''}
            ${!isPwr ? numFieldHtml('cable', 'ctrl_cores', 'Кол-во жил / пар', c.ctrl_cores, { step: 1, min: 2 }) : ''}
            ${!isPwr ? numFieldHtml('cable', 'ctrl_s', 'Сечение жилы, мм²', c.ctrl_s, { step: 0.25, min: 0.5 }) : ''}
            ${numFieldHtml('cable', 'len', 'Длина линии, м', c.len, { step: 5, min: 1 })}
            ${isPwr ? numFieldHtml('cable', 'du_max', 'Макс. ΔU, %', c.du_max, { step: 0.5, min: 0.5 }) : ''}
            ${isPwr ? numFieldHtml('cable', 'temp', 'Температура, °C', c.temp, { step: 5, min: 0 }) : ''}
            ${isPwr ? numFieldHtml('cable', 'grp', 'Кабелей рядом', c.grp, { step: 1, min: 1 }) : ''}
          </div>
          <div class="wiz-opts">
            ${isPwr ? `<div class="opt-grp"><span class="opt-lbl">Прокладка</span>${segHtml('cable', 'lay', c.lay, [['air', 'Воздух/лоток'], ['pipe', 'В трубе'], ['ground', 'В земле']])}</div>` : ''}
            <div class="opt-grp"><span class="opt-lbl">Пожаростойкость</span>${segHtml('cable', 'fire', c.fire, [['ls', 'LS'], ['frls', 'FRLS'], ['hf', 'HF']])}</div>
            ${isPwr ? `<label class="chk"><input type="checkbox" data-wchk="cable|armor"${c.armor ? ' checked' : ''}>Броня (ВБШв)</label>` : ''}
            ${isPwr ? `<label class="chk"><input type="checkbox" data-wchk="cable|flex"${c.flex ? ' checked' : ''}>Гибкий (КГВВ)</label>` : ''}
            ${!isPwr ? `<label class="chk"><input type="checkbox" data-wchk="cable|screen"${c.screen ? ' checked' : ''}>Экранированный</label>` : ''}
          </div>
        </section>`;
    } else if (id === 'busbar') {
      const b = state.busbar;
      html = `${wizTabsHtml('busbar')}
        <section class="panel">
          <div class="panel-head"><h2>Конфигуратор шин Cu / Al</h2><span class="small muted">С проверкой термической стойкости к Iкз (t = 1 с)</span></div>
          <div class="wiz-form">
            ${numFieldHtml('busbar', 'cur', 'Номинальный ток, А', b.cur, { step: 100, min: 50 })}
            ${numFieldHtml('busbar', 'len', 'Длина трассы, м', b.len, { step: 0.5, min: 0.5 })}
            ${numFieldHtml('busbar', 'temp', 'Темп. среды, °C', b.temp, { step: 5, min: 10 })}
            ${numFieldHtml('busbar', 'ik_ka', 'Ток КЗ Iкз, кА', b.ik_ka, { step: 5, min: 0 })}
          </div>
          <div class="wiz-opts">
            <div class="opt-grp"><span class="opt-lbl">Материал</span>${segHtml('busbar', 'mat', b.mat, [['both', 'Cu + Al'], ['cu', 'Медь М1Т'], ['al', 'Алюм. АД31Т']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Полос / фазу</span>${segHtml('busbar', 'strips', b.strips, [[1, '1'], [2, '2'], [3, '3']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Шин</span>${segHtml('busbar', 'phases', b.phases, [[3, '3 (L1–3)'], [4, '4 (+N)'], [5, '5 (+N+PE)']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Род тока</span>${segHtml('busbar', 'kind', b.kind, [['ac', 'AC ~50 Гц'], ['dc', 'DC =']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Ориентация</span>${segHtml('busbar', 'orient', b.orient, [['edge', 'На ребро'], ['flat', 'Плашмя']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Покрытие</span>${segHtml('busbar', 'paint', b.paint, [['painted', 'Окрашенная'], ['bare', 'Неокраш.']])}</div>
          </div>
        </section>`;
    } else if (id === 'cabinet') {
      const c = state.cabinet;
      const isFill = c.src === 'fill';
      html = `${wizTabsHtml('cabinet')}
        <section class="panel">
          <div class="panel-head"><h2>Подбор шкафа НКУ</h2><span class="small muted">Провенто · DKC · Systeme · EKF · IEK · IPEX</span></div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:12px">
            <div class="opt-grp"><span class="opt-lbl">Режим</span>${segHtml('cabinet', 'src', c.src, [['fill', 'По наполнению'], ['dim', 'По габаритам В×Ш×Г']], true)}</div>
            <div class="opt-grp"><span class="opt-lbl">Подбор</span>${segHtml('cabinet', 'tol', c.tol, [['fit', 'Оптимальный'], ['any', 'Все ≥']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Материал</span>${segHtml('cabinet', 'mat', c.mat, [['all', 'Любой'], ['metal', 'Металл'], ['plastic', 'Пластик'], ['inox', 'Нержав.']])}</div>
            <div class="opt-grp"><span class="opt-lbl">IP</span>${segHtml('cabinet', 'ip', c.ip, [['all', 'Любой'], ['IP31', 'IP31'], ['IP54', 'IP54'], ['IP65', 'IP65'], ['IP66', 'IP66']])}</div>
          </div>
          ${isFill ? `<div class="wiz-form">
            ${numFieldHtml('cabinet', 'mod18', 'Модулей DIN (18 мм)', c.mod18, { step: 6 })}
            ${numFieldHtml('cabinet', 'plc_mods', 'Модулей ПЛК / I/O', c.plc_mods, { step: 2 })}
            ${numFieldHtml('cabinet', 'drives', 'ПЧ / УПП (шт.)', c.drives, { step: 1 })}
            ${numFieldHtml('cabinet', 'mccb', 'Силовых авт. MCCB', c.mccb, { step: 1 })}
            ${numFieldHtml('cabinet', 'spare', 'Запас места, %', c.spare, { step: 5 })}
          </div>` : `<div class="wiz-form">
            ${numFieldHtml('cabinet', 'h', 'Мин. высота, мм', c.h, { step: 100, min: 100 })}
            ${numFieldHtml('cabinet', 'w', 'Мин. ширина, мм', c.w, { step: 100, min: 100 })}
            ${numFieldHtml('cabinet', 'd', 'Мин. глубина, мм', c.d, { step: 50, min: 80 })}
          </div>`}
        </section>`;
    } else if (id === 'calcs') {
      const k = state.calcs;
      html = `${wizTabsHtml('calcs')}
        <div class="page-head" style="margin-bottom:10px"><div><h2 style="margin:0">Инженерные калькуляторы (14)</h2><p>Точные формулы ГОСТ / ПУЭ-7 / IEC 60751 / IEC 60890, шкалы загрузки и переход в каталог</p></div></div>
        <div class="calc-grid">
          <section class="calc-card">
            <h3>1. Мощность ↔ Ток ↔ cos φ</h3><p class="calc-desc">Строгие тождества S² = Pэл² + Q² и S = √3·U·I</p>
            <div class="row-gap">${segHtml('calcs', 'p_mode', k.p_mode, [['kw_to_i', 'кВт → А'], ['i_to_kw', 'А → кВт']])}${segHtml('calcs', 'p_phs', k.p_phs, [['3p', '3Ф'], ['1p', '1Ф']])}</div>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'kw', 'Мощность P, кВт', k.kw, { step: 1 })}
              ${numFieldHtml('calcs', 'amp', 'Ток I, А', k.amp, { step: 2 })}
              ${numFieldHtml('calcs', 'u', 'Напряжение U, В', k.u, { step: 10 })}
              ${numFieldHtml('calcs', 'cos', 'cos φ', k.cos, { step: 0.05 })}
              ${numFieldHtml('calcs', 'eta', 'КПД η', k.eta, { step: 0.02 })}
            </div>
            <div id="calcOut1"></div>
            <button type="button" class="btn sm calc-jump" data-gjump="mcb|">Подобрать автомат →</button>
          </section>
          <section class="calc-card">
            <h3>2. Падение напряжения ΔU</h3><p class="calc-desc">ГОСТ Р 50571.5.52 с учётом реактивного X₀</p>
            <div class="row-gap">${segHtml('calcs', 'du_phs', k.du_phs, [['3p', '3Ф'], ['1p', '1Ф'], ['dc', 'DC']])}${segHtml('calcs', 'du_mat', k.du_mat, [['cu', 'Cu'], ['al', 'Al']])}</div>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'du_i', 'Ток I, А', k.du_i, { step: 2 })}
              ${numFieldHtml('calcs', 'du_u', 'Напряжение, В', k.du_u, { step: 10 })}
              ${numFieldHtml('calcs', 'len', 'Длина L, м', k.len, { step: 5 })}
              ${numFieldHtml('calcs', 's', 'Сечение S, мм²', k.s, { step: 1.5 })}
            </div>
            <div id="calcOut2"></div>
            <button type="button" class="btn sm calc-jump" data-view="cable">Конфигуратор кабеля →</button>
          </section>
          <section class="calc-card">
            <h3>3. Компенсация УКРМ</h3><p class="calc-desc">Расчёт мощности конденсаторной установки и снижения потерь</p>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'uk_kw', 'Активная P, кВт', k.uk_kw, { step: 10 })}
              ${numFieldHtml('calcs', 'uk_cos1', 'Исх. cos φ₁', k.uk_cos1, { step: 0.02 })}
              ${numFieldHtml('calcs', 'cos2', 'Целевой cos φ₂', k.cos2, { step: 0.01 })}
            </div>
            <div id="calcOut3"></div>
          </section>
          <section class="calc-card">
            <h3>4. Тепловой расчёт шкафа НКУ</h3><p class="calc-desc">ГОСТ МЭК 60890, Табл. 1 (площадь Ae и обдув)</p>
            <div class="row-gap">${segHtml('calcs', 'cab_mount', k.cab_mount, [['free', 'Отдельно'], ['wall', 'К стене'], ['row', 'В ряд']])}</div>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'h', 'Высота В, мм', k.h, { step: 100 })}
              ${numFieldHtml('calcs', 'w', 'Ширина Ш, мм', k.w, { step: 100 })}
              ${numFieldHtml('calcs', 'd', 'Глубина Г, мм', k.d, { step: 50 })}
              ${numFieldHtml('calcs', 'p_loss', 'Потери P, Вт', k.p_loss, { step: 25 })}
              ${numFieldHtml('calcs', 'dt', 'Перегрев ΔT, °C', k.dt, { step: 1 })}
            </div>
            <div id="calcOut4"></div>
            <button type="button" class="btn sm calc-jump" data-view="layout">2D эскиз шкафа →</button>
          </section>
          <section class="calc-card">
            <h3>5. Ток КЗ Iкз и выбор Icu</h3><p class="calc-desc">ГОСТ 28249-93 (векторный импеданс Z = √(R² + X²))</p>
            <div class="row-gap">${segHtml('calcs', 'sc_mat', k.sc_mat, [['cu', 'Медь Cu'], ['al', 'Алюм. Al']])}</div>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'kva', 'Трансф., кВА', k.kva, { step: 50 })}
              ${numFieldHtml('calcs', 'uk_pct', 'uк, %', k.uk_pct, { step: 0.5 })}
              ${numFieldHtml('calcs', 'sc_len', 'Длина L, м', k.sc_len, { step: 10 })}
              ${numFieldHtml('calcs', 'sc_s', 'Сечение, мм²', k.sc_s, { step: 5 })}
            </div>
            <div id="calcOut5"></div>
            <button type="button" class="btn sm calc-jump" data-gjump="mccb|">Силовые автоматы →</button>
          </section>
          <section class="calc-card">
            <h3>6. Заполнение трубы и лотка</h3><p class="calc-desc">Контроль нормы 40% (ПУЭ-7)</p>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'cab_n', 'Кабелей, шт.', k.cab_n, { step: 1 })}
              ${numFieldHtml('calcs', 'd_cab', 'Ø кабеля, мм', k.d_cab, { step: 1 })}
              ${numFieldHtml('calcs', 'd_pipe', 'Ø трубы нар., мм', k.d_pipe, { step: 5 })}
              ${numFieldHtml('calcs', 'tray_w', 'Шир. лотка, мм', k.tray_w, { step: 50 })}
              ${numFieldHtml('calcs', 'tray_h', 'Выс. лотка, мм', k.tray_h, { step: 10 })}
            </div>
            <div id="calcOut6"></div>
            <button type="button" class="btn sm calc-jump" data-gjump="u_tray|">Лотки Промрукав →</button>
          </section>
          <section class="calc-card">
            <h3>7. Петля 4–20 мА и Pt100</h3><p class="calc-desc">Масштабирование АЦП, макс. R линии и IEC 60751</p>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'sig_ma', 'Ток петли, мА', k.sig_ma, { step: 1 })}
              ${numFieldHtml('calcs', 'scale_lo', 'Шкала мин.', k.scale_lo, { step: 5 })}
              ${numFieldHtml('calcs', 'scale_hi', 'Шкала макс. (°C/бар)', k.scale_hi, { step: 10 })}
              ${numFieldHtml('calcs', 'psu_v', 'Питание U, В', k.psu_v, { step: 2 })}
              ${numFieldHtml('calcs', 'u_drop_dev', 'Мин. U датчика, В', k.u_drop_dev, { step: 1 })}
              ${numFieldHtml('calcs', 'r_shunt', 'Шунт входа, Ом', k.r_shunt, { step: 50 })}
            </div>
            <div id="calcOut7"></div>
            <button type="button" class="btn sm calc-jump" data-gjump="o_sens|">Датчики КИПиА →</button>
          </section>
          <section class="calc-card">
            <h3>8. Расчёт АКБ для ИБП / РИП</h3><p class="calc-desc">СП 484: дежурный режим + тревога + коэффициент старения</p>
            <div class="row-gap">${segHtml('calcs', 'bat_v', k.bat_v, [[12, '12 В (1 АКБ)'], [24, '24 В (2 АКБ)']])}</div>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'i_stby', 'I деж., А', k.i_stby, { step: 0.1 })}
              ${numFieldHtml('calcs', 't_stby_h', 'Время деж., ч', k.t_stby_h, { step: 4 })}
              ${numFieldHtml('calcs', 'i_alm', 'I трев., А', k.i_alm, { step: 0.2 })}
              ${numFieldHtml('calcs', 't_alm_h', 'Время трев., ч', k.t_alm_h, { step: 0.5 })}
            </div>
            <div id="calcOut8"></div>
            <button type="button" class="btn sm calc-jump" data-view="sec">АПС / СКУД →</button>
          </section>
          <section class="calc-card">
            <h3>9. Бюджет БП =24 В DC (АСУ ТП)</h3><p class="calc-desc">Суммарная нагрузка ПЛК, I/O, HMI, коммутатора, реле и датчиков с запасом</p>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'psu_plc_n', 'ПЛК (10 Вт)', k.psu_plc_n, { step: 1 })}
              ${numFieldHtml('calcs', 'psu_io_n', 'Модули I/O (4 Вт)', k.psu_io_n, { step: 1 })}
              ${numFieldHtml('calcs', 'psu_hmi_n', 'Панели HMI (12 Вт)', k.psu_hmi_n, { step: 1 })}
              ${numFieldHtml('calcs', 'psu_sw_n', 'Switch (8 Вт)', k.psu_sw_n, { step: 1 })}
              ${numFieldHtml('calcs', 'psu_rel_n', 'Реле 24В (1.2 Вт)', k.psu_rel_n, { step: 2 })}
              ${numFieldHtml('calcs', 'psu_sens_n', 'Датчики (1 Вт)', k.psu_sens_n, { step: 2 })}
              ${numFieldHtml('calcs', 'psu_reserve_pct', 'Запас, %', k.psu_reserve_pct, { step: 5 })}
            </div>
            <div id="calcOut9"></div>
            <button type="button" class="btn sm calc-jump" data-gjump="mw_din|24">Подобрать БП DIN →</button>
          </section>
          <section class="calc-card">
            <h3>10. Сечение PE и уставки L-S-I</h3><p class="calc-desc">ПУЭ-7 Табл. 1.7.5 (защитный проводник PE) и селективность вводного MCCB/ACB</p>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'pe_phase_cs', 'Фазное Sф, мм²', k.pe_phase_cs, { step: 5, min: 1.5 })}
              ${numFieldHtml('calcs', 'lsi_in_a', 'Номинал вводн. In, А', k.lsi_in_a, { step: 50, min: 16 })}
              ${numFieldHtml('calcs', 'lsi_load_a', 'Рабочий ток Iр, А', k.lsi_load_a, { step: 10, min: 1 })}
              ${numFieldHtml('calcs', 'lsi_down_a', 'Макс. отход. QF, А', k.lsi_down_a, { step: 10, min: 6 })}
            </div>
            <div id="calcOut10"></div>
            <button type="button" class="btn sm calc-jump" data-gjump="mccb|МП">Автоматы с МП (LSI) →</button>
          </section>
          <section class="calc-card">
            <h3>11. Обогрев шкафа от конденсата</h3><p class="calc-desc">IEC 60890: расчёт мощности PTC-нагревателя по габаритам шкафа из п. 4</p>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'ht_t_min_c', 'Tмин среды, °C', k.ht_t_min_c, { step: 5, min: -60 })}
              ${numFieldHtml('calcs', 'ht_t_in_c', 'Tцел. внутри, °C', k.ht_t_in_c, { step: 2, min: -10 })}
              ${numFieldHtml('calcs', 'ht_p_loss_w', 'Собств. потери, Вт', k.ht_p_loss_w, { step: 10 })}
            </div>
            <div class="check-row" style="margin-top:4px"><label class="chk"><input type="checkbox" data-wchk="calcs|ht_outdoor"${k.ht_outdoor ? ' checked' : ''}>Уличная установка (ветер ×1.8)</label></div>
            <div id="calcOut11"></div>
            <button type="button" class="btn sm calc-jump" data-gjump="sg_clim|">Нагреватели STEGO →</button>
          </section>
          <section class="calc-card">
            <h3>12. Пусковой ток АД и способ пуска</h3><p class="calc-desc">Оценка Iпуск, просадки напряжения ΔUпуск% и выбор DOL / Y-Δ / УПП / ПЧ</p>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'st_kw', 'Двигатель P, кВт', k.st_kw, { step: 3, min: 0.37 })}
              ${numFieldHtml('calcs', 'st_k_start', 'Кратность Iп/Iн', k.st_k_start, { step: 0.5, min: 3 })}
              ${numFieldHtml('calcs', 'st_tx_kva', 'Трансф. ТП, кВА', k.st_tx_kva, { step: 50, min: 25 })}
            </div>
            <div id="calcOut12"></div>
            <button type="button" class="btn sm calc-jump" data-view="drive">Подобрать ПЧ / УПП →</button>
          </section>
          <section class="calc-card">
            <h3>13. Трансформатор 10/0.4 кВ и ТТ учёта</h3><p class="calc-desc">Выбор номинала ТМГ (25–2500 кВА), коэффициента загрузки Кз, токов ВН/НН и ТТ учёта</p>
            <div class="row-gap">${segHtml('calcs', 'tx_n_units', k.tx_n_units, [[1, '1× ТМГ'], [2, '2× ТМГ (N+1)']])}</div>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'tx_p_kw', 'Нагрузка P, кВт', k.tx_p_kw, { step: 25, min: 10 })}
              ${numFieldHtml('calcs', 'tx_cos', 'cos φ нагрузки', k.tx_cos, { step: 0.02, min: 0.5 })}
              ${numFieldHtml('calcs', 'tx_kz_target', 'Целевой Кз', k.tx_kz_target, { step: 0.05, min: 0.4 })}
            </div>
            <div id="calcOut13"></div>
            <button type="button" class="btn sm calc-jump" data-view="meter">Учёт и ТТ →</button>
          </section>
          <section class="calc-card">
            <h3>14. Кабельные вводы PG/MG и наконечники КВТ</h3><p class="calc-desc">Подбор сальника IP68 по наружному Ø, диаметра сверления, наконечника КВТ и термоусадки ТУТ</p>
            <div class="row-gap">${segHtml('calcs', 'gl_thread', k.gl_thread, [['mg', 'Метр. MG'], ['pg', 'Резьба PG']])}${segHtml('calcs', 'gl_core_mat', k.gl_core_mat, [['cu_flex', 'Cu гибк.'], ['cu_solid', 'Cu силов.'], ['al', 'Алюм. Al']])}</div>
            <div class="calc-inputs">
              ${numFieldHtml('calcs', 'gl_cable_od_mm', 'Ø кабеля нар., мм', k.gl_cable_od_mm, { step: 1, min: 3 })}
              ${numFieldHtml('calcs', 'gl_core_cs_mm2', 'Сечение жилы, мм²', k.gl_core_cs_mm2, { step: 2.5, min: 0.5 })}
            </div>
            <div id="calcOut14"></div>
            <div class="row-gap calc-jump">
              <button type="button" class="btn sm" data-gjump="t_gland|">Вводы КВТ →</button>
              <button type="button" class="btn sm" data-gjump="c_lug|">Наконечники КВТ →</button>
            </div>
          </section>
        </div>`;
    } else if (id === 'meter') {
      const m = state.meter;
      html = `${wizTabsHtml('meter')}
        <section class="panel">
          <div class="panel-head"><h2>Учёт, реле напряжения и АВР</h2><span class="small muted">Энергомера · Меркурий · Меандр · Новатек-Электро</span></div>
          ${presetsHtml('meter', MTR_PRESETS)}
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0">
            <div class="opt-grp"><span class="opt-lbl">Сеть</span>${segHtml('meter', 'phs', m.phs, [['3p', '3Ф 380В'], ['1p', '1Ф 220В']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Ток, А</span>${segHtml('meter', 'cur', m.cur, [[25, '25'], [40, '40'], [63, '63'], [100, '100'], [160, '160']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Тариф</span>${segHtml('meter', 'tariff', m.tariff, [['multi', 'Многотариф.'], ['single', 'Однотариф.']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Реле напр.</span>${segHtml('meter', 'prot', m.prot, [['meandr', 'Меандр УЗМ'], ['novatek', 'Новатек РН']])}</div>
            <div class="opt-grp"><span class="opt-lbl">АВР / фазы</span>${segHtml('meter', 'avr', m.avr, [['none', 'Нет'], ['pef', 'ПЭФ'], ['avr', 'АВР']])}</div>
          </div>
          <div class="check-row">
            <label class="chk"><input type="checkbox" data-wchk="meter|rs485"${m.rs485 ? ' checked' : ''}>RS-485 / АСКУЭ</label>
            <label class="chk"><input type="checkbox" data-wchk="meter|add_box"${m.add_box ? ' checked' : ''}>+ Щит ЩУР</label>
          </div>
        </section>`;
    } else if (id === 'eui') {
      const e = state.eui;
      html = `${wizTabsHtml('eui')}
        <section class="panel">
          <div class="panel-head"><h2>ЭУИ и LED-освещение</h2><span class="small muted">Arlight · Mean Well · Werkel · Systeme Electric · IEK · EKF</span></div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Раздел</span>${segHtml('eui', 'tab', e.tab, [['led', 'LED и БП (Mean Well / Arlight)'], ['eui', 'Розетки / выключатели / рамки']], true)}</div>
          </div>
          ${e.tab === 'led' ? `${presetsHtml('eui', LED_PRESETS)}
            <div class="wiz-form">
              ${numFieldHtml('eui', 'led_len', 'Длина ленты, м', e.led_len, { step: 1, min: 0.5 })}
              ${numFieldHtml('eui', 'led_wpm', 'Мощность, Вт/м', e.led_wpm, { step: 0.8, min: 1 })}
              ${numFieldHtml('eui', 'led_res', 'Запас БП, %', e.led_res, { step: 5, min: 0 })}
            </div>
            <div class="wiz-opts">
              <div class="opt-grp"><span class="opt-lbl">Напряжение</span>${segHtml('eui', 'led_v', e.led_v, [[12, '12 В'], [24, '24 В']])}</div>
              <div class="opt-grp"><span class="opt-lbl">Тип БП</span>${segHtml('eui', 'psu_type', e.psu_type, [['din', 'DIN-рейка'], ['ip67', 'IP67 гермет.'], ['ip20', 'IP20 кожух']])}</div>
              <div class="opt-grp"><span class="opt-lbl">Диммирование</span>${segHtml('eui', 'led_dim', e.led_dim, [['none', 'Без'], ['dali', 'DALI'], ['010', '0–10 В'], ['rf', 'RF пульт']])}</div>
            </div>` : `${presetsHtml('eui', EUI_PRESETS)}
            <div class="wiz-opts" style="margin-top:0;margin-bottom:10px;padding-top:0;border-top:0">
              <div class="opt-grp"><span class="opt-lbl">Монтаж</span>${segHtml('eui', 'mount', e.mount, [['in', 'Скрытый'], ['out', 'Накладной']])}</div>
              <div class="opt-grp"><span class="opt-lbl">Цвет</span>${segHtml('eui', 'color', e.color, [['white', 'Белый'], ['black', 'Чёрный'], ['beige', 'Шампань'], ['silver', 'Серебро'], ['graphite', 'Графит']])}</div>
            </div>
            <div class="wiz-form">
              ${numFieldHtml('eui', 'sock', 'Розетки 16А', e.sock, { step: 1 })}
              ${numFieldHtml('eui', 'sock_usb', 'USB / Type-C', e.sock_usb, { step: 1 })}
              ${numFieldHtml('eui', 'sw1', 'Выкл. 1-кл.', e.sw1, { step: 1 })}
              ${numFieldHtml('eui', 'sw2', 'Выкл. 2-кл.', e.sw2, { step: 1 })}
              ${numFieldHtml('eui', 'sw_pass', 'Проходные', e.sw_pass, { step: 1 })}
              ${numFieldHtml('eui', 'dim', 'Диммеры', e.dim, { step: 1 })}
              ${numFieldHtml('eui', 'therm', 'Терморегул.', e.therm, { step: 1 })}
              ${numFieldHtml('eui', 'f1', 'Рамка 1п', e.f1, { step: 1 })}
              ${numFieldHtml('eui', 'f2', 'Рамка 2п', e.f2, { step: 1 })}
              ${numFieldHtml('eui', 'f3', 'Рамка 3п', e.f3, { step: 1 })}
              ${numFieldHtml('eui', 'f4', 'Рамка 4п', e.f4, { step: 1 })}
            </div>`}
        </section>`;
    } else if (id === 'sec') {
      const s = state.sec;
      html = `${wizTabsHtml('sec')}
        <section class="panel">
          <div class="panel-head"><h2>АПС, ОС и СКУД</h2><span class="small muted">Болид «Орион» · Рубеж R3 · PERCo (СП 484)</span></div>
          ${presetsHtml('sec', SEC_PRESETS)}
          <div class="wiz-form">
            ${numFieldHtml('sec', 'smoke', 'Дымовые АПС', s.smoke, { step: 4 })}
            ${numFieldHtml('sec', 'mcp', 'Ручные ИПР', s.mcp, { step: 1 })}
            ${numFieldHtml('sec', 'os_zones', 'Охранные зоны ОС', s.os_zones, { step: 2 })}
            ${numFieldHtml('sec', 'doors', 'Двери СКУД', s.doors, { step: 1 })}
            ${numFieldHtml('sec', 'turnstiles', 'Турникеты', s.turnstiles, { step: 1 })}
            ${numFieldHtml('sec', 'sounders', 'Оповещатели', s.sounders, { step: 2 })}
          </div>
          <div class="wiz-opts">
            <div class="opt-grp"><span class="opt-lbl">Питание</span>${segHtml('sec', 'pwr_v', s.pwr_v, [[12, '12 В'], [24, '24 В']])}</div>
            <label class="chk"><input type="checkbox" data-wchk="sec|add_cable"${s.add_cable ? ' checked' : ''}>+ Кабель КПС FRLS</label>
          </div>
        </section>`;
    } else if (id === 'net') {
      const n = state.net;
      html = `${wizTabsHtml('net')}
        <section class="panel">
          <div class="panel-head"><h2>Пром. сети и телемеханика</h2><span class="small muted">Moxa · Kyland · Энергосервис · Mean Well</span></div>
          ${presetsHtml('net', NET_PRESETS)}
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Режим</span>${segHtml('net', 'tab', n.tab, [['eth', 'Ethernet / шлюзы'], ['tm', 'Шкаф ТМ (ЭНИП-2)']], true)}</div>
            <div class="opt-grp"><span class="opt-lbl">БП =24 В</span>${segHtml('net', 'psu_brand', n.psu_brand, [['mw', 'Mean Well'], ['rf', 'ОВЕН / РФ']])}</div>
          </div>
          ${n.tab === 'eth' ? `
            <div class="wiz-form">
              ${numFieldHtml('net', 'rj45', 'Портов RJ45', n.rj45, { step: 2, min: 1 })}
              ${numFieldHtml('net', 'sfp', 'Портов SFP', n.sfp, { step: 1 })}
              ${numFieldHtml('net', 'ser_ports', 'Портов RS-485/232', n.ser_ports, { step: 1 })}
            </div>
            <div class="wiz-opts">
              <div class="opt-grp"><span class="opt-lbl">Скорость</span>${segHtml('net', 'speed', n.speed, [['100', '100 Мбит/с'], ['1000', '1 Гбит/с']])}</div>
              <div class="opt-grp"><span class="opt-lbl">Управление</span>${segHtml('net', 'mgmt', n.mgmt, [['unmanaged', 'Неупр.'], ['managed', 'Упр. L2/L3']])}</div>
              <div class="opt-grp"><span class="opt-lbl">COM→Eth</span>${segHtml('net', 'ser_mode', n.ser_mode, [['none', 'Нет'], ['nport', 'NPort'], ['mgate', 'MGate']])}</div>
              <label class="chk"><input type="checkbox" data-wchk="net|poe"${n.poe ? ' checked' : ''}>PoE</label>
              <label class="chk"><input type="checkbox" data-wchk="net|add_psu"${n.add_psu ? ' checked' : ''}>+ БП</label>
            </div>` : `
            <div class="wiz-form">
              ${numFieldHtml('net', 'feeders', 'Фидеров', n.feeders, { step: 1, min: 1 })}
              ${numFieldHtml('net', 'tm_di', 'ТС (DI)', n.tm_di, { step: 8 })}
              ${numFieldHtml('net', 'tm_do', 'ТУ (DO)', n.tm_do, { step: 4 })}
            </div>
            <div class="wiz-opts">
              <div class="opt-grp"><span class="opt-lbl">Коммутатор</span>${segHtml('net', 'tm_switch', n.tm_switch, [['ky', 'Kyland'], ['qt', 'QTECH'], ['mx', 'Moxa']])}</div>
              <div class="opt-grp"><span class="opt-lbl">Протокол</span>${segHtml('net', 'proto', n.proto, [['104', 'МЭК 104'], ['61850', 'МЭК 61850'], ['modbus', 'Modbus TCP']])}</div>
              <label class="chk"><input type="checkbox" data-wchk="net|add_enmi"${n.add_enmi ? ' checked' : ''}>+ Индикатор ЭНМИ</label>
            </div>`}
        </section>`;
    } else if (id === 'analogs') {
      const a = state.analogs;
      html = `${wizTabsHtml('analogs')}
        <section class="panel">
          <div class="panel-head"><h2>Подбор аналогов и импортозамещение РФ</h2><span class="small muted">Перекрёстный подбор по ${META?.totals?.brands || 88} брендам · миграция и сравнение вариантов КП</span></div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0">
            <div class="opt-grp"><span class="opt-lbl">Режим</span>${segHtml('analogs', 'tab', a.tab, [['migrate', 'Миграция спецификации'], ['variants', 'Сравнение КП (бренды)'], ['guide', 'Шпаргалка замены (ABB / Legrand / Omron / Rittal / Siemens / Phoenix)']], true)}</div>
            ${a.tab === 'migrate' ? `<div class="opt-grp"><span class="opt-lbl">Целевой бренд</span>
              <select id="analogTargetSel" style="height:32px;padding:0 10px;border:1px solid var(--line);border-radius:var(--r-md);background:var(--surface-2);font-size:13px">
                <option value="best_priced"${a.target_brand === 'best_priced' ? ' selected' : ''}>Выгодный с ценой</option>
                <option value="rf_domestic"${a.target_brand === 'rf_domestic' ? ' selected' : ''}>Только бренды РФ / дружеств.</option>
                ${[['sl', 'ГК «Штиль» (РФ)'], ['m', 'ONI (IEK Group)'], ['iv', 'INNOVERT (ПЧ)'], ['el', 'НПП «ЭЛЕМЕР»'], ['pm', 'НПП «ПРОМА»'], ['vz', 'АО «Взлёт»'], ['t', 'КВТ (РФ)'], ['vt', 'VARTON (LED)'], ['rm', 'РОСМА (РФ)'], ['gt', 'ГОРЭЛТЕХ (Ex)'], ['mz', 'МЗТА «Контар»'], ['st', 'СТЭЗ (РФ)'], ['cw', 'Connectwell'], ['kl', 'Klemsan'], ['dg', 'DEGSON'], ['mt', 'MEYERTEC (ОВЕН)'], ['kp', 'KIPPRIBOR'], ['td', 'ТДС-Прибор'], ['tk', 'НПК ТЕКО (РФ)'], ['eh', 'ELHART'], ['qt', 'QTECH (РФ)'], ['kn', 'КОНТАКТОР (РФ)'], ['tdm', 'TDM ELECTRIC'], ['in', 'INVT'], ['wt', 'Weintek HMI'], ['k', 'КЭАЗ'], ['e', 'EKF'], ['i', 'IEK'], ['s', 'Systeme Electric'], ['n', 'Chint'], ['d', 'Dekraft'], ['o', 'ОВЕН'], ['h', 'Shenler'], ['mw', 'Mean Well'], ['ky', 'Kyland'], ['dl', 'Delta']].map(([bid, nm]) => `<option value="${bid}"${a.target_brand === bid ? ' selected' : ''}>${nm}</option>`).join('')}
              </select></div>
              <label class="chk"><input type="checkbox" data-wchk="analogs|only_priced"${a.only_priced ? ' checked' : ''}>Только с ценой</label>` : ''}
          </div>
        </section>`;
    } else if (id === 'terminals') {
      const t = state.terminals;
      html = `${wizTabsHtml('terminals')}
        <section class="panel">
          <div class="panel-head"><h2>Конфигуратор клеммников DIN TH35</h2>
            <div class="row-gap">
              <span class="small muted">Connectwell · СТЭЗ · Klemsan · DEGSON · MEYERTEC</span>
              ${t.mode === 'plc_xt' ? '<button type="button" class="btn sm" id="xtFromSpecBtn">Из текущей спец.</button>' : ''}
              <button type="button" class="btn sm dxf-btn" id="dlTermDxfBtn" title="Скачать чертёж клеммника в AutoCAD R2010 DXF с рамкой ГОСТ">AutoCAD .DXF</button>
            </div>
          </div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Режим</span>${segHtml('terminals', 'mode', t.mode, [['strip', 'Сборная рейка XT'], ['plc_xt', 'Кросс ПЛК / КИПиА'], ['dist', 'Силовое распределение']], true)}</div>
            <div class="opt-grp"><span class="opt-lbl">Зажим</span>${segHtml('terminals', 'tech', t.tech, [['all', 'Все'], ['screw', 'Винтовые'], ['pushin', 'Push-in']])}</div>
            <label class="chk"><input type="checkbox" data-wchk="terminals|sig_2lvl"${t.sig_2lvl ? ' checked' : ''}>2-уровневые (экономия 50%)</label>
          </div>
          ${t.mode === 'plc_xt' ? `<div class="wiz-form">
            ${numFieldHtml('terminals', 'di', 'Каналов DI', t.di, { step: 4 })}
            ${numFieldHtml('terminals', 'do_ch', 'Каналов DO', t.do_ch, { step: 4 })}
            ${numFieldHtml('terminals', 'ai_2w', 'AI 4–20 мА (2-пр.)', t.ai_2w, { step: 2 })}
            ${numFieldHtml('terminals', 'ai_rtd', 'ТСМ/ТСП (3-пр.)', t.ai_rtd, { step: 2 })}
            ${numFieldHtml('terminals', 'ao', 'Каналов AO', t.ao, { step: 2 })}
            ${numFieldHtml('terminals', 'spare_pct', 'Запас, %', t.spare_pct, { step: 5 })}
          </div>` : t.mode === 'dist' ? `<div class="wiz-form">
            ${numFieldHtml('terminals', 'in_cur', 'Вводной ток, А', t.in_cur, { step: 20, min: 25 })}
            ${numFieldHtml('terminals', 'poles', 'Полюсов (3/4/5)', t.poles, { step: 1, min: 3 })}
            ${numFieldHtml('terminals', 'out_feeders', 'Отходящих линий', t.out_feeders, { step: 2, min: 2 })}
            ${numFieldHtml('terminals', 'out_cs', 'Сеч. отходящих, мм²', t.out_cs, { step: 1.5, min: 2.5 })}
            ${numFieldHtml('terminals', 'spare_pct', 'Запас, %', t.spare_pct, { step: 5 })}
          </div>` : `<div class="wiz-form">
            ${numFieldHtml('terminals', 'power_cs', 'Силовое сеч., мм²', t.power_cs, { step: 1.5, min: 2.5 })}
            ${numFieldHtml('terminals', 'power_l', 'Фазных L', t.power_l, { step: 1 })}
            ${numFieldHtml('terminals', 'power_n', 'Нейтраль N (син.)', t.power_n, { step: 1 })}
            ${numFieldHtml('terminals', 'power_pe', 'Земля PE (ж/з)', t.power_pe, { step: 1 })}
            ${numFieldHtml('terminals', 'dc_pairs', 'Пар +24В / 0В', t.dc_pairs, { step: 2 })}
            ${numFieldHtml('terminals', 'sig_feed', 'Сигнальных XT', t.sig_feed, { step: 4 })}
            ${numFieldHtml('terminals', 'sig_fuse', 'С предохр. LED 24В', t.sig_fuse, { step: 1 })}
            ${numFieldHtml('terminals', 'sig_disc', 'С размыкателем', t.sig_disc, { step: 1 })}
            ${numFieldHtml('terminals', 'spare_pct', 'Запас, %', t.spare_pct, { step: 5 })}
          </div>`}
        </section>`;
    } else if (id === 'tkp') {
      html = `${wizTabsHtml('tkp')}<div id="tkpRoot"><div class="loading-row">Загрузка совместного ТКП…</div></div>`;
    } else if (id === 'sld') {
      const s = state.sld;
      html = `${wizTabsHtml('sld')}
        <section class="panel">
          <div class="panel-head"><h2>Однолинейная схема щита (ГОСТ 2.702 / ЕСКД)</h2>
            <div class="row-gap">
              <button type="button" class="btn sm dxf-btn" id="dlSldDxfBtn" title="Скачать однолинейную схему в AutoCAD R2010 DXF с рамкой А3 и штампом Форма 1">AutoCAD .DXF</button>
              <button type="button" class="btn sm" id="dlSldSvgBtn">Скачать .SVG</button>
              <button type="button" class="btn sm" id="printSldBtn">Печать</button>
            </div>
          </div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Сеть</span>${segHtml('sld', 'supply', s.supply, [['3P400', '3Ф ~400 В'], ['1P230', '1Ф ~230 В']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Заземление</span>${segHtml('sld', 'earthing', s.earthing, [['TN-S', 'TN-S'], ['TN-C-S', 'TN-C-S']])}</div>
          </div>
          <div class="wiz-form">
            <div class="field"><label>Обозначение щита</label><input type="text" id="sldTitleIn" value="${esc(s.title)}" placeholder="ЩР-1 / ШУ-1"></div>
            ${numFieldHtml('sld', 'ks', 'Коэф. спроса Кс', s.ks, { step: 0.05, min: 0.3 })}
            ${numFieldHtml('sld', 'cos_phi', 'cos φ', s.cos_phi, { step: 0.02, min: 0.6 })}
          </div>
        </section>`;
    } else if (id === 'avr') {
      const av = state.avr;
      html = `${wizTabsHtml('avr')}
        <section class="panel">
          <div class="panel-head"><h2>Конфигуратор АВР (2/3 ввода, ДГУ и ИБП управления)</h2>
            <div class="row-gap">
              <button type="button" class="btn sm dxf-btn" id="dlAvrDxfBtn" title="Скачать однолинейную схему АВР в AutoCAD R2010 DXF (А3, штамп ГОСТ)">AutoCAD .DXF</button>
              <button type="button" class="btn sm" id="dlAvrSvgBtn">Скачать .SVG</button>
            </div>
          </div>
          <div class="wiz-presets"><span>Номинал, А:</span>${[25, 40, 63, 100, 160, 250, 400, 630].map(a => `<button type="button" class="chip${av.current_a === a ? ' on' : ''}" data-avrcur="${a}">${a} А</button>`).join('')}</div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Схема АВР</span>${segHtml('avr', 'scheme', av.scheme, [['2to1', '2 ввода → 1 шина'], ['2to2', '2 ввода + секционник (2 из 3)'], ['grid_gen', 'Сеть + ДГУ (генератор)']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Полюса</span>${segHtml('avr', 'poles', av.poles, [['3P', '3P (L1-L3)'], ['4P', '4P (+N разрыв)']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Исполнение</span>${segHtml('avr', 'arch', av.arch, [['auto', 'Авто'], ['contactor', 'Контакторы'], ['ats', 'Моноблок АВР'], ['mccb', 'MCCB + привод']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Логика</span>${segHtml('avr', 'ctrl', av.ctrl, [['plc', 'Контроллер ПР200'], ['relay', 'РКФ + реле']])}</div>
          </div>
          <div class="wiz-form">
            ${numFieldHtml('avr', 'current_a', 'Номинальный ток, А', av.current_a, { step: 25, min: 16 })}
          </div>
          <div class="check-row">
            <label class="chk"><input type="checkbox" data-wchk="avr|ups_ctrl"${av.ups_ctrl ? ' checked' : ''}>+ ИБП цепей упр. (Бастион СКАТ-2400 DIN)</label>
            <label class="chk"><input type="checkbox" data-wchk="avr|add_cab"${av.add_cab ? ' checked' : ''}>+ Шкаф НКУ IP54</label>
          </div>
        </section>`;
    } else if (id === 'selectivity') {
      const se = state.selectivity;
      const isLsi = se.up_kind === 'mccb_lsi';
      html = `${wizTabsHtml('selectivity')}
        <section class="panel">
          <div class="panel-head"><h2>Селективность защиты и время-токовые кривые (ВТХ IEC 60898 / 60947-2)</h2>
            <div class="row-gap">
              <button type="button" class="btn sm" id="dlSelSvgBtn">Скачать ВТХ .SVG</button>
            </div>
          </div>
          <div class="wiz-presets"><span>Сценарии:</span>
            <button type="button" class="chip" data-selpre="lsi_ok">MCCB LSI 250А → C16 (полная)</button>
            <button type="button" class="chip" data-selpre="tm_part">MCCB TM 100А → C16 (частичная)</button>
            <button type="button" class="chip" data-selpre="mcb_bad">MCB C32 → C16 (перехлёст)</button>
            <button type="button" class="chip" data-selpre="ik1_fail">Длинная линия Iк1=120А (ПУЭ 1.7.79)</button>
          </div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Вышестоящий QF1</span>${segHtml('selectivity', 'up_kind', se.up_kind, [['mccb_lsi', 'MCCB Электр. LSI'], ['mccb_tm', 'MCCB Термомагн.'], ['mcb_c', 'MCB C'], ['mcb_d', 'MCB D']], true)}</div>
            <div class="opt-grp"><span class="opt-lbl">Нижестоящий QF2</span>${segHtml('selectivity', 'dn_kind', se.dn_kind, [['mcb_b', 'MCB B'], ['mcb_c', 'MCB C'], ['mcb_d', 'MCB D']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Кабель (I²t)</span>${segHtml('selectivity', 'cable_mat', se.cable_mat, [['cu_pvc', 'Cu ПВХ (k=115)'], ['cu_xlpe', 'Cu СПЭ (k=143)'], ['al_pvc', 'Al ПВХ (k=76)']])}</div>
          </div>
          <div class="wiz-form">
            ${numFieldHtml('selectivity', 'up_in_a', 'QF1 In, А', se.up_in_a, { step: 25, min: 16 })}
            ${isLsi ? numFieldHtml('selectivity', 'up_isd_mult', 'QF1 Isd (×In)', se.up_isd_mult, { step: 1, min: 2 }) : ''}
            ${isLsi ? numFieldHtml('selectivity', 'up_tsd_s', 'QF1 задержка tsd, с', se.up_tsd_s, { step: 0.05, min: 0.05 }) : ''}
            ${numFieldHtml('selectivity', 'dn_in_a', 'QF2 In, А', se.dn_in_a, { step: 2, min: 6 })}
            ${numFieldHtml('selectivity', 'ik3_ka', 'Iк3 (3Ф КЗ), кА', se.ik3_ka, { step: 0.5, min: 0.2 })}
            ${numFieldHtml('selectivity', 'ik1_ka', 'Iк1 (петля Ф-0), кА', se.ik1_ka, { step: 0.1, min: 0.05 })}
            ${numFieldHtml('selectivity', 'cable_cs', 'Сечение кабеля, мм²', se.cable_cs, { step: 0.5, min: 1.5 })}
          </div>
        </section>`;
    } else if (id === 'wiring') {
      const w = state.wiring;
      html = `${wizTabsHtml('wiring')}
        <section class="panel">
          <div class="panel-head"><h2>Сборочный пакет цеха НКУ: Таблица Э4, Бирки и Паспорт ПСИ</h2>
            <div class="row-gap">
              <button type="button" class="btn sm primary" id="dlWiringXlsxBtn">Таблица Э4 .XLSX</button>
              <button type="button" class="btn sm primary" id="dlPassportDocxBtn">Паспорт + ПСИ .DOCX</button>
              <button type="button" class="btn sm" id="dlLabelsSvgBtn">Бирки .SVG</button>
            </div>
          </div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Раздел пакета</span>${segHtml('wiring', 'tab', w.tab, [['e4', 'Таблица Э4 + ПуГВ'], ['labels', 'Лист бирок и шильдиков'], ['psi', 'Паспорт НКУ и ПСИ']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Сеть</span>${segHtml('wiring', 'supply', w.supply, [['3P400', '3Ф ~400 В'], ['1P230', '1Ф ~230 В']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Цепи упр.</span>${segHtml('wiring', 'ctrl_v', w.ctrl_v, [['24DC', '=24 В DC'], ['230AC', '~230 В AC']])}</div>
            <div class="opt-grp"><span class="opt-lbl">IP</span>${segHtml('wiring', 'ip', w.ip, [['IP31', 'IP31'], ['IP54', 'IP54'], ['IP65', 'IP65']])}</div>
          </div>
          <div class="wiz-form">
            <div class="field"><label>Обозначение шкафа</label><input type="text" id="wiringTitleIn" value="${esc(w.title)}" placeholder="ШУН-1 / ЩР-1"></div>
          </div>
        </section>`;
    } else if (id === 'lighting') {
      const lt = state.lighting;
      html = `${wizTabsHtml('lighting')}
        <section class="panel">
          <div class="panel-head"><h2>Расчёт освещённости помещений (СП 52.13330 · Метод КИ)</h2>
            <div class="row-gap">
              <button type="button" class="btn sm" id="dlLightSvgBtn">План .SVG</button>
            </div>
          </div>
          <div class="wiz-presets"><span>Помещения:</span>
            <button type="button" class="chip" data-ltpre="workshop">Цех 18×12 м (300 лк)</button>
            <button type="button" class="chip" data-ltpre="office">Офис 10×6 м (400 лк)</button>
            <button type="button" class="chip" data-ltpre="warehouse">Склад 30×18 м (150 лк)</button>
            <button type="button" class="chip" data-ltpre="switchgear">Щитовая 6×4 м (200 лк)</button>
          </div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Светильник</span>${segHtml('lighting', 'fixture_kind', lt.fixture_kind, [['arctic50', 'ARCTIC LED 50W IP65'], ['arctic36', 'ARCTIC ECO 36W IP65'], ['office36', 'OPL/R 595×595 Офис'], ['insel70', 'INSEL 70W Ex'], ['insel120', 'INSEL 120W Ex']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Отражение (П/С/П)</span>${segHtml('lighting', 'refl', lt.refl, [['70_50_20', 'Светлое 70/50/20'], ['50_30_10', 'Среднее 50/30/10'], ['30_10_10', 'Тёмное 30/10/10']])}</div>
          </div>
          <div class="wiz-form">
            ${numFieldHtml('lighting', 'length_m', 'Длина a, м', lt.length_m, { step: 2, min: 2 })}
            ${numFieldHtml('lighting', 'width_m', 'Ширина b, м', lt.width_m, { step: 2, min: 2 })}
            ${numFieldHtml('lighting', 'mount_h_m', 'Высота подвеса H, м', lt.mount_h_m, { step: 0.5, min: 2.2 })}
            ${numFieldHtml('lighting', 'target_lux', 'Норма освещ. Eн, лк', lt.target_lux, { step: 50, min: 50 })}
            ${numFieldHtml('lighting', 'kz', 'Коэф. запаса Kз', lt.kz, { step: 0.1, min: 1.1 })}
          </div>
        </section>`;
    } else if (id === 'grounding') {
      const g = state.grounding;
      html = `${wizTabsHtml('grounding')}
        <section class="panel">
          <div class="panel-head"><h2>Контур заземления и молниезащита (ПУЭ-7 / СО 153-34.21.122)</h2>
            <div class="row-gap">
              <button type="button" class="btn sm dxf-btn" id="dlGndDxfBtn" title="Скачать чертёж контура заземления в AutoCAD R2010 DXF (А3, штамп ГОСТ)">AutoCAD .DXF</button>
              <button type="button" class="btn sm" id="dlGndSvgBtn">Чертёж .SVG</button>
            </div>
          </div>
          <div class="wiz-presets"><span>Грунт (ρ, Ом·м):</span>
            <button type="button" class="chip" data-soil="25">Торф (25)</button>
            <button type="button" class="chip" data-soil="50">Глина (50)</button>
            <button type="button" class="chip" data-soil="100">Суглинок (100)</button>
            <button type="button" class="chip" data-soil="200">Супесь (200)</button>
            <button type="button" class="chip" data-soil="300">Песок вл. (300)</button>
            <button type="button" class="chip" data-soil="600">Песок сух. (600)</button>
          </div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Схема контура</span>${segHtml('grounding', 'layout', g.layout, [['triangle', 'Замкнутый контур'], ['line', 'В ряд (линия)'], ['deep', 'Одиночный глубинный']], true)}</div>
            <div class="opt-grp"><span class="opt-lbl">Норма R, Ом</span>${segHtml('grounding', 'target_r', g.target_r, [[4, '≤ 4 Ом (380В)'], [10, '≤ 10 Ом (повт.)'], [2, '≤ 2 Ом (ЦОД)'], [1, '≤ 1 Ом (Газ/АЗС)']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Климат. зона</span>${segHtml('grounding', 'climate_zone', g.climate_zone, [[1, 'Зона 1 (Север)'], [2, 'Зона 2 (Центр)'], [3, 'Зона 3'], [4, 'Зона 4 (Юг)']])}</div>
            <label class="chk"><input type="checkbox" data-wchk="grounding|add_lps"${g.add_lps ? ' checked' : ''}>+ Молниезащита (РД 34.21.122)</label>
          </div>
          <div class="wiz-form">
            ${numFieldHtml('grounding', 'rho', 'Уд. сопр. ρ, Ом·м', g.rho, { step: 25, min: 10 })}
            ${numFieldHtml('grounding', 'rod_len_m', 'Длина штыря Lv, м', g.rod_len_m, { step: 1.5, min: 1.5 })}
            ${g.layout !== 'deep' ? numFieldHtml('grounding', 'rod_count', 'Число штырей n', g.rod_count, { step: 1, min: 1 }) : ''}
            ${g.layout !== 'deep' ? numFieldHtml('grounding', 'spacing_m', 'Шаг a, м', g.spacing_m, { step: 1, min: 2 }) : ''}
            ${numFieldHtml('grounding', 'depth_m', 'Глубина t₀, м', g.depth_m, { step: 0.1, min: 0.5 })}
            ${g.add_lps ? `${numFieldHtml('grounding', 'lps_mast_h_m', 'Высота мачты h, м', g.lps_mast_h_m, { step: 1, min: 4 })}${numFieldHtml('grounding', 'lps_obj_h_m', 'Высота здания hx, м', g.lps_obj_h_m, { step: 1, min: 1 })}` : ''}
          </div>
        </section>`;
    } else if (id === 'heating') {
      const h = state.heating;
      html = `${wizTabsHtml('heating')}
        <section class="panel">
          <div class="panel-head"><h2>Электрообогрев трубопроводов (теплопотери + греющий кабель)</h2>
            <div class="row-gap">
              <button type="button" class="btn sm" id="dlHeatSvgBtn">Схема .SVG</button>
            </div>
          </div>
          <div class="wiz-presets"><span>Типовые трубы:</span>
            <button type="button" class="chip" data-htpre="water50">Водопровод Ø57 (25 м)</button>
            <button type="button" class="chip" data-htpre="ind89">Пром. труба Ø89 (35 м, -30°C)</button>
            <button type="button" class="chip" data-htpre="oil159">Магистраль Ø159 (60 м, +25°C)</button>
            <button type="button" class="chip" data-htpre="arctic">Север Ø108 (50 м, -45°C)</button>
          </div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Теплоизоляция</span>${segHtml('heating', 'insul_type', h.insul_type, [['mineral', 'Минвата (λ=0.042)'], ['ppu', 'ППУ (λ=0.030)'], ['rubber', 'Каучук (λ=0.038)'], ['pe', 'ПЭ вспенен.']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Назначение</span>${segHtml('heating', 'zone', h.zone, [['ind', 'Промышленная (НТМ2-БТ)'], ['comm', 'ЖКХ / Водопровод (Freezstop)']])}</div>
          </div>
          <div class="wiz-form">
            ${numFieldHtml('heating', 'dn_mm', 'Диаметр трубы Ø, мм', h.dn_mm, { step: 10, min: 15 })}
            ${numFieldHtml('heating', 'length_m', 'Длина трубы L, м', h.length_m, { step: 5, min: 2 })}
            ${numFieldHtml('heating', 'insul_mm', 'Изоляция δ, мм', h.insul_mm, { step: 10, min: 10 })}
            ${numFieldHtml('heating', 't_maint_c', 'Поддержка Tподд, °C', h.t_maint_c, { step: 5, min: 2 })}
            ${numFieldHtml('heating', 't_amb_c', 'Мин. улица Tмин, °C', h.t_amb_c, { step: 5, min: -55 })}
            ${numFieldHtml('heating', 'valves', 'Задвижек, шт.', h.valves, { step: 1, min: 0 })}
            ${numFieldHtml('heating', 'flanges', 'Фланцев, пар', h.flanges, { step: 1, min: 0 })}
          </div>
        </section>`;
    } else if (id === 'cablesched') {
      const cs = state.cablesched;
      html = `${wizTabsHtml('cablesched')}
        <section class="panel">
          <div class="panel-head"><h2>Кабельный журнал щита (ГОСТ 21.613)</h2>
            <div class="row-gap">
              <button type="button" class="btn sm primary" id="dlCableSchedXlsxBtn" title="Скачать 2-листовый Кабельный журнал и Сводную ведомость в Excel .xlsx">Скачать журнал .XLSX</button>
            </div>
          </div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Сеть</span>${segHtml('cablesched', 'supply', cs.supply, [['3P400', '3Ф ~400 В'], ['1P230', '1Ф ~230 В']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Исполнение</span>${segHtml('cablesched', 'fire', cs.fire, [['ls', 'нг(А)-LS'], ['frls', 'нг(А)-FRLS'], ['hf', 'нг(А)-HF']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Жила</span>${segHtml('cablesched', 'mat', cs.mat, [['cu', 'Медь (Cu)'], ['al', 'Алюминий (Al)']])}</div>
          </div>
          <div class="wiz-form">
            <div class="field"><label>Обозначение щита</label><input type="text" id="csTitleIn" value="${esc(cs.title)}" placeholder="ЩР-1 / ШУ-1"></div>
            ${numFieldHtml('cablesched', 'default_len_m', 'Баз. длина трассы, м', cs.default_len_m, { step: 5, min: 2 })}
            ${numFieldHtml('cablesched', 'reserve_pct', 'Запас на разделку, %', cs.reserve_pct, { step: 5, min: 0 })}
          </div>
        </section>`;
    } else if (id === 'layout') {
      const l = state.layout;
      html = `${wizTabsHtml('layout')}
        <section class="panel">
          <div class="panel-head"><h2>Компоновка шкафа НКУ 2D / 3D и фасад двери</h2>
            <div class="row-gap">
              <button type="button" class="btn sm dxf-btn" id="dlLayoutDxfBtn" title="Скачать чертёж монтажной панели в AutoCAD R2010 DXF (А3, штамп ГОСТ)">Панель .DXF</button>
              <button type="button" class="btn sm dxf-btn" id="dlDoorDxfBtn" title="Скачать чертёж фасада двери с таблицей вырезов в AutoCAD R2010 DXF">Фасад .DXF</button>
              <button type="button" class="btn sm" id="dlSvgBtn">Скачать .SVG</button>
              <button type="button" class="btn sm" id="printSvgBtn">Печать</button>
            </div>
          </div>
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Вид</span>${segHtml('layout', 'view_mode', l.view_mode, [['panel', 'Монтажная панель 2D'], ['door', 'Фасад двери (вырезы)'], ['3d', '3D Модель (интерактив)']])}</div>
            <div class="opt-grp"><span class="opt-lbl">Размер шкафа</span>${segHtml('layout', 'auto_size', l.auto_size ? '1' : '0', [['1', 'Авто по спец.'], ['0', 'Вручную']], true)}</div>
            <div class="opt-grp"><span class="opt-lbl">IP</span>${segHtml('layout', 'ip', l.ip, [['IP31', 'IP31'], ['IP54', 'IP54'], ['IP65', 'IP65'], ['IP66', 'IP66']])}</div>
            <label class="chk"><input type="checkbox" data-wchk="layout|add_ducts"${l.add_ducts ? ' checked' : ''}>+ Перфокороба</label>
            <label class="chk"><input type="checkbox" data-wchk="layout|add_terminals"${l.add_terminals ? ' checked' : ''}>+ Клеммы XT1</label>
          </div>
          <div class="wiz-form">
            ${l.auto_size ? numFieldHtml('layout', 'spare_pct', 'Запас высоты, %', l.spare_pct, { step: 5 }) : `${numFieldHtml('layout', 'cab_h', 'Высота В, мм', l.cab_h, { step: 100, min: 300 })}${numFieldHtml('layout', 'cab_w', 'Ширина Ш, мм', l.cab_w, { step: 100, min: 250 })}${numFieldHtml('layout', 'cab_d', 'Глубина Г, мм', l.cab_d, { step: 50, min: 150 })}`}
          </div>
        </section>`;
    } else if (id === 'ups') {
      const u = state.ups;
      const isStab = u.mode === 'stab';
      html = `${wizTabsHtml('ups')}
        <section class="panel">
          <div class="panel-head"><h2>ИБП и стабилизаторы питания</h2>
            <div class="row-gap">
              <span class="small muted">ГК «Штиль» · ИМПУЛЬС · Бастион SKAT</span>
              <button type="button" class="btn sm" id="dlUpsSvgBtn">Схема и график .SVG</button>
            </div>
          </div>
          ${presetsHtml('ups', UPS_PRESETS)}
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Тип устройства</span>${segHtml('ups', 'mode', u.mode, [['ups_online', 'ИБП On-Line'], ['ups_line', 'ИБП Line-Int'], ['stab', 'Стабилизатор ИнСтаб']], true)}</div>
            <div class="opt-grp"><span class="opt-lbl">Фазы</span>${segHtml('ups', 'phases', u.phases, [['1P', '1Ф ~230 В'], ['3P', '3Ф ~400 В']])}</div>
            ${!isStab ? `<div class="opt-grp"><span class="opt-lbl">Шина АКБ DC</span>${segHtml('ups', 'dc_bus_v', u.dc_bus_v, [[0, 'Авто'], [24, '24 В'], [36, '36 В'], [48, '48 В'], [72, '72 В'], [96, '96 В'], [192, '192 В']])}</div>` : ''}
          </div>
          <div class="wiz-form">
            ${numFieldHtml('ups', 'load_w', 'Мощность нагрузки P, Вт', u.load_w, { step: 250, min: 50 })}
            ${numFieldHtml('ups', 'cos_phi', 'cos φ нагрузки', u.cos_phi, { step: 0.05, min: 0.5 })}
            ${numFieldHtml('ups', 'surge_k', 'Пусковой коэф. kп', u.surge_k, { step: 0.1, min: 1 })}
            ${numFieldHtml('ups', 'reserve_pct', 'Запас мощности, %', u.reserve_pct, { step: 5, min: 0 })}
            ${!isStab ? numFieldHtml('ups', 'autonomy_min', 'Автономия, мин', u.autonomy_min, { step: 10, min: 5 }) : ''}
          </div>
          <div class="check-row">
            <label class="chk"><input type="checkbox" data-wchk="ups|redundancy_n1"${u.redundancy_n1 ? ' checked' : ''}>Резервирование N+1</label>
            <label class="chk"><input type="checkbox" data-wchk="ups|add_bypass"${u.add_bypass ? ' checked' : ''}>+ Сервисный байпас / вводной АВ и УЗИП</label>
          </div>
        </section>`;
    } else if (id === 'hvac') {
      const h = state.hvac;
      const isItp = h.system_type === 'itp_heat';
      const isElec = h.system_type === 'vent_elec';
      html = `${wizTabsHtml('hvac')}
        <section class="panel">
          <div class="panel-head"><h2>Шкаф вентиляции и ИТП (HVAC)</h2>
            <div class="row-gap">
              <span class="small muted">ОВЕН · ONI · INNOVERT · ЭЛЕМЕР · ПРОМА · Взлёт</span>
              <button type="button" class="btn sm" id="dlHvacSvgBtn">Мнемосхема P&amp;ID .SVG</button>
            </div>
          </div>
          ${presetsHtml('hvac', HVAC_PRESETS)}
          <div class="wiz-opts" style="margin-top:0;padding-top:0;border-top:0;margin-bottom:10px">
            <div class="opt-grp"><span class="opt-lbl">Тип системы</span>${segHtml('hvac', 'system_type', h.system_type, [['vent_water', 'Вентиляция (водяной калор.)'], ['vent_elec', 'Вентиляция (электро ТЭН)'], ['itp_heat', 'ИТП / ЦТП (теплопункт)']], true)}</div>
          </div>
          <div class="wiz-form">
            ${numFieldHtml('hvac', 'supply_kw', isItp ? 'Насос отопления, кВт' : 'Приточный вент., кВт', h.supply_kw, { step: 0.5, min: 0.37 })}
            ${numFieldHtml('hvac', 'exhaust_kw', isItp ? 'Насос ГВС / подпитки, кВт' : 'Вытяжной вент., кВт', h.exhaust_kw, { step: 0.5, min: 0 })}
            ${isElec ? numFieldHtml('hvac', 'heater_kw', 'Электрокалорифер ТЭН, кВт', h.heater_kw, { step: 3, min: 3 }) : ''}
          </div>
          <div class="check-row">
            <label class="chk"><input type="checkbox" data-wchk="hvac|supply_vfd"${h.supply_vfd ? ' checked' : ''}>${isItp ? 'ПЧ на насосах отопления' : 'ПЧ на приточном вент.'}</label>
            <label class="chk"><input type="checkbox" data-wchk="hvac|exhaust_vfd"${h.exhaust_vfd ? ' checked' : ''}>${isItp ? 'ПЧ на насосах ГВС' : 'ПЧ на вытяжке'}</label>
            ${!isItp ? `<label class="chk"><input type="checkbox" data-wchk="hvac|has_recup"${h.has_recup ? ' checked' : ''}>Рекуператор</label>
              <label class="chk"><input type="checkbox" data-wchk="hvac|has_cooler"${h.has_cooler ? ' checked' : ''}>Охладитель</label>
              <label class="chk"><input type="checkbox" data-wchk="hvac|fire_stop"${h.fire_stop ? ' checked' : ''}>Пожарный стоп (АПС)</label>` : `<label class="chk"><input type="checkbox" data-wchk="hvac|pump_reserve"${h.pump_reserve ? ' checked' : ''}>Резерв насосов (основн./резерв.)</label>
              <label class="chk"><input type="checkbox" data-wchk="hvac|has_heat_meter"${h.has_heat_meter ? ' checked' : ''}>Теплосчётчик (Взлёт ТСРВ)</label>`}
            <label class="chk"><input type="checkbox" data-wchk="hvac|modbus"${h.modbus ? ' checked' : ''}>Modbus RTU / TCP</label>
          </div>
        </section>`;
    }

    $('#mainView').innerHTML = `<div id="wizShell">${html}</div>${id === 'calcs' ? '' : '<div id="wizResults"><div class="loading-row">Расчёт…</div></div>'}`;
    refreshWizardResults(id);
  }

  /* ---------- Refresh ONLY #wizResults (Zero Focus Loss!) ---------- */
  async function refreshWizardResults(id) {
    if (activeWizAbort) activeWizAbort.abort();
    activeWizAbort = new AbortController();
    const signal = activeWizAbort.signal;
    const post = (url, body) => api(url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body), signal });

    try {
      if (id === 'calcs') {
        const d = await post('/api/wiz/calcs', state.calcs);
        const k = state.calcs;
        $('#calcOut1').innerHTML = `<div class="calc-formula">${esc(d.formula_1)}</div><div class="calc-out">
          <div class="calc-metric"><span>Ток 3Ф / 1Ф</span><strong>${d.current_3p_a} / ${d.current_1p_a} А</strong></div>
          <div class="calc-metric"><span>P из ${k.amp} А</span><strong>${d.p_from_i_kw} кВт</strong></div>
          <div class="calc-metric"><span>S (кВА) / Q (квар)</span><strong>${Number(d.s_kva).toFixed(1)} / ${Number(d.q_kvar).toFixed(1)}</strong></div>
          <div class="calc-metric"><span>Рек. автомат</span><strong>${d.rec_cb_a} А</strong></div>
        </div>`;
        const duCls = d.du_pct <= 3 ? 'ok' : d.du_pct <= 5 ? 'warn' : 'err';
        $('#calcOut2').innerHTML = `<div class="calc-formula">${esc(d.formula_2)}</div><div class="calc-out">
          <div class="calc-metric"><span>Падение ΔU</span><strong>${d.du_v} В (${d.du_pct}%)</strong></div>
          <div class="calc-metric"><span>Потери в линии</span><strong>${d.line_loss_w} Вт</strong></div>
          <div class="calc-metric"><span>Под ≤ 3%</span><strong>${d.rec_s_3pct} мм²</strong></div>
          <div class="calc-metric"><span>Под ≤ 5%</span><strong>${d.rec_s_5pct} мм²</strong></div>
        </div><div class="calc-gauge"><div class="${duCls}" style="width:${Math.min(100, d.du_pct * 16).toFixed(1)}%"></div></div><div class="calc-verdict ${duCls}">${d.du_pct <= 3 ? 'Норма для освещения и ответственных линий (≤ 3%).' : d.du_pct <= 5 ? 'Допустимо для силовой сети (≤ 5%).' : 'Превышение 5% — увеличьте сечение.'}</div>`;
        $('#calcOut3').innerHTML = `<div class="calc-formula">Qк = P · (tg φ₁ − tg φ₂)  |  ΔP% = 1 − (cos φ₁ / cos φ₂)²</div><div class="calc-out">
          <div class="calc-metric"><span>Требуемая Qк</span><strong>${d.ukrm_kvar} квар</strong></div>
          <div class="calc-metric"><span>Ближ. УКРМ</span><strong>${d.ukrm_std_kvar} квар</strong></div>
          <div class="calc-metric"><span>Ток до → после</span><strong>${d.uk_i_before} → ${d.uk_i_after} А</strong></div>
          <div class="calc-metric"><span>Снижение потерь</span><strong>−${d.uk_loss_drop_pct}%</strong></div>
        </div><div class="calc-verdict ok">Ступени: ${esc(d.ukrm_steps)}</div>`;
        const thPct = Math.min(100, (k.p_loss / Math.max(1, d.nat_diss_w)) * 100);
        const thCls = d.airflow_m3h <= 0.1 ? 'ok' : d.airflow_m3h <= 250 ? 'warn' : 'err';
        $('#calcOut4').innerHTML = `<div class="calc-formula">Pотв = 5.5 · Ae · ΔT  |  V = 3.1 · (P − Pотв) / ΔT</div><div class="calc-out">
          <div class="calc-metric"><span>Площадь Ae</span><strong>${d.cabinet_area_m2} м²</strong></div>
          <div class="calc-metric"><span>Естеств. отвод</span><strong>${d.nat_diss_w} Вт</strong></div>
          <div class="calc-metric"><span>Вентиляция</span><strong>${d.airflow_m3h} м³/ч</strong></div>
        </div><div class="calc-gauge"><div class="${thCls}" style="width:${thPct.toFixed(1)}%"></div></div><div class="calc-verdict ${thCls}">${esc(d.thermal_advice)}</div>`;
        $('#calcOut5').innerHTML = `<div class="calc-formula">Iкз = U/(√3·√(RΣ²+XΣ²))  |  iу = √2·κ·Iкз (κ=${d.kappa})</div><div class="calc-out">
          <div class="calc-metric"><span>3Ф КЗ Iкз</span><strong>${d.ik_ka} кА</strong></div>
          <div class="calc-metric"><span>1Ф КЗ петля Iк1</span><strong>${d.ik1_ka} кА</strong></div>
          <div class="calc-metric"><span>Ударный ip</span><strong>${d.ip_peak_ka} кА</strong></div>
          <div class="calc-metric"><span>Мин. Icu</span><strong>${d.rec_icu_ka} кА</strong></div>
        </div>`;
        const fCls = d.pipe_fill_pct <= 40 && d.tray_fill_pct <= 40 ? 'ok' : 'warn';
        $('#calcOut6').innerHTML = `<div class="calc-formula">Σd² / dвн² ≤ 0.40  (dвн ≈ ${d.pipe_d_in_mm} мм)</div><div class="calc-out">
          <div class="calc-metric"><span>Труба ${k.d_pipe} мм</span><strong>${d.pipe_fill_pct}%</strong></div>
          <div class="calc-metric"><span>Рек. труба</span><strong>Ø ${d.rec_pipe_mm} мм</strong></div>
          <div class="calc-metric"><span>Лоток ${k.tray_w}×${k.tray_h}</span><strong>${d.tray_fill_pct}%</strong></div>
          <div class="calc-metric"><span>Рек. ширина</span><strong>${d.rec_tray_w_mm} мм</strong></div>
        </div><div class="calc-gauge"><div class="${fCls}" style="width:${Math.min(100, Math.max(d.pipe_fill_pct, d.tray_fill_pct) * 2).toFixed(1)}%"></div></div><div class="calc-verdict ${fCls}">${d.pipe_fill_pct <= 40 ? 'Заполнение трубы в норме (≤ 40%).' : 'Труба перегружена (> 40%) — увеличьте Ø.'}</div>`;
        $('#calcOut7').innerHTML = `<div class="calc-formula">R(T) = 100·(1 + A·T + B·T²)  |  Rmax = (U−Umin)/0.02 − Rш</div><div class="calc-out">
          <div class="calc-metric"><span>Шкала %</span><strong>${d.loop_pct}%</strong></div>
          <div class="calc-metric"><span>Значение</span><strong>${d.loop_eng_val}</strong></div>
          <div class="calc-metric"><span>U на шунте / Pt100</span><strong>${d.loop_u_shunt_v} В / ${d.pt100_ohm} Ω</strong></div>
          <div class="calc-metric"><span>Макс. R линии</span><strong>${d.loop_r_max_ohm} Ом</strong></div>
        </div>`;
        $('#calcOut8').innerHTML = `<div class="calc-formula">C = (Iдеж·tдеж + Iтрев·tтрев) · k (1.25)</div><div class="calc-out">
          <div class="calc-metric"><span>Расчётная ёмкость</span><strong>${d.bat_req_ah} А·ч</strong></div>
          <div class="calc-metric"><span>Станд. АКБ</span><strong>${d.bat_std_ah} А·ч</strong></div>
          <div class="calc-metric"><span>Кол-во 12В АКБ</span><strong>${d.bat_12v_qty} шт.</strong></div>
          <div class="calc-metric"><span>Схема</span><strong>${k.bat_v === 24 ? 'последов. 2×12В' : '1×12В'}</strong></div>
        </div>`;
        const p9Cls = d.psu_load_pct <= 75 ? 'ok' : d.psu_load_pct <= 88 ? 'warn' : 'err';
        $('#calcOut9').innerHTML = `<div class="calc-formula">Pтреб = Pнагр · (1 + запас%)  |  I = Pтреб / 24 В</div><div class="calc-out">
          <div class="calc-metric"><span>Нагрузка / с запасом</span><strong>${d.psu_load_w} / ${d.psu_req_w} Вт</strong></div>
          <div class="calc-metric"><span>Реком. БП =24 В</span><strong>${d.psu_std_w} Вт</strong></div>
          <div class="calc-metric"><span>Ток шины 24В</span><strong>${d.psu_i_a} А</strong></div>
          <div class="calc-metric"><span>Загрузка БП</span><strong>${d.psu_load_pct}%</strong></div>
        </div><div class="calc-gauge"><div class="${p9Cls}" style="width:${Math.min(100, d.psu_load_pct).toFixed(1)}%"></div></div>`;
        $('#calcOut10').innerHTML = `<div class="calc-formula">${esc(d.pe_rule)}</div><div class="calc-out">
          <div class="calc-metric"><span>Мин. сечение PE</span><strong>${d.pe_min_cs} мм²</strong></div>
          <div class="calc-metric"><span>Уставка Ir (L)</span><strong>${d.lsi_ir_a} А (${d.lsi_ir_ratio}·In)</strong></div>
          <div class="calc-metric"><span>Отсечка Isd (S)</span><strong>${d.lsi_isd_a} А</strong></div>
          <div class="calc-metric"><span>Мгновен. Ii (I)</span><strong>${d.lsi_ii_a} А</strong></div>
        </div>`;
        if ($('#calcOut11')) $('#calcOut11').innerHTML = `<div class="calc-formula">Ph = (5.5 · Ae · ΔT − Pпот) · kветр (Ae=${d.cabinet_area_m2} м²)</div><div class="calc-out">
          <div class="calc-metric"><span>Треб. мощность</span><strong>${d.ht_req_w} Вт</strong></div>
          <div class="calc-metric"><span>Рек. нагреватель</span><strong>${d.ht_std_w} Вт</strong></div>
        </div><div class="calc-verdict ${d.ht_req_w < 1 ? 'ok' : 'warn'}">${esc(d.ht_advice)}</div>`;
        const stCls = d.st_du_start_pct <= 5 ? 'ok' : d.st_du_start_pct <= 8 ? 'warn' : 'err';
        if ($('#calcOut12')) $('#calcOut12').innerHTML = `<div class="calc-formula">Iпуск = kп · Iн  |  ΔUпуск% ≈ (Sпуск / Sтп) · 4.5%</div><div class="calc-out">
          <div class="calc-metric"><span>Номинальный Iн</span><strong>${d.st_in_a} А</strong></div>
          <div class="calc-metric"><span>Пусковой Iпуск</span><strong>${d.st_istart_a} А</strong></div>
          <div class="calc-metric"><span>Просадка ΔUпуск</span><strong>${d.st_du_start_pct}%</strong></div>
        </div><div class="calc-verdict ${stCls}">${esc(d.st_method)}</div>`;
        if ($('#calcOut13') && d.tx_std_kva != null) {
          const txCls = d.tx_load_pct <= 80 ? 'ok' : d.tx_load_pct <= 95 ? 'warn' : 'err';
          $('#calcOut13').innerHTML = `<div class="calc-formula">Sрасч = P / (cos φ · Кз · N)  |  Iн = S / (√3 · U)</div><div class="calc-out">
            <div class="calc-metric"><span>Расчётн. / Станд. ТМГ</span><strong>${d.tx_s_calc_kva} → ${k.tx_n_units > 1 ? `${k.tx_n_units}×` : ''}${d.tx_std_kva} кВА</strong></div>
            <div class="calc-metric"><span>Загрузка Кз</span><strong>${d.tx_load_pct}%</strong></div>
            <div class="calc-metric"><span>Ток 0.4 / 10 кВ</span><strong>${d.tx_i_lv_a} / ${d.tx_i_hv_a} А</strong></div>
            <div class="calc-metric"><span>ТТ учёта / ΔP</span><strong>${esc(d.tx_ct_ratio)} · ${d.tx_loss_kw} кВт</strong></div>
          </div><div class="calc-gauge"><div class="${txCls}" style="width:${Math.min(100, d.tx_load_pct).toFixed(1)}%"></div></div><div class="calc-verdict ${txCls}">${esc(d.tx_advice)}</div>`;
        }
        if ($('#calcOut14') && d.gl_gland_size) {
          $('#calcOut14').innerHTML = `<div class="calc-formula">Сальник IP68 по Øнар  |  Наконечник и ТУТ (КВТ)</div><div class="calc-out">
            <div class="calc-metric"><span>Кабельный ввод</span><strong>${esc(d.gl_gland_size)}</strong></div>
            <div class="calc-metric"><span>Сверление корпуса</span><strong>Ø ${d.gl_drill_mm} мм</strong></div>
            <div class="calc-metric"><span>Наконечник КВТ</span><strong>${esc(d.gl_lug_code)}</strong></div>
            <div class="calc-metric"><span>Термоусадка</span><strong>${esc(d.gl_heatshrink)}</strong></div>
          </div>`;
        }
        return;
      }

      const box = $('#wizResults');
      if (!box) return;
      LAST_KITS.clear();

      if (id === 'signals') {
        const data = await post('/api/wiz/signals', state.sig);
        const s = state.sig, tgt = data.target;
        ['di', 'do', 'ai', 'ait', 'ao', 'fdi'].forEach(k => {
          const el = document.querySelector(`[data-sig-tgt="${k}"]`);
          if (el) el.innerHTML = s[k] > 0 ? (s.res > 0 ? `с зап.: <b>${tgt[k]}</b>` : `цель: <b>${tgt[k]}</b>`) : '';
        });
        const allKits = data.kits || [];
        const g = s.group || 'all';
        const kits = allKits.filter(k => g === 'all' ? true : g === 'priced' ? k.unpriced === 0 : g === 'import' ? k.id === 'siemens' : g === 'asu' ? ['regul', 'abak2', 'abak3', 'owen', 'siemens'].includes(k.id) : (k.grp === 'hvac' || k.id === 'owen'));
        const matrix = `<section class="panel">
          <div class="panel-head"><h2>Сводное сравнение платформ</h2>
            <div class="chips">${[['all', `Все (${allKits.length})`], ['priced', 'С ценой'], ['asu', 'АСУ ТП / ПАЗ'], ['import', 'Импорт'], ['hvac', 'ОВиК']].map(([gid, gl]) => `<button type="button" class="chip${g === gid ? ' on' : ''}" data-siggrp="${gid}">${gl}</button>`).join('')}</div>
          </div>
          <div class="sig-matrix-wrap"><table class="sig-matrix">
            <thead><tr><th>Платформа</th><th class="num">Шт.</th><th>Покрытие каналов</th><th class="num">Факт. запас</th><th class="num">Стоимость с НДС</th></tr></thead>
            <tbody>${kits.map(k => {
              let ks = 0, ku = 0;
              (k.bom || []).forEach(r => { const ep = effPrice(r.b, r.s, r.p); if (ep.p != null) ks += ep.p * r.q; else ku += 1; });
              return `<tr><td style="white-space:nowrap">${brandBadge(k.brand)} <strong>${esc(k.title)}</strong></td>
                <td class="num mono">${k.modules}</td>
                <td><div class="cov-strip">${covPillsHtml(k.prov, tgt)}</div></td>
                <td class="num mono">+${sparePct(k.prov, tgt)}%</td>
                <td class="num mono">${ku && ks === 0 ? '<span class="muted">по запросу</span>' : `<strong>${rub(ks)}</strong>`}</td></tr>`;
            }).join('')}</tbody>
          </table></div>
        </section>`;
        box.innerHTML = matrix + renderKitCards(kits, tgt);
      } else if (id === 'owen_plc') {
        const data = await post('/api/wiz/owen_plc', state.owen_plc);
        box.innerHTML = `<div class="small muted" style="margin-bottom:8px">Подобрано моделей: <b>${data.kits.length}</b> (${(data.took_us / 1000).toFixed(2)} мс)</div>` + renderKitCards(data.kits);
      } else if (id === 'drive') {
        const data = await post('/api/wiz/drive', state.drive);
        box.innerHTML = kpiHtml([['Ток двигателя', `${data.in_motor} А`, state.drive.phs], ['Целевая мощность', `${data.kw_target} кВт`, state.drive.duty === 'heavy' ? 'тяжёлый режим' : 'нормальный'], ['Мин. автомат', `${data.cb_min_a} А`, '1.25×In'], ['Вариантов', data.kits.length, 'брендов']]) + renderKitCards(data.kits);
      } else if (id === 'board') {
        const data = await post('/api/wiz/board', state.board);
        box.innerHTML = kpiHtml([['Базовых модулей', data.mod_base, 'DIN 18 мм'], ['С запасом', data.mod_total, `${state.board.spare}%`], ['Рядов по 12 мод.', data.rows, 'рекоменд.'], ['Сборок', data.kits.length, 'брендов']]) + renderKitCards(data.kits);
      } else if (id === 'cable') {
        const data = await post('/api/wiz/cable', state.cable);
        box.innerHTML = kpiHtml([['Марка', data.mark, ''], ['Ток / с попр.', `${data.current_a} / ${data.i_adj_a} А`, 'ПУЭ-7'], ['Сечение', `${data.s_rec} мм²`, `нагрев ${data.s_heat} / ΔU ${data.s_du}`], ['ΔU факт.', `${data.du_pct}%`, data.du_pct <= state.cable.du_max ? 'норма' : 'превышение']]) + renderKitCards([data.kit]);
      } else if (id === 'busbar') {
        const data = await post('/api/wiz/busbar', state.busbar);
        const rows = (data.options || []).map(o => `<tr>
          <td><strong>${esc(o.mat)}</strong></td><td class="mono">${esc(o.size)}</td>
          <td class="num mono">${o.area_mm2} мм²</td><td class="num mono">${o.i_max} А</td>
          <td class="num mono">${o.mass_kg} кг</td><td class="num mono">${o.losses_w} Вт</td>
          <td>${o.therm_ok ? '<span class="tag ok">Iкз OK</span>' : `<span class="tag err">нужно ≥${o.s_therm_min} мм²</span>`}</td>
        </tr>`).join('');
        box.innerHTML = `<section class="tbl-panel" style="margin-bottom:16px">
          <div class="tbl-toolbar"><strong>Сравнение шин Cu / Al</strong><span class="small muted">Мин. S для Iкз=${state.busbar.ik_ka} кА (1 с): Cu ${data.s_therm_cu_mm2} мм² · Al ${data.s_therm_al_mm2} мм²</span></div>
          <div class="tbl-wrap"><table class="data"><thead><tr><th>Материал</th><th>Сечение</th><th class="num">Площадь</th><th class="num">Iдоп</th><th class="num">Масса</th><th class="num">Потери</th><th>Термост.</th></tr></thead><tbody>${rows}</tbody></table></div>
        </section>` + renderKitCards([data.kit]);
      } else if (id === 'cabinet') {
        const data = await post('/api/wiz/cabinet', state.cabinet);
        box.innerHTML = kpiHtml([['Расчётных мод.', data.est_mods, `с запасом ${state.cabinet.spare}%`], ['Реком. размер', `${data.rec_h}×${data.rec_w}×${data.rec_d}`, 'В×Ш×Г, мм'], ['Найдено шкафов', data.kits.length, state.cabinet.tol === 'fit' ? 'оптимальные' : 'все ≥'], ['Время Rust', `${(data.took_us / 1000).toFixed(2)} мс`, '']]) + renderKitCards(data.kits);
      } else if (id === 'meter') {
        const data = await post('/api/wiz/meter', state.meter);
        box.innerHTML = renderKitCards(data.kits);
      } else if (id === 'eui') {
        const data = await post('/api/wiz/eui', state.eui);
        const kpis = state.eui.tab === 'led' ? kpiHtml([['Мощность ленты', `${data.p_led} Вт`, `${state.eui.led_v} В`], ['С запасом', `${data.p_req} Вт`, `${state.eui.led_res}%`], ['Ток нагрузки', `${data.i_load} А`, 'DC'], ['Кабель (5 м)', `2×${data.cable_mm2} мм²`, 'ΔU ≤ 5%']]) : '';
        box.innerHTML = kpis + renderKitCards(data.kits);
      } else if (id === 'sec') {
        const data = await post('/api/wiz/sec', state.sec);
        box.innerHTML = kpiHtml([['Питание', `${data.pwr_v} В`, 'DC'], ['Ёмкость АКБ', `≥ ${data.akb_ah} А·ч`, 'СП 484 (24ч+1ч)'], ['Кабель КПС FRLS', `~${data.cable_m} м`, 'оценка'], ['Комплектов', data.kits.length, '']]) + renderKitCards(data.kits);
      } else if (id === 'net') {
        const data = await post('/api/wiz/net', state.net);
        box.innerHTML = renderKitCards(data.kits);
      } else if (id === 'analogs') {
        if (state.analogs.tab === 'guide') {
          const g = await api('/api/analogs/guide', { signal });
          box.innerHTML = `<div class="guide-grid">${(g.guide || []).map(c => `<article class="guide-card">
            <span class="tag info">${esc(c.type)}</span>
            <strong>${esc(c.western)}</strong>
            <div class="g-reps">${c.replacements.map(r => `<span class="chip" style="height:24px;font-size:11.5px;pointer-events:none">${esc(r)}</span>`).join('')}</div>
            <p class="small muted" style="margin:0">${esc(c.note)}</p>
            <div style="margin-top:auto">
              ${c.view ? `<button type="button" class="btn sm primary" data-view="${esc(c.view)}">Открыть мастер</button>` : `<button type="button" class="btn sm primary" data-gjump="${esc(c.cat || '')}|${esc(c.q || '')}">Найти в каталоге</button>`}
            </div>
          </article>`).join('')}</div>`;
        } else if (state.analogs.tab === 'variants') {
          if (!spec.length) {
            box.innerHTML = '<div class="panel empty-row">Спецификация пуста — добавьте позиции (например ABB, Phoenix Contact, Rittal, Finder), чтобы сравнить 6 коммерческих вариантов КП.</div>';
            return;
          }
          const data = await post('/api/bom/compare_variants', { rows: flattenSpecForExport(), mult: specMult });
          const vars = data.variants || [];
          const maxTot = Math.max(1, ...vars.map(v => v.total || 0));
          const pricedVars = vars.filter(v => v.total > 0 && v.id !== 'source');
          const minTot = pricedVars.length ? Math.min(...pricedVars.map(v => v.total)) : -1;
          const bestVar = pricedVars.find(v => Math.abs(v.total - minTot) < 1);
          const bestSave = bestVar && data.base_total > 0 ? Math.round(data.base_total - bestVar.total) : 0;
          box.innerHTML = kpiHtml([
            ['Исходная спецификация', rub(data.base_total), `${spec.length} поз. · коэф. ${specMult}`],
            ['Лучший вариант КП', bestVar ? rub(bestVar.total) : '—', bestVar ? bestVar.title : ''],
            ['Макс. экономия', bestSave > 0 ? `−${rub(bestSave)}` : (bestSave < 0 ? `+${rub(-bestSave)}` : '0 ₽'), bestVar ? `${bestVar.delta_pct > 0 ? '+' : ''}${bestVar.delta_pct}%` : ''],
            ['Сравнено тиров', vars.length, `${(data.took_us / 1000).toFixed(2)} мс на Rust`],
          ]) + `<div class="variant-grid">${vars.map(v => {
            const isBest = bestVar && v.id === bestVar.id && v.total < data.base_total;
            const barW = Math.max(4, Math.min(100, (v.total / maxTot) * 100)).toFixed(1);
            const dTag = v.id === 'source'
              ? '<span class="tag info">Исходная</span>'
              : (v.delta_rub < -1
                ? `<span class="tag ok">${nf.format(Math.round(v.delta_rub))} ₽ (${v.delta_pct}%)</span>`
                : (v.delta_rub > 1 ? `<span class="tag warn">+${nf.format(Math.round(v.delta_rub))} ₽ (+${v.delta_pct}%)</span>` : '<span class="tag info">без изм.</span>'));
            return `<article class="variant-card${isBest ? ' best' : ''}">
              <div class="row-gap" style="justify-content:space-between;align-items:flex-start">
                <strong style="font-size:14.5px">${esc(v.title)}</strong>
                ${isBest ? '<span class="tag ok">★ Выгоднее</span>' : dTag}
              </div>
              <div class="row-gap" style="justify-content:space-between;align-items:baseline">
                <strong class="mono" style="font-size:19px">${rub(v.total)}</strong>
                ${isBest ? dTag : ''}
              </div>
              <div class="variant-bar"><div style="width:${barW}%"></div></div>
              <div class="small muted">${esc(v.desc)}</div>
              <div class="row-gap small muted" style="justify-content:space-between;margin-top:auto;padding-top:6px;border-top:1px solid var(--line-2)">
                <span>Заменено: <b>${v.replaced_count}/${v.total_rows}</b>${v.unpriced_count ? ` · б/ц: ${v.unpriced_count}` : ''}</span>
                ${v.target_brand ? `<button type="button" class="btn sm primary" data-applyvar="${esc(v.target_brand)}">Применить →</button>` : '<span class="small muted">текущая</span>'}
              </div>
            </article>`;
          }).join('')}</div>`;
        } else {
          if (!spec.length) {
            box.innerHTML = '<div class="panel empty-row">Спецификация пуста — добавьте позиции, чтобы подобрать выгодные аналоги, либо откройте «Шпаргалка замены».</div>';
            return;
          }
          const flatSrc = flattenSpecForExport();
          const data = await post('/api/bom/migrate', { rows: flatSrc, target_brand: state.analogs.target_brand, only_priced: state.analogs.only_priced });
          LAST_MIGRATE = data;
          const diff = data.new_total - data.old_total;
          const diffPct = data.old_total > 0 ? Math.round((diff / data.old_total) * 100) : 0;
          box.innerHTML = kpiHtml([
            ['Исходная сумма', rub(data.old_total), `${spec.length} поз.`],
            ['После замены', rub(data.new_total), `найдено замен: ${data.replaced_count}`],
            ['Экономия / Δ', `${diff > 0 ? '+' : ''}${rub(diff)}`, `${diffPct > 0 ? '+' : ''}${diffPct}%`],
            ['Время Rust', `${(data.took_us / 1000).toFixed(2)} мс`, ''],
          ]) + `<section class="tbl-panel">
            <div class="tbl-toolbar"><strong>План замены позиций</strong>
              <button type="button" class="btn sm primary" id="applyMigBtn">Заменить выбранные в спецификации</button>
            </div>
            <div class="tbl-wrap"><table class="data"><thead><tr><th></th><th>Исходная позиция</th><th>Предлагаемый аналог</th><th class="num">Совп.</th><th class="num">Δ цены</th></tr></thead><tbody>
              ${data.rows.map((r, i) => {
                const srcUrlHtml = siteLinkHtml({ b: r.src_b, s: r.src_s, u: flatSrc[i]?.u || '' }, { compact: true });
                if (!r.alts.length) return `<tr><td></td><td><div class="row-gap" style="gap:4px">${brandBadge(r.src_b)}<span class="mono small">${esc(r.src_s)}</span>${srcUrlHtml}</div><div class="t-sub">${esc(r.src_n)}</div></td><td colspan="3" class="small muted">Точный аналог не найден</td></tr>`;
                const b = r.best;
                return `<tr><td><input type="checkbox" data-migchk="${i}" checked></td>
                  <td><div class="row-gap" style="gap:4px">${brandBadge(r.src_b)}<button type="button" class="sku-btn" style="font-size:11px;padding:1px 4px" data-copy="${esc(r.src_s)}">${esc(r.src_s)}</button>${srcUrlHtml}</div><div class="t-sub">${esc(r.src_n.slice(0, 48))} · ${r.qty} шт. (${rub(r.src_p)})</div></td>
                  <td><div class="row-gap" style="gap:5px;flex-wrap:nowrap"><select data-migsel="${i}" style="max-width:310px;height:28px;font-size:12px">${r.alts.map((a, j) => `<option value="${j}">${esc(BRAND_MAP[a.item.b]?.name || a.item.b)} · ${esc(a.item.s)} — ${rub(a.item.p)} (${a.score}%)</option>`).join('')}</select><span data-migurl="${i}">${siteLinkHtml(b.item, { compact: true })}</span></div>
                    <div class="t-sub">${esc((b.matched || []).join(' · '))}${b.diffs?.length ? ` · ⚠ ${esc(b.diffs.join(', '))}` : ''}</div></td>
                  <td class="num"><span class="analog-score${b.score < 70 ? ' mid' : ''}">${b.score}%</span></td>
                  <td class="num mono small">${b.price_delta_pct != null ? `${b.price_delta_pct > 0 ? '+' : ''}${b.price_delta_pct}%` : '—'}</td></tr>`;
              }).join('')}
            </tbody></table></div>
          </section>`;
        }
      } else if (id === 'terminals') {
        const data = await post('/api/wiz/terminals', state.terminals);
        box.innerHTML = kpiHtml([
          ['Клеммных блоков', data.total_blocks, `DIN-реек TH35: ${data.rails_needed}`],
          ['Длина ряда', `${data.total_width_mm} мм`, 'с крышками и стопорами'],
          ['Крышек / Стопоров', `${data.end_plates} / ${data.end_stops}`, 'обязательная обвязка'],
          ['Перемычек / Предохр.', `${data.jumpers_10 + data.jumpers_2} / ${data.fuses_5x20}`, '5×20 и шины =24В'],
        ]) + `<div class="layout-svg-wrap">${data.svg}</div>` + renderKitCards(data.kits);
      } else if (id === 'tkp') {
        if (box) box.innerHTML = '';
        await loadTkpView();
      } else if (id === 'sld') {
        const data = await post('/api/wiz/sld', Object.assign({ rows: flattenSpecForExport() }, state.sld));
        LAST_SLD_SVG = data.svg || '';
        const imbCls = data.imbalance_pct <= 15 ? 'ok' : data.imbalance_pct <= 25 ? 'warn' : 'err';
        const phBar = data.supply === '3P400' ? `<div class="sld-phase-bar">
          <div class="sld-ph-pill"><span>Фаза L1</span><strong class="mono">${data.phase_l1_kw} кВт</strong></div>
          <div class="sld-ph-pill"><span>Фаза L2</span><strong class="mono">${data.phase_l2_kw} кВт</strong></div>
          <div class="sld-ph-pill"><span>Фаза L3 <span class="tag ${imbCls}" style="margin-left:4px">перекос ${data.imbalance_pct}%</span></span><strong class="mono">${data.phase_l3_kw} кВт</strong></div>
        </div>` : '';
        const tbl = `<section class="tbl-panel" style="margin-top:14px">
          <div class="tbl-toolbar"><strong>Таблица нагрузок и фидеров (${data.feeders.length})</strong><span class="small muted">${data.is_demo ? 'Демо-пример (добавьте позиции в спецификацию для автопостроения)' : 'Построено по текущей спецификации'}</span></div>
          <div class="tbl-wrap"><table class="data"><thead><tr><th>Тег</th><th>Группа / Назначение</th><th>Аппарат</th><th>Фаза</th><th class="num">Pу, кВт</th><th class="num">Iр, А</th><th>Кабель (рек.)</th></tr></thead><tbody>
            ${data.feeders.map(f => `<tr>
              <td class="mono"><strong>${esc(f.tag)}</strong></td>
              <td>${esc(f.role)}</td>
              <td class="small">${esc(f.brand)} <span class="mono">${esc(f.sku)}</span> · ${f.poles}P ${esc(f.curve)}${f.cur_a}А${f.leak_ma ? ` ${f.leak_ma}мА` : ''}</td>
              <td class="mono">${esc(f.phase)}</td>
              <td class="num mono">${f.kw}</td>
              <td class="num mono">${f.ir_a}</td>
              <td class="small mono">${esc(f.cable)}</td>
            </tr>`).join('')}
          </tbody></table></div>
        </section>`;
        box.innerHTML = kpiHtml([
          ['Установл. / Расч. P', `${data.p_inst_kw} / ${data.p_calc_kw} кВт`, `Кс=${data.ks} · cos φ=${data.cos_phi}`],
          ['Расчётный ток Iр', `${data.i_calc_a} А`, data.supply === '3P400' ? '3Ф 400 В' : '1Ф 230 В'],
          ['Вводной аппарат', `${data.incomer.tag}: ${data.incomer.poles}P ${data.incomer.cur_a} А`, data.incomer_cable],
          ['Фидеров / перекос', `${data.feeders.length} гр.`, `перекос фаз ${data.imbalance_pct}%`],
        ]) + phBar + `<div class="layout-svg-wrap">${data.svg}</div>` + tbl;
      } else if (id === 'avr') {
        const data = await post('/api/wiz/avr', state.avr);
        LAST_AVR_SVG = data.svg || '';
        const noteCls = data.neutral_warn ? 'warn' : 'ok';
        const busParts = String(data.incomer_bus || '').split(' / ');
        box.innerHTML = kpiHtml([
          ['Макс. мощность', `${data.p_max_kw} кВт`, `3Ф ~400 В · ${data.current_a} А`],
          ['Переключение', data.switch_time_ms >= 1000 ? `${(data.switch_time_ms / 1000).toFixed(1)} с` : `${data.switch_time_ms} мс`, data.arch_label],
          ['Полюса / схема', data.poles, data.scheme === '2to2' ? '2 из 3 (секц.)' : data.scheme === 'grid_gen' ? 'Сеть + ДГУ' : '2 ввода → 1'],
          ['Ввод / шины', busParts[0] || '—', busParts[1] || 'рекомендация'],
        ]) + `<div class="flag-box ${noteCls}" style="margin-bottom:12px">${esc(data.neutral_note)}</div>
          <div class="layout-svg-wrap" style="margin-bottom:14px">${data.svg}</div>` + renderKitCards(data.kits);
      } else if (id === 'selectivity') {
        const data = await post('/api/wiz/selectivity', state.selectivity);
        LAST_SEL_SVG = data.svg || '';
        const vCls = data.verdict === 'full' ? 'ok' : data.verdict === 'partial' ? 'warn' : 'err';
        const isTxt = data.selectivity_limit_a >= 1000 ? `${(data.selectivity_limit_a / 1000).toFixed(2)} кА` : `${data.selectivity_limit_a} А`;
        box.innerHTML = kpiHtml([
          ['Вердикт', data.verdict === 'full' ? 'Полная' : data.verdict === 'partial' ? 'Частичная' : 'Нет', data.verdict_title],
          ['Предел Is', isTxt, `QF1 ЭМР ≥ ${Math.round(data.up_mag_lo_a)} А`],
          ['Кабель I²t (Iк3)', data.cable_thermal_ok ? 'Стойкий OK' : 'Перегрев !', `tдоп = ${data.cable_t_at_ik3_s} с (k=${data.cable_k})`],
          ['Петля Iк1 (ПУЭ)', data.ik1_trip_ok ? '≤ 0.4 с OK' : '> 0.4 с !', `QF2 ЭМР ≤ ${Math.round(data.dn_mag_hi_a)} А`],
        ]) + `<div class="flag-box ${vCls}" style="margin-bottom:8px"><strong>${esc(data.verdict_title)}:</strong> ${esc(data.verdict_detail)}</div>
          <div class="flag-box ${data.ik1_trip_ok ? 'ok' : 'err'}" style="margin-bottom:12px">${esc(data.ik1_note)}</div>
          <div class="layout-svg-wrap" style="margin-bottom:14px">${data.svg}</div>` + renderKitCards([data.kit]);
      } else if (id === 'wiring') {
        const data = await post('/api/wiz/wiring', Object.assign({ rows: flattenSpecForExport() }, state.wiring));
        LAST_LABELS_SVG = data.labels_svg || '';
        const kpis = kpiHtml([
          ['Соединений Э4', data.wires.length, data.is_demo ? 'демо-пример' : 'по спецификации'],
          ['Провода ПуГВ', `${data.total_wire_m} м`, 'с запасом +25%'],
          ['Наконечников', `${data.total_ferrules} шт.`, 'НШВИ / ТМЛ / НКИ'],
          ['Контроль ПСИ', `${data.psi_checks.length} пункт.`, 'ГОСТ IEC 61439-1'],
        ]);
        let tabHtml = '';
        if (state.wiring.tab === 'labels') {
          tabHtml = `<div class="layout-svg-wrap" style="margin-bottom:14px">${data.labels_svg}</div>`;
        } else if (state.wiring.tab === 'psi') {
          tabHtml = `<section class="tbl-panel" style="margin-bottom:14px">
            <div class="tbl-toolbar"><strong>Паспорт изделия «${esc(data.title)}» и Протокол ПСИ (ГОСТ IEC 61439-1)</strong>
              <button type="button" class="btn sm primary" id="dlPassportDocxBtn2">Скачать .DOCX для подписи ОТК</button>
            </div>
            <div class="tbl-wrap"><table class="data"><thead><tr><th>Код</th><th>Вид испытания / проверки</th><th>Норматив</th><th>Критерий приёмки</th></tr></thead><tbody>
              ${data.psi_checks.map(p => `<tr><td class="mono"><strong>${esc(p.code)}</strong></td><td>${esc(p.check)}</td><td class="small muted">${esc(p.norm)}</td><td class="small">${esc(p.criterion)}</td></tr>`).join('')}
            </tbody></table></div>
          </section>`;
        } else {
          tabHtml = `<section class="tbl-panel" style="margin-bottom:14px">
            <div class="tbl-toolbar"><strong>Таблица внутренних соединений шкафа Э4 (${data.wires.length} проводов)</strong><span class="small muted">Цвета по ГОСТ Р 50462-2009 / ПУЭ-7</span></div>
            <div class="tbl-wrap"><table class="data"><thead><tr><th>Марка</th><th>Откуда (клемма)</th><th>Куда (клемма)</th><th>Провод</th><th>Цвет ГОСТ</th><th>Наконечник</th><th class="num">L, м</th></tr></thead><tbody>
              ${data.wires.map(w => `<tr>
                <td class="mono"><strong>${esc(w.wire_tag)}</strong></td>
                <td class="small mono">${esc(w.from_pt)}</td>
                <td class="small mono">${esc(w.to_pt)}</td>
                <td class="small mono">${esc(w.wire_type)}</td>
                <td class="small"><span class="dot" style="background:${w.color_hex};margin-right:5px"></span>${esc(w.color)}</td>
                <td class="small muted">${esc(w.ferrule)}</td>
                <td class="num mono">${w.len_m}</td>
              </tr>`).join('')}
            </tbody></table></div>
          </section>
          <section class="tbl-panel" style="margin-bottom:14px">
            <div class="tbl-toolbar"><strong>Сводная ведомость монтажного провода ПуГВ</strong><span class="small muted">С запасом +25% на раскладку в коробах</span></div>
            <div class="tbl-wrap"><table class="data"><thead><tr><th>Марка провода</th><th>Цвет ГОСТ</th><th class="num">Проводов</th><th class="num">Итого, м</th></tr></thead><tbody>
              ${data.summary.map(s => `<tr><td class="mono"><strong>${esc(s.wire_desc)}</strong></td><td>${esc(s.color)}</td><td class="num mono">${s.wires_count}</td><td class="num mono"><strong>${s.total_m} м</strong></td></tr>`).join('')}
            </tbody></table></div>
          </section>`;
        }
        box.innerHTML = kpis + tabHtml + renderKitCards([data.kit]);
      } else if (id === 'lighting') {
        const data = await post('/api/wiz/lighting', state.lighting);
        LAST_LIGHT_SVG = data.svg || '';
        box.innerHTML = kpiHtml([
          ['Светильников', `${data.total_fixtures} шт.`, `сетка ${data.rows} × ${data.cols}`],
          ['Освещённость E', `${data.actual_lux} лк`, `индекс i=${data.room_index} · η=${data.util_factor}`],
          ['Мощность', `${data.total_power_w} Вт`, `${data.specific_w_m2} Вт/м² · S=${data.area_m2} м²`],
          ['Групп 1P C10', `${data.rec_cb_groups} гр.`, 'до 1.5 кВт / группу'],
        ]) + `<div class="layout-svg-wrap" style="margin-bottom:14px">${data.svg}</div>` + renderKitCards(data.kits);
      } else if (id === 'grounding') {
        const data = await post('/api/wiz/grounding', state.grounding);
        LAST_GND_SVG = data.svg || '';
        const lpsSub = state.grounding.add_lps ? `зона rx=${data.lps_rx_m} м (h₀=${data.lps_h0_m} м)` : `ηв=${data.eta_v} · kс=${data.kc_v}`;
        box.innerHTML = kpiHtml([
          ['Сопротивление RΣ', `${data.r_total} Ом`, data.pass ? `норма ≤ ${data.target_r} Ом OK` : `норма ≤ ${data.target_r} Ом !`],
          ['Вертик. / Полоса', `${data.r_vert_total} / ${data.r_horiz_total || '—'} Ом`, `R₁ штыря = ${data.r_single_v} Ом`],
          ['Штыри ZANDZ 1.5м', `${data.rod_sections_15m} секц.`, `всего ${data.total_rod_m} м · полоса ${data.strip_len_m} м`],
          [state.grounding.add_lps ? 'Молниезащита' : 'Использование', state.grounding.add_lps ? `rx = ${data.lps_rx_m} м` : `ηв = ${data.eta_v}`, lpsSub],
        ]) + `<div class="flag-box ${data.pass ? 'ok' : 'err'}" style="margin-bottom:12px">${esc(data.verdict)}</div>
          <div class="layout-svg-wrap" style="margin-bottom:14px">${data.svg}</div>` + renderKitCards(data.kits);
      } else if (id === 'heating') {
        const data = await post('/api/wiz/heating', state.heating);
        LAST_HEAT_SVG = data.svg || '';
        box.innerHTML = kpiHtml([
          ['Теплопотери q', `${data.q_loss_w_m} Вт/м`, `всего ${data.total_loss_w} Вт (λ=${data.lambda_w_mk})`],
          ['Греющий кабель', `${data.cable_len_m} м`, `${data.cable_w_m} Вт/м · ${data.runs_parallel} нит.`],
          ['Мощность / Ток', `${data.installed_power_w} Вт`, `Iраб=${data.i_oper_a} А · Iпуск=${data.i_start_a} А`],
          ['Защита линий', `${data.circuits_count}× C${data.rec_mcb_a}`, '+ УЗО 30 мА (тип A)'],
        ]) + `<div class="flag-box ok" style="margin-bottom:12px">${esc(data.note)}</div>
          <div class="layout-svg-wrap" style="margin-bottom:14px">${data.svg}</div>` + renderKitCards(data.kits);
      } else if (id === 'cablesched') {
        const data = await post('/api/wiz/cablesched', Object.assign({ rows: flattenSpecForExport() }, state.cablesched));
        const duStatus = data.du_warnings > 0 ? `⚠ ${data.du_warnings} прев.` : 'Норма ≤ 5%';
        const lineRows = (data.lines || []).map(ln => `<tr>
          <td class="mono"><strong>${esc(ln.mark_id)}</strong></td>
          <td class="small">${esc(ln.from)} → <strong>${esc(ln.to)}</strong></td>
          <td class="mono small">${esc(ln.cable_mark)}</td>
          <td class="num"><input type="number" class="cs-len-in" min="1" max="500" step="1" data-cslen="${esc(ln.mark_id)}" value="${ln.length_m}" aria-label="Длина ${esc(ln.mark_id)}"></td>
          <td class="num mono small">${ln.i_a > 0 ? `${ln.i_a} А` : '—'}</td>
          <td class="num">${ln.i_a > 0 ? `<span class="tag ${ln.du_ok ? 'ok' : 'err'}">${ln.du_pct}%</span>` : '<span class="small muted">сигн.</span>'}</td>
          <td class="mono small">${esc(ln.wire_tags)}</td>
          <td class="small muted">${esc(ln.lugs)} · ${esc(ln.conduit)}</td>
        </tr>`).join('');
        const sumRows = (data.summary || []).map(s => `<tr>
          <td class="mono"><strong>${esc(s.cable_mark)}</strong></td>
          <td class="num mono">${s.lines_count}</td>
          <td class="num mono">${s.net_m} м</td>
          <td class="num mono"><strong>${s.total_with_reserve_m} м</strong></td>
        </tr>`).join('');
        box.innerHTML = kpiHtml([
          ['Кабельных линий', data.lines.length, data.is_demo ? 'демо-пример' : 'по спецификации'],
          ['Длина по трассам', `${data.total_m} м`, 'нетто'],
          ['С запасом', `${data.total_with_reserve_m} м`, `+${state.cablesched.reserve_pct}% на разделку`],
          ['Контроль ΔU', duStatus, 'ГОСТ Р 50571.5.52'],
        ]) + `<section class="tbl-panel" style="margin-bottom:14px">
          <div class="tbl-toolbar"><strong>Кабельный журнал (${data.lines.length} линий)</strong><span class="small muted">Измените длину любой трассы — ΔU и сводная ведомость пересчитаются мгновенно</span></div>
          <div class="tbl-wrap"><table class="data"><thead><tr><th>Марка</th><th>Трасса (Откуда → Куда)</th><th>Кабель</th><th class="num">L, м</th><th class="num">Iр</th><th class="num">ΔU</th><th>Маркировка жил</th><th>Наконечники и труба</th></tr></thead><tbody>${lineRows}</tbody></table></div>
        </section>
        <section class="tbl-panel" style="margin-bottom:14px">
          <div class="tbl-toolbar"><strong>Сводная ведомость кабельной продукции</strong><span class="small muted">С учётом запаса +${state.cablesched.reserve_pct}%</span></div>
          <div class="tbl-wrap"><table class="data"><thead><tr><th>Марка и сечение кабеля</th><th class="num">Линий</th><th class="num">По трассам</th><th class="num">Итого с запасом</th></tr></thead><tbody>${sumRows}</tbody></table></div>
        </section>` + renderKitCards([data.kit]);
      } else if (id === 'ups') {
        const data = await post('/api/wiz/ups', state.ups);
        LAST_UPS_SVG = data.svg || '';
        const isStab = data.mode === 'stab';
        const kpis = kpiHtml([
          [isStab ? 'Стабилизатор' : 'Номинал ИБП', `${data.units_qty > 1 ? `${data.units_qty}× ` : ''}${data.rec_kva} кВА`, `расч. ${data.s_calc_kva} кВА · загр. ${data.load_pct}%`],
          ['Входной ток / АВ', `${data.i_in_a} А / C${data.rec_cb_a}`, `пик ${data.s_peak_kva} кВА · ${data.phases}`],
          isStab
            ? ['КПД / Потери', `${data.eta_pct}%`, `тепловыделение ${data.heat_loss_w} Вт`]
            : [`АКБ (шина ${data.dc_bus_v} В)`, `${data.bat_total_qty}× 12В ${data.bat_std_ah} А·ч`, `${data.bat_strings} стрингов × ${data.bat_per_string} шт. (треб. ${data.bat_req_ah} А·ч)`],
          isStab
            ? ['Тип / Переключ.', data.mode_label, 'двойное преобразование 0 мс']
            : ['Автономия / Заряд', `~${data.actual_autonomy_min} мин`, `заряд ${data.recharge_h} ч · тепло ${data.heat_loss_w} Вт`],
        ]);
        const curve = data.autonomy_curve || [];
        const curveTbl = (!isStab && curve.length) ? `<section class="tbl-panel" style="margin-bottom:14px">
          <div class="tbl-toolbar"><strong>Кривая автономной работы от нагрузки (коэф. Пейкерта k=${data.k_peukert})</strong><span class="small muted">${esc(data.mode_label)} · АКБ ${data.bat_total_qty}×12В ${data.bat_std_ah} А·ч</span></div>
          <div class="tbl-wrap"><table class="data"><thead><tr><th>Загрузка ИБП</th><th class="num">Мощность, Вт</th><th class="num">Время автономии</th></tr></thead><tbody>
            ${curve.map(pt => `<tr><td><span class="tag ${pt.load_pct <= 50 ? 'ok' : pt.load_pct <= 75 ? 'info' : 'warn'}">${pt.load_pct}%</span></td><td class="num mono">${nf.format(Math.round(pt.load_w))} Вт</td><td class="num mono"><strong>${pt.minutes} мин</strong></td></tr>`).join('')}
          </tbody></table></div>
        </section>` : '';
        box.innerHTML = kpis
          + (data.note ? `<div class="flag-box info" style="margin-bottom:12px">${esc(data.note)}</div>` : '')
          + (data.svg ? `<div class="layout-svg-wrap" style="margin-bottom:14px">${data.svg}</div>` : '')
          + curveTbl
          + renderKitCards(data.kits);
      } else if (id === 'hvac') {
        const data = await post('/api/wiz/hvac', state.hvac);
        LAST_HVAC_SVG = data.svg || '';
        const io = data.io || { di: 0, do: 0, ai_temp: 0, ai_420: 0, ao_010: 0, total: 0 };
        const ioStrip = `<div class="io-badge-strip">
          <span class="io-badge-lbl">Сигналы I/O</span>
          <span class="io-pill di">DI: ${io.di}</span>
          <span class="io-pill do">DO: ${io.do}</span>
          <span class="io-pill ai">AI темп.: ${io.ai_temp}</span>
          <span class="io-pill ai">AI 4–20 мА: ${io.ai_420}</span>
          <span class="io-pill ao">AO 0–10 В: ${io.ao_010}</span>
          <span class="io-pill">Всего: ${io.total} кан.</span>
        </div>`;
        const roles = data.roles || [];
        const rolesTbl = roles.length ? `<section class="tbl-panel" style="margin-bottom:14px">
          <div class="tbl-toolbar"><strong>Перечень узлов, датчиков и сигналов (${roles.length})</strong><span class="small muted">${esc(data.system_label)}</span></div>
          <div class="tbl-wrap"><table class="data"><thead><tr><th>Поз.</th><th>Наименование узла</th><th>Технические данные</th><th>Сигнал I/O</th></tr></thead><tbody>
            ${roles.map(r => `<tr><td class="mono"><strong>${esc(r.tag)}</strong></td><td>${esc(r.name)}</td><td class="small muted">${esc(r.spec)}</td><td><span class="tag info">${esc(r.io_kind)}</span></td></tr>`).join('')}
          </tbody></table></div>
        </section>` : '';
        box.innerHTML = kpiHtml([
          ['Установл. мощность', `${data.total_elec_kw} кВт`, `${data.phases}${data.heater_stages > 0 ? ` · ТЭН ${data.heater_stages} ступ.` : ''}`],
          ['Ток / Вводной АВ', `${data.total_i_a} А / ${data.rec_incomer_a} А`, 'расчёт по нагрузке'],
          ['Каналы автоматики', `${io.total} I/O`, `DI:${io.di} · DO:${io.do} · AI:${io.ai_temp + io.ai_420} · AO:${io.ao_010}`],
          ['Реком. шкаф НКУ', data.rec_cabinet, data.system_label],
        ]) + ioStrip
          + (data.note ? `<div class="flag-box ok" style="margin-bottom:12px">${esc(data.note)}</div>` : '')
          + (data.svg ? `<div class="layout-svg-wrap" style="margin-bottom:14px">${data.svg}</div>` : '')
          + rolesTbl
          + renderKitCards(data.kits);
      } else if (id === 'layout') {
        destroy3dViewer();
        const data = await post('/api/wiz/layout', Object.assign({ rows: flattenSpecForExport() }, state.layout));
        LAST_LAYOUT_DATA = data;
        LAST_LAYOUT_SVG = data.svg || '';
        LAST_DOOR_SVG = data.door_svg || '';
        const mode = state.layout.view_mode;
        const isDoor = mode === 'door';
        const is3d = mode === '3d';
        const cutouts = data.door_cutouts || [];
        const legend = data.device_legend || [];
        const depthWarn = !isDoor && data.depth_ok === false
          ? `<div class="flag-box err" style="margin-bottom:10px"><strong>Коллизия по глубине!</strong> Самый глубокий аппарат <b>${esc(data.deepest_tag)}</b> (Г=${data.max_dev_depth_mm} мм) оставляет зазор до двери Δ = ${data.depth_clearance_mm} мм — увеличьте глубину корпуса Г (или включите «Авто по спец.»).</div>`
          : '';
        const stageHtml = is3d
          ? '<div id="layout3dMount"></div>'
          : `<div class="layout-svg-wrap">${isDoor ? data.door_svg : data.svg}</div>`;
        const doorTbl = isDoor ? `<section class="tbl-panel" style="margin:14px 0">
          <div class="tbl-toolbar"><strong>Таблица вырезов фасада двери (${cutouts.length})</strong><span class="small muted">Координаты центров от левого верхнего угла двери (петли слева, замок справа)</span></div>
          <div class="tbl-wrap"><table class="data"><thead><tr><th>Поз.</th><th>Элемент / Назначение</th><th>Вырез</th><th class="num">Центр X, мм</th><th class="num">Центр Y, мм</th></tr></thead><tbody>
            ${cutouts.map(c => `<tr>
              <td class="mono"><strong>${esc(c.tag)}</strong></td>
              <td>${esc(c.label)}</td>
              <td class="mono small">${c.shape === 'circle' ? `Ø${c.w_mm} мм` : `${Math.round(c.w_mm)}×${Math.round(c.h_mm)} мм`}</td>
              <td class="num mono">${Math.round(c.cx_mm)}</td>
              <td class="num mono">${Math.round(c.cy_mm)}</td>
            </tr>`).join('')}
          </tbody></table></div>
        </section>` : (legend.length ? `<section class="tbl-panel" style="margin:14px 0">
          <div class="tbl-toolbar"><strong>Паспортные габариты и зоны охлаждения устройств (${legend.length})</strong><span class="small muted">Масштаб 1:1 мм по реальным чертежам производителей · учёт зазоров ПЧ/MCCB и глубины Г</span></div>
          <div class="tbl-wrap"><table class="data"><thead><tr><th>Поз.</th><th>Артикул / модель</th><th>Ш×В×Г, мм</th><th class="num">Зазор охл.</th><th>Монтаж</th><th>Справочник / серия</th><th class="num">P, Вт</th></tr></thead><tbody>
            ${legend.map(d => `<tr data-legend-tag="${esc(d.tag)}">
              <td class="mono"><strong>${esc(d.tag)}</strong></td>
              <td class="small"><div class="row-gap" style="gap:5px"><button type="button" class="sku-btn" style="font-size:11px;padding:1px 4px" data-copy="${esc(d.sku)}">${esc(d.sku)}</button>${d.url ? siteLinkHtml({ u: d.url, s: d.sku, b: d.brand || '' }, { compact: true }) : ''}<span class="muted">${esc(d.name)}</span></div></td>
              <td class="mono small"><strong>${d.width_mm}×${d.height_mm}×${d.depth_mm}</strong></td>
              <td class="num mono small">${d.top_clear_mm >= 50 ? `<span class="tag warn">↑${d.top_clear_mm} мм</span>` : `${d.top_clear_mm} мм`}</td>
              <td class="small">${d.mount_type === 'plate' ? '<span class="tag">На панель</span>' : 'DIN TH35'}</td>
              <td class="small muted">${esc(d.cad_ref)}</td>
              <td class="num mono small">${d.heat_w}</td>
            </tr>`).join('')}
          </tbody></table></div>
        </section>` : '');
        box.innerHTML = kpiHtml([
          ['Шкаф НКУ', `${data.cab_h}×${data.cab_w}×${data.cab_d}`, data.is_demo ? 'демо-пример' : 'по спецификации'],
          isDoor ? ['Вырезов двери', `${cutouts.length} шт.`, 'HMI / арматура / вент.'] : ['Рядов / апп.', `${data.rails_count} / ${data.devices_count}`, `заполнение ${data.rail_fill_pct}%`],
          ['Макс. глубина / Δ', `${data.max_dev_depth_mm || 74} / Δ${data.depth_clearance_mm ?? '—'} мм`, `${data.deepest_tag || '—'} · ${data.depth_ok === false ? 'КОЛЛИЗИЯ !' : 'дверь OK'}`],
          ['Тепло / обдув', `${Math.round(data.total_heat_w)} / ${Math.round(data.nat_cooling_w)} Вт`, data.needs_fan ? 'нужен вентил.' : 'естеств. норма'],
        ]) + depthWarn + stageHtml + doorTbl + renderKitCards([data.kit]);

        if (is3d) {
          const mountEl = $('#layout3dMount');
          if (mountEl) {
            if (window.ConfRust3D && typeof window.ConfRust3D.mount === 'function' && data.scene_3d) {
              const isDark = document.documentElement.classList.contains('dark');
              active3dCtrl = window.ConfRust3D.mount(mountEl, data.scene_3d, {
                dark: isDark,
                onSelectDevice: dev => {
                  document.querySelectorAll('[data-legend-tag]').forEach(tr => {
                    tr.classList.toggle('selected', Boolean(dev && tr.dataset.legendTag === dev.tag));
                  });
                },
                onOpenUrl: (url, dev) => {
                  const target = url || (dev && resolveItemUrl(dev));
                  if (target) window.open(target, '_blank', 'noopener,noreferrer');
                  else if (dev && dev.brand_id && dev.sku) openDetail(dev.brand_id, dev.sku);
                },
              });
            } else {
              mountEl.innerHTML = '<div class="panel empty-row">3D-визуализатор недоступен — переключитесь на 2D-вид или обновите страницу.</div>';
            }
          }
        }
      }
    } catch (e) {
      if (e.name === 'AbortError') return;
      const box = $('#wizResults');
      if (box) box.innerHTML = `<div class="panel empty-row">Ошибка расчёта: ${esc(e.message)}</div>`;
    }
  }

  function scheduleWizRefresh(id) {
    clearTimeout(wizDebounce);
    wizDebounce = setTimeout(() => refreshWizardResults(id), 70);
  }

  /* ---------- Interactive Accessory Rule Engine (Ported 1:1 from template.html) ---------- */
  const codeOf = k => k.includes(':') ? k.split(':').slice(1).join(':') : k;
  const activeLimit = (lim, sel) => !lim.when || lim.when.some(k => sel[k]);
  const limitMax = (lim, sel) => lim.max + (lim.bonus && lim.bonus.some(k => sel[k]) ? 1 : 0);
  const sumOf = (keys, sel, except) => keys.reduce((s, k) => s + (k === except ? 0 : (sel[k] || 0)), 0);
  const isRadio = (pr, keys) => keys.length > 1 && (pr.l || []).some(l => l.h && l.max === 1 && !l.when && keys.every(k => l.k.includes(k)));

  function incAcc(pr, sel, key) {
    const q = sel[key] || 0;
    let add = q === 0 && pr.d && pr.d[key] ? pr.d[key] : 1;
    const replaced = [];
    for (const lim of pr.l || []) {
      if (!lim.h || !lim.k.includes(key) || !activeLimit(lim, sel)) continue;
      const max = limitMax(lim, sel), others = sumOf(lim.k, sel, key);
      if (others + q + add <= max) continue;
      if (max === 1) {
        for (const k of lim.k) if (k !== key && sel[k]) { delete sel[k]; replaced.push(codeOf(k)); }
        if (q >= 1) { toast(`Максимум 1: ${lim.t}`); return; }
        add = 1;
      } else {
        const room = max - others - q;
        if (room <= 0) { toast(`Максимум ${max}: ${lim.t}`); return; }
        add = room;
      }
    }
    sel[key] = q + add;
    if (replaced.length) toast(`Заменено: ${replaced.join(', ')} → ${codeOf(key)}`);
  }
  function decAcc(sel, key) {
    if (!sel[key]) return;
    sel[key] -= 1;
    if (sel[key] <= 0) delete sel[key];
  }
  function evaluateAcc(pr, sel) {
    const out = [];
    if (!pr) return out;
    const any = keys => keys.some(k => sel[k]);
    for (const lim of pr.l || []) {
      if (!activeLimit(lim, sel)) continue;
      const cnt = sumOf(lim.k, sel), max = limitMax(lim, sel);
      if (cnt > max) out.push([lim.h ? 'err' : 'warn', `${lim.h ? 'Не больше' : 'Обычно не больше'} ${max}: ${lim.t} (выбрано ${cnt}).`]);
    }
    for (const r of pr.r || []) {
      if (!any(r.a)) continue;
      if (r.t === 'requires' && !(r.iff && !any(r.iff)) && !any(r.b)) out.push(['warn', r.m]);
      if (r.t === 'conflicts' && any(r.b)) out.push(['err', r.m]);
      if (r.t === 'suggest' && !any(r.b)) out.push(['info', r.m]);
    }
    const order = { err: 0, warn: 1, info: 2 };
    return out.sort((a, b) => order[a[0]] - order[b[0]]);
  }

  function renderDetailAccSection() {
    if (!DLG_CTX || !DLG_CTX.detail) return;
    const d = DLG_CTX.detail, pr = d.prof_raw, accMap = d.prof_acc || {};
    const wrap = $('#dlgAccWrap');
    const foot = $('#detailFoot');
    if (!pr || !(pr.s || []).length) {
      if (wrap) wrap.innerHTML = '';
      foot.hidden = true;
      return;
    }
    const sel = DLG_CTX.accSel;
    const chosen = Object.entries(sel).filter(([k]) => accMap[k]);
    const chosenHtml = chosen.length ? `<div class="acc-chosen">${chosen.map(([k, q]) => `
      <div class="acc-chosen-row"><span class="q">${q}×</span><span style="flex:1;min-width:0">${esc(accMap[k].n)}</span>
        <span class="mono small">${rubHtml(accMap[k].b, accMap[k].s, accMap[k].p)}</span>
        <button type="button" class="icon-btn" style="width:22px;height:22px;font-size:14px" data-accrem="${esc(k)}">×</button>
      </div>`).join('')}</div>` : '';

    const sectionsHtml = pr.s.map(([title, keys], sIdx) => {
      const validKeys = keys.filter(k => accMap[k]);
      if (!validKeys.length) return '';
      const radio = isRadio(pr, validKeys);
      const selN = validKeys.reduce((a, k) => a + (sel[k] || 0), 0);
      const isOpen = (title in DLG_CTX.openSecs) ? DLG_CTX.openSecs[title] : (pr.s.length <= 2 || sIdx === 0 || selN > 0);
      const rows = validKeys.map(k => {
        const A = accMap[k], q = sel[k] || 0, noteOn = pr.o && pr.o[k];
        return `<div class="acc-row${radio ? ' radio' : ''}${q ? ' on' : ''}">
          <button type="button" class="acc-tgl" data-acctgl="${esc(k)}" data-radio="${radio ? 1 : 0}" aria-pressed="${!!q}">${q ? '✓' : '+'}</button>
          <div style="min-width:0">
            <div style="font-size:13px;font-weight:500">${esc(A.n)}</div>
            <div class="res-meta" style="margin-top:2px">
              <button type="button" class="sku-btn" style="font-size:11px;padding:1px 4px" data-copy="${esc(A.s)}">${esc(A.s)}</button>
              <span class="mono small">${rubHtml(A.b, A.s, A.p)}</span>
              ${statusTag(A.st)}
              ${siteLinkHtml(A, { compact: true })}
            </div>
            ${noteOn ? `<div class="acc-note">${esc(noteOn)}</div>` : ''}
            ${(A.f || []).map(f => `<div class="flag-box ${f[0]}" style="margin-top:4px;padding:4px 8px;font-size:11.5px">${esc(f[1])}</div>`).join('')}
          </div>
          <div>${q && !radio ? `<div class="stepper"><button type="button" data-accdec="${esc(k)}">−</button><input type="text" readonly value="${q}"><button type="button" data-accinc="${esc(k)}">+</button></div>` : ''}</div>
        </div>`;
      }).join('');
      return `<details class="acc-sec" data-accsec="${esc(title)}"${isOpen ? ' open' : ''}>
        <summary><span>${esc(title)}</span><span class="acc-cnt">${validKeys.length}</span>${radio ? '<span class="acc-radio-lbl">один на выбор</span>' : ''}${selN ? `<span class="acc-sel-lbl">✓ выбрано ${selN}</span>` : ''}</summary>
        ${rows}
      </details>`;
    }).join('');

    if (wrap) {
      wrap.innerHTML = `<div class="acc-wrap">
        <div class="acc-head"><h4 style="margin:0">Интерактивный подбор аксессуаров</h4>
          <button type="button" class="linkbtn" id="dlgAccExpandBtn">Развернуть / свернуть все</button>
        </div>
        ${chosenHtml}${sectionsHtml}
        ${(d.prof_notes || []).length ? `<div class="kit-notes">${d.prof_notes.map(esc).join('<br>')}</div>` : ''}
      </div>`;
    }

    // Sticky kit bar in #detailFoot
    const it = d.item;
    const ep = effPrice(it.b, it.s, it.p);
    let sum = ep.p != null ? ep.p * DLG_CTX.qty : 0, unp = ep.p != null ? 0 : 1;
    for (const [k, q] of chosen) {
      const A = accMap[k];
      const aep = effPrice(A.b, A.s, A.p);
      if (aep.p != null) sum += aep.p * q * DLG_CTX.qty; else unp += 1;
    }
    const msgs = evaluateAcc(pr, sel);
    foot.hidden = false;
    foot.innerHTML = `${msgs.map(([l, m]) => `<div class="flag-box ${l}" style="margin:0;padding:5px 10px;font-size:12px">${esc(m)}</div>`).join('')}
      <div class="detail-foot-row">
        <div>
          <div class="small muted">${chosen.length ? `Комплект: аппарат + ${chosen.length} аксесс.` : 'Аппарат без аксессуаров'}</div>
          <strong class="mono" style="font-size:17px">${sum > 0 ? rub(sum) : 'по запросу'}${unp && sum > 0 ? ` <span class="small muted">(+${unp} б/ц)</span>` : ''}</strong>
        </div>
        <div class="detail-foot-acts">
          <div class="stepper">
            <button type="button" id="dlgQtyDec">−</button>
            <input type="number" id="dlgQtyIn" min="1" value="${DLG_CTX.qty}">
            <button type="button" id="dlgQtyInc">+</button>
          </div>
          ${DLG_CTX.editingIdx != null ? `<button type="button" class="btn primary" id="dlgUpdSpecBtn">Обновить строку №${DLG_CTX.editingIdx + 1}</button>` : ''}
          <button type="button" class="btn${DLG_CTX.editingIdx != null ? '' : ' primary'}" id="dlgAddKitBtn">＋ В спецификацию</button>
        </div>
      </div>`;
  }

  function renderKspecRows() {
    if (!DLG_CTX || !DLG_CTX.detail) return;
    const specs = DLG_CTX.detail.specs || [];
    const q = (DLG_CTX.kspecQ || '').trim().toLowerCase();
    const tbody = $('#kspecTbody');
    if (!tbody) return;
    const matched = q ? specs.filter(p => `${p.k} ${p.v}`.toLowerCase().includes(q)) : specs;
    tbody.innerHTML = matched.length
      ? matched.map(p => `<tr><th>${esc(p.k)}</th><td>${esc(p.v)}</td></tr>`).join('')
      : '<tr><td colspan="2" class="muted">Совпадений нет</td></tr>';
  }

  /* ---------- Collaborative Process-Driven TKP ---------- */
  function stopTkpPolling() {
    if (TKP_STATE.pollTimer) { clearInterval(TKP_STATE.pollTimer); TKP_STATE.pollTimer = null; }
  }
  function startTkpPolling() {
    stopTkpPolling();
    TKP_STATE.pollTimer = setInterval(async () => {
      if (state.view !== 'tkp' || !TKP_STATE.activeId) return;
      const ae = document.activeElement;
      if (ae && ['INPUT', 'TEXTAREA', 'SELECT'].includes(ae.tagName)) return;
      try {
        const user = $('#profName')?.textContent || 'Общий';
        const d = await api(`/api/tkp/${encodeURIComponent(TKP_STATE.activeId)}?user=${encodeURIComponent(user)}&role=${encodeURIComponent(TKP_STATE.role)}`);
        if (d.project.revision !== TKP_STATE.lastRev || (d.online || []).length !== (TKP_STATE.detail?.online || []).length) {
          TKP_STATE.detail = d;
          TKP_STATE.lastRev = d.project.revision;
          renderTkpDetail();
          renderSpecTkpBar();
        }
      } catch {}
    }, 3000);
  }

  async function loadTkpView() {
    const root = $('#tkpRoot');
    if (!root) return;
    const data = await api('/api/tkp');
    TKP_STATE.templates = data.templates || [];
    TKP_STATE.list = data.projects || [];
    if (TKP_STATE.activeId && TKP_STATE.list.some(p => p.id === TKP_STATE.activeId)) {
      const user = $('#profName')?.textContent || 'Общий';
      const d = await api(`/api/tkp/${encodeURIComponent(TKP_STATE.activeId)}?user=${encodeURIComponent(user)}&role=${encodeURIComponent(TKP_STATE.role)}`);
      TKP_STATE.detail = d;
      TKP_STATE.lastRev = d.project.revision;
      if (!TKP_STATE.activeSecId || !d.project.sections.some(s => s.id === TKP_STATE.activeSecId)) {
        TKP_STATE.activeSecId = d.project.sections[0]?.id || '';
      }
      renderTkpDetail();
      renderSpecTkpBar();
      startTkpPolling();
      return;
    }
    stopTkpPolling();
    const listHtml = TKP_STATE.list.length ? `<section class="panel"><div class="panel-head"><h2>Активные ТКП на сервере LAN (${TKP_STATE.list.length})</h2></div>
      <div class="tbl-wrap"><table class="data"><thead><tr><th>Название ТКП</th><th>Заказчик / Объект</th><th>Этап</th><th class="num">Узлов</th><th class="num">Поз.</th><th></th></tr></thead><tbody>
      ${TKP_STATE.list.map(p => `<tr>
        <td><button type="button" class="name-btn" data-tkpopen="${esc(p.id)}"><strong>${esc(p.name)}</strong></button></td>
        <td class="small muted">${esc([p.customer, p.object].filter(Boolean).join(' · ') || '—')}</td>
        <td><span class="tag info">${esc(p.stage)}</span></td>
        <td class="num mono">${p.done_sections}/${p.sections_count}</td>
        <td class="num mono">${p.total_rows}</td>
        <td class="num"><button type="button" class="btn sm primary" data-tkpopen="${esc(p.id)}">Открыть</button> <button type="button" class="btn sm danger" data-tkpdel="${esc(p.id)}">×</button></td>
      </tr>`).join('')}</tbody></table></div></section>` : '';

    root.innerHTML = `${listHtml}
      <section class="panel">
        <div class="panel-head"><h2>Создать совместное ТКП под техпроцесс</h2><span class="small muted">Работа нескольких инженеров в локальной сети (автосинхронизация)</span></div>
        <div class="tkp-tpl-grid" style="margin-bottom:12px">
          ${TKP_STATE.templates.map(t => `<button type="button" class="tkp-tpl-card${TKP_STATE.tplPick === t.id ? ' on' : ''}" data-tkptpl="${esc(t.id)}">
            <strong>${esc(t.title)}</strong>
            <span class="small muted">${esc(t.desc)}</span>
            <span class="tag ok" style="align-self:flex-start">Монтаж/ПНР ~${t.works_pct}%</span>
          </button>`).join('')}
        </div>
        <div class="wiz-form" style="grid-template-columns:repeat(auto-fill,minmax(190px,1fr));margin-bottom:12px">
          <div class="field"><label>Название ТКП</label><input type="text" id="tkpNewName" placeholder="ШУН ЦТП-3 с АВР"></div>
          <div class="field"><label>Заказчик</label><input type="text" id="tkpNewCust" placeholder="ООО «...»"></div>
          <div class="field"><label>Объект</label><input type="text" id="tkpNewObj" placeholder="Котельная №2"></div>
          <div class="field"><label>Моя роль</label><select id="tkpMyRole">${['Электрика НКУ', 'АСУ ТП', 'КИПиА', 'Сети и связь', 'Шкаф и монтаж', 'ГИП / Менеджер'].map(r => `<option${TKP_STATE.role === r ? ' selected' : ''}>${r}</option>`).join('')}</select></div>
        </div>
        <div class="row-gap">
          <button type="button" class="btn primary" id="tkpCreateBtn">Создать ТКП из шаблона</button>
          <button type="button" class="btn" id="tkpCreateFromSpecBtn"${spec.length ? '' : ' disabled'}>Создать и перенести текущую спецификацию (${spec.length})</button>
        </div>
      </section>`;
  }

  function renderTkpInlineHitsHtml() {
    const hits = TKP_STATE.hits || [];
    if (!hits.length) return '';
    return hits.map((it, i) => `<div class="tkp-hit-row">
      <div style="min-width:0;flex:1">${brandBadge(it.b)} <strong>${esc(it.s)}</strong> <span class="small muted">${esc(it.n.slice(0, 62))}</span></div>
      <div class="row-gap" style="flex:none"><span class="mono small">${rubHtml(it.b, it.s, it.p)}</span><button type="button" class="btn sm primary" data-tkphitadd="${i}">＋ В узел</button></div>
    </div>`).join('');
  }

  function renderTkpDetail() {
    const root = $('#tkpRoot');
    const d = TKP_STATE.detail;
    if (!root || !d) return;
    const p = d.project, f = d.financials;
    const sec = p.sections.find(s => s.id === TKP_STATE.activeSecId) || p.sections[0];
    if (sec) TKP_STATE.activeSecId = sec.id;
    const stageLbl = { draft: 'Черновик', filling: 'Наполнение', review: 'Проверка', pricing: 'Оценка КП', ready: 'Готово' };
    const stLbl = { todo: 'Ожидает', wip: 'В работе', done: 'Готово' };
    const onlineHtml = (d.online || []).map(o => `<span class="tkp-online">${esc(o.user)}${o.role ? ` · ${esc(o.role)}` : ''}</span>`).join('');

    root.innerHTML = `<section class="panel">
      <div class="panel-head">
        <div>
          <h2 style="margin:0">${esc(p.name)} <span class="small muted mono">rev.${p.revision}</span></h2>
          <div class="small muted">${esc([p.customer, p.object].filter(Boolean).join(' · ') || 'Совместное ТКП в локальной сети')}</div>
        </div>
        <div class="row-gap">
          ${onlineHtml}
          <select id="tkpStageSel" style="height:28px;font-size:12px;border:1px solid var(--line);border-radius:var(--r-sm);background:var(--surface-2)">
            ${Object.entries(stageLbl).map(([k, v]) => `<option value="${k}"${p.stage === k ? ' selected' : ''}>${v}</option>`).join('')}
          </select>
          <button type="button" class="btn sm primary" id="tkpDlXlsxBtn" title="Скачать всё ТКП по узлам + работы/ПНР и НДС 20% в Excel .xlsx">ТКП .xlsx</button>
          <button type="button" class="btn sm" id="tkpDlDocxBtn" title="Скачать сводную спецификацию ТКП в Word ГОСТ Р 21.1101">ГОСТ .docx</button>
          <button type="button" class="btn sm" id="tkpPullSpecBtn" title="Загрузить все узлы ТКП в правую спецификацию для 2D эскиза, схемы 1-лин. и аудита">⇄ В спец.</button>
          <button type="button" class="btn sm" id="tkpBackBtn">← Все ТКП</button>
        </div>
      </div>
      ${kpiHtml([
        ['Оборудование', rub(f.equip_sum), `${f.total_items} поз. (${f.unpriced_items} б/ц)`],
        [`Работы (${p.works_pct}%)`, rub(f.works_sum), `коэф. ${p.mult}`],
        ['Итого ТКП с НДС', rub(f.grand_total), `НДС 20%: ${rub(f.vat_20)}`],
        ['Готовность узлов', `${f.done_sections} / ${f.total_sections}`, (d.hints || []).length ? `подсказок: ${d.hints.length}` : 'без замечаний'],
      ])}
      <div class="tkp-prog-wrap">
        <span>Прогресс ТКП: <b>${f.total_sections ? Math.round((f.done_sections / f.total_sections) * 100) : 0}%</b></span>
        <div class="tkp-prog-bar"><div style="width:${f.total_sections ? Math.round((f.done_sections / f.total_sections) * 100) : 0}%"></div></div>
        <span class="small muted">${f.done_sections} из ${f.total_sections} узлов готовы</span>
      </div>
      <div class="tkp-grid">
        <div>
          <div class="small muted" style="font-weight:700;margin-bottom:6px;text-transform:uppercase">Узлы техпроцесса</div>
          <div class="tkp-sec-list">
            ${p.sections.map(s => `<button type="button" class="tkp-sec-btn${sec && sec.id === s.id ? ' on' : ''}" data-tkpsec="${esc(s.id)}">
              <div class="tkp-sec-top"><span>${esc(s.title)}</span><span class="tag ${s.status === 'done' ? 'ok' : s.status === 'wip' ? 'warn' : 'info'}">${stLbl[s.status] || s.status}</span></div>
              <div class="small muted">${esc(s.role)}${s.assignee ? ` · ${esc(s.assignee)}` : ''} · ${s.rows.length} поз.</div>
            </button>`).join('')}
          </div>
          <div class="row-gap" style="margin-top:8px">
            <input type="text" id="tkpAddSecIn" placeholder="Новый узел…" style="flex:1;min-width:0;height:28px;padding:0 8px;border:1px solid var(--line);border-radius:var(--r-sm);background:var(--surface-2);font-size:12px">
            <button type="button" class="btn sm" id="tkpAddSecBtn">＋</button>
          </div>
        </div>
        <div>
          ${sec ? `<div class="panel" style="margin-bottom:12px;padding:12px">
            <div class="panel-head" style="margin-bottom:8px">
              <div><h3 style="margin:0;font-size:15px">${esc(sec.title)}</h3><div class="small muted">${esc(sec.hint)}</div></div>
              <div class="row-gap">
                <select id="tkpSecStatusSel" style="height:28px;font-size:12px;border:1px solid var(--line);border-radius:var(--r-sm);background:var(--surface-2)">
                  ${Object.entries(stLbl).map(([k, v]) => `<option value="${k}"${sec.status === k ? ' selected' : ''}>${v}</option>`).join('')}
                </select>
                <button type="button" class="btn sm primary" id="tkpImportSpecBtn"${spec.length ? '' : ' disabled'}>＋ Из правой спец. (${spec.length})</button>
              </div>
            </div>
            <div class="tkp-inline-search">
              <input type="search" id="tkpInlineQ" value="${esc(TKP_STATE.q || '')}" placeholder="＋ Быстрый поиск в каталоге (311 000+ поз.) и добавление прямо в этот узел…">
              <div id="tkpInlineHits"${(TKP_STATE.hits || []).length ? '' : ' hidden'} class="tkp-inline-hits">${renderTkpInlineHitsHtml()}</div>
            </div>
            ${sec.rows.length ? `<div class="tbl-wrap"><table class="data"><thead><tr><th>Позиция</th><th>Добавил</th><th class="num">Кол.</th><th class="num">Сумма</th><th></th></tr></thead><tbody>
              ${sec.rows.map(r => `<tr>
                <td>${brandBadge(r.b)} <button type="button" class="bom-link" data-open="${esc(r.b)}|${esc(r.s)}">${esc(r.n)}</button><div class="small muted row-gap" style="gap:4px;margin-top:2px"><span class="mono">${esc(r.s)}</span>${siteLinkHtml(r, { compact: true })}</div></td>
                <td class="small muted">${esc(r.added_by || '—')}</td>
                <td class="num"><span class="tkp-qty-ctrl"><button type="button" data-tkpqty="${esc(r.s)}|${Math.max(1, r.q - 1)}">−</button><span>${r.q}</span><button type="button" data-tkpqty="${esc(r.s)}|${r.q + 1}">+</button></span></td>
                <td class="num mono">${r.p != null ? rub(r.p * p.mult * r.q) : 'по запросу'}</td>
                <td class="num"><button type="button" class="icon-btn" style="width:24px;height:24px;font-size:14px" data-tkprmdel="${esc(r.s)}">×</button></td>
              </tr>`).join('')}
            </tbody></table></div>` : '<div class="empty-row" style="padding:20px">Узел пока пуст. Найдите позицию в строке поиска выше или нажмите «＋ Из правой спец.»</div>'}
          </div>` : ''}
          <div class="panel" style="padding:12px;margin-bottom:0">
            <h4 style="margin:0 0 8px;font-size:13px">Комментарии команды (${p.comments.length})</h4>
            <div class="tkp-comments">
              ${p.comments.length ? p.comments.map(c => `<div class="tkp-comment"><strong>${esc(c.user)}</strong>${c.section_title ? ` <span class="small muted">→ ${esc(c.section_title)}</span>` : ''}<div>${esc(c.text)}</div></div>`).join('') : '<div class="small muted">Пока нет комментариев</div>'}
            </div>
            <div class="row-gap">
              <input type="text" id="tkpCmtIn" placeholder="Заметка для коллег по этому узлу…" style="flex:1;min-width:0;height:30px;padding:0 10px;border:1px solid var(--line);border-radius:var(--r-sm);background:var(--surface-2);font-size:12.5px">
              <button type="button" class="btn sm primary" id="tkpCmtBtn">Отправить</button>
            </div>
          </div>
        </div>
      </div>
    </section>`;
  }

  async function openDetail(brand, sku, opts = {}) {
    const dlg = $('#detailDlg');
    $('#detailTitle').textContent = sku;
    $('#detailBody').innerHTML = '<div class="loading-row">Загрузка карточки…</div>';
    $('#detailFoot').hidden = true;
    if (!dlg.open) dlg.showModal();
    const d = await api(`/api/items/${encodeURIComponent(brand)}/${encodeURIComponent(sku)}`);
    const it = d.item;

    // Record in Recently Viewed
    recent = [{ b: it.b, s: it.s, n: it.n, p: it.p, u: resolveItemUrl(it), uk: inferUrlKind(it.u, it.uk) }, ...recent.filter(r => !(r.b === it.b && r.s === it.s))].slice(0, 20);
    saveJson('recent', recent);

    const accSel = {};
    if (opts.presetAcc && Array.isArray(opts.presetAcc)) {
      for (const a of opts.presetAcc) accSel[a.k] = a.q;
    }
    DLG_CTX = { detail: d, accSel, qty: opts.qty || 1, editingIdx: opts.editingIdx ?? null, openSecs: {}, kspecQ: '' };

    const isFav = favs.some(f => f.b === it.b && f.s === it.s);
    const inCmp = cmp.some(c => c.b === it.b && c.s === it.s);
    $('#detailTitle').innerHTML = `${brandBadge(it.b)} <span class="mono">${esc(it.s)}</span> <span class="small muted" style="font-weight:400">${esc(d.cat_name)}</span>`;

    const flagsHtml = (d.sku_dupes > 1 ? `<div class="flag-box warn">Артикул встречается у ${d.sku_dupes} позиций. <button type="button" class="linkbtn" data-findsku="${esc(it.s)}">Показать все</button></div>` : '') +
      (it.inf ? '<div class="flag-box warn">Артикул расчётный (проверяйте перед заказом).</div>' : '') +
      (it.f || []).map(([lvl, t]) => `<div class="flag-box ${lvl}">${esc(t)}</div>`).join('');

    const cpHtml = (d.cp_groups || []).length ? `
      <div class="cp-box"><strong>Совместимость (Провенто)</strong>
        ${d.cp_groups.map(g => `<div class="cp-row"><span class="small muted">${esc(g.r)}:</span>${g.items.map(ci => ci.item ? `<button type="button" class="btn sm" data-open="${esc(ci.item.b)}|${esc(ci.item.s)}">${esc(ci.s)}</button>${siteLinkHtml(ci.item, { compact: true })}` : `<span class="small">${esc(ci.s)}</span>`).join('')}</div>`).join('')}
      </div>` : '';

    const repHtml = (d.replacements || []).length ? `
      <div class="rep-box"><strong>Замена / альтернатива</strong>
        ${d.replacements.map(r => `<div class="cp-row">${r.item ? `<button type="button" class="btn sm" data-open="${esc(r.item.b)}|${esc(r.item.s)}">${esc(r.s)}</button>${siteLinkHtml(r.item, { compact: true })}` : `<span class="mono">${esc(r.s)}</span>`}<span>${esc(r.note)}</span>${r.item ? `<span class="mono small">${rubHtml(r.item.b, r.item.s, r.item.p)}</span>` : ''}</div>`).join('')}
      </div>` : '';

    const usedHtml = d.used_in_count > 0 ? `<div class="rep-box">Это аксессуар. <button type="button" class="linkbtn" data-usedacc="${esc(d.used_as_acc_key)}">Показать совместимые аппараты (${d.used_in_count})</button></div>` : '';

    const attrs = Object.entries(it.a || {}).map(([k, v]) => `<tr><th>${esc(META.param_labels[k] || k)}</th><td>${esc(v)}</td></tr>`).join('');
    const specsBlock = (d.specs || []).length ? `
      <details open style="margin-top:14px"><summary style="cursor:pointer;font-weight:700;font-size:14px">Все характеристики ${esc(d.specs_src)} (${d.specs.length})</summary>
        ${d.specs.length > 10 ? '<input type="search" id="kspecQ" class="kspec-filter" placeholder="Поиск по характеристикам…">' : ''}
        <table class="kv-tbl"><tbody id="kspecTbody"></tbody></table>
      </details>` : '';

    const ct = d.contact;
    const subj = encodeURIComponent(`Запрос цены: ${it.s} ${it.n}`);
    const mailBody = encodeURIComponent(`Здравствуйте!\n\nПрошу уточнить цену и срок поставки.\nАртикул: ${it.s}\nНаименование: ${it.n}\n${it.u ? 'Ссылка: ' + it.u + '\n' : ''}Количество: \n`);
    const contactHtml = ct ? `<div class="ru-buy" style="margin-top:12px">
      <div class="row-gap"><strong>Контакты: ${esc(d.brand_name)}</strong>${ct.site ? `<a class="btn sm" href="${esc(ct.site)}" target="_blank" rel="noopener">Сайт ↗</a>` : ''}</div>
      <div class="small muted">${(ct.phones || []).map(esc).join(' · ')}${(ct.emails || []).length ? ' · ' + ct.emails.map(esc).join(', ') : ''}</div>
      <div class="row-gap">
        ${(ct.phones || [])[0] ? `<a class="btn sm" href="tel:${ct.phones[0].replace(/[^+\d]/g, '')}">Позвонить</a>` : ''}
        ${(ct.emails || [])[0] ? `<a class="btn sm primary" href="mailto:${ct.emails[0]}?subject=${subj}&body=${mailBody}">Написать запрос</a>` : ''}
      </div>
    </div>` : '';

    const ru = d.ru_supplier ? `
      <div class="ru-buy">
        <div class="row-gap"><strong>Где купить в РФ</strong><span class="tag ${d.ru_supplier.mode === 'official' ? 'ok' : 'warn'}">${esc(d.ru_supplier.badge)}</span></div>
        <p class="small muted" style="margin:0">${esc(d.ru_supplier.note)}</p>
        <div class="sup-links">${d.ru_supplier.dealers.map(dl => `<a href="${esc(dl.url)}" target="_blank" rel="noopener">${esc(dl.name)} (${esc(dl.city)}) ↗</a>`).join('')}</div>
        <div class="small muted" style="font-weight:600;margin-top:4px">Поиск артикула ${esc(it.s)} на складах РФ</div>
        <div class="row-gap">${META.ru_aggregators.map(ag => `<a class="btn sm" href="${esc(ag.tpl.replace('{SKU}', encodeURIComponent(it.s)))}" target="_blank" rel="noopener">${esc(ag.name)} ↗</a>`).join('')}</div>
      </div>` : '';

    const kpStr = `${d.brand_name}\t${it.s}\t${it.n}\t${effPrice(it.b, it.s, it.p).p ?? ''}\t${it.u || ''}`;
    $('#detailBody').innerHTML = `
      <div style="font-size:16px;font-weight:600;margin-bottom:6px">${esc(it.n)}</div>
      <div class="row-gap" style="margin-bottom:10px">
        <strong style="font-size:20px" class="mono">${rubHtml(it.b, it.s, it.p)}</strong>
        <span class="small muted">${esc(d.price_src)}</span>
        ${itemTagsHtml(it)}
      </div>
      <div class="row-gap" style="margin-bottom:10px">
        <button type="button" class="btn sm primary" id="dlgAddQuick">＋ В спецификацию</button>
        <button type="button" class="btn sm" data-copy="${esc(it.s)}">Копировать арт.</button>
        <button type="button" class="btn sm" data-copy="${esc(it.n)}">Копировать назв.</button>
        <button type="button" class="btn sm" data-copy="${esc(kpStr)}">📋 Строка КП</button>
        <button type="button" class="btn sm star-btn${isFav ? ' on' : ''}" id="dlgFavBtn">${isFav ? '★ В избранном' : '☆ В избранное'}</button>
        <button type="button" class="btn sm${inCmp ? ' on' : ''}" id="dlgCmpBtn">${inCmp ? '✓ В сравнении' : '⇄ Сравнить'}</button>
        ${siteLinkHtml(it, { detail: true, brandName: d.brand_name })}
      </div>
      ${flagsHtml}${cpHtml}${repHtml}${usedHtml}
      <div id="dlgAccWrap"></div>
      ${(d.companions || []).length ? `<div class="comp-box">
        ${d.companions.map((g, gi) => `<div style="${gi ? 'margin-top:10px' : ''}">
          <div class="comp-box-head"><strong>🧩 ${esc(g.title)}</strong><span class="small muted">${esc(g.reason)}</span></div>
          ${g.items.map((ci, ii) => `<div class="comp-item">
            <div style="min-width:0;flex:1">
              <div class="row-gap" style="gap:6px">${brandBadge(ci.item.b)}<button type="button" class="name-btn" style="font-size:13px" data-open="${esc(ci.item.b)}|${esc(ci.item.s)}">${esc(ci.item.n)}</button></div>
              <div class="small muted row-gap" style="gap:5px;margin-top:2px"><span class="mono">${esc(ci.item.s)}</span>${siteLinkHtml(ci.item, { compact: true })}<span>· ${esc(ci.role)} · рек. ${ci.rec_qty} шт.</span></div>
            </div>
            <div class="row-gap">
              <strong class="mono small">${rubHtml(ci.item.b, ci.item.s, ci.item.p)}</strong>
              <button type="button" class="btn sm primary" data-compadd="${gi}|${ii}">＋ ${ci.rec_qty}</button>
            </div>
          </div>`).join('')}
        </div>`).join('')}
      </div>` : ''}
      <div id="dlgAnalogWrap"></div>
      ${attrs ? `<h4 style="margin:14px 0 4px">Параметры</h4><table class="kv-tbl">${attrs}</table>` : ''}
      ${specsBlock}
      ${ru}${contactHtml}`;

    renderKspecRows();
    renderDetailAccSection();
    // Асинхронная подгрузка перекрёстных аналогов в карточке
    api(`/api/items/${encodeURIComponent(it.b)}/${encodeURIComponent(it.s)}/analogs?limit=6`).then(res => {
      const box = $('#dlgAnalogWrap');
      if (!box || !DLG_CTX || DLG_CTX.detail.item.s !== it.s) return;
      LAST_ANALOGS = res.analogs || [];
      if (!LAST_ANALOGS.length) return;
      box.innerHTML = `<div class="analog-box">
        <div class="row-gap" style="justify-content:space-between"><strong>🔄 Аналоги других брендов (${LAST_ANALOGS.length})</strong><span class="small muted">${(res.took_us / 1000).toFixed(2)} мс</span></div>
        <div class="analog-list">${LAST_ANALOGS.map((a, i) => `<div class="analog-card">
          <div style="min-width:0;flex:1">
            <div class="row-gap" style="gap:6px">${brandBadge(a.item.b)}<button type="button" class="name-btn" style="font-size:13px" data-open="${esc(a.item.b)}|${esc(a.item.s)}">${esc(a.item.n)}</button></div>
            <div class="small muted row-gap" style="gap:5px;margin-top:2px"><span class="mono">${esc(a.item.s)}</span>${siteLinkHtml(a.item, { compact: true })}<span>· ${esc(a.matched.join(' · '))}${a.diffs.length ? ` · ⚠ ${esc(a.diffs.join(', '))}` : ''}</span></div>
          </div>
          <div class="row-gap">
            <span class="analog-score${a.score < 70 ? ' mid' : ''}">${a.score}%</span>
            <strong class="mono small">${rubHtml(a.item.b, a.item.s, a.item.p)}</strong>
            ${a.price_delta_pct != null ? `<span class="tag ${a.price_delta_pct <= 0 ? 'ok' : 'warn'}">${a.price_delta_pct > 0 ? '+' : ''}${a.price_delta_pct}%</span>` : ''}
            <button type="button" class="btn sm primary" data-anadd="${i}">＋</button>
          </div>
        </div>`).join('')}</div>
      </div>`;
    }).catch(() => {});
  }

  /* ---------- Info Dialog (Suppliers, Brands, Custom Prices, Profile, Server, Changelog, Keys) ---------- */
  function renderInfo() {
    const t = state.infoTab;
    document.querySelectorAll('#infoTabs .tab').forEach(b => b.classList.toggle('on', b.dataset.itab === t));
    const body = $('#infoBody');
    if (t === 'copyright') {
      body.innerHTML = `<div class="copy-hero">
          <h4>© 2025–2026 Alchimon-Code · Все права защищены</h4>
          <p>Исключительные авторские права на программный комплекс <strong>ConfRust v${esc(META.engine_version)}</strong> принадлежат автору и правообладателю <strong>Alchimon-Code</strong>.</p>
        </div>
        <table class="kv-tbl" style="margin-bottom:12px">
          <tr><th>Программа</th><td><strong>ConfRust</strong> — автономный инженерный конфигуратор электрооборудования, НКУ и АСУ ТП</td></tr>
          <tr><th>Правообладатель (автор)</th><td><strong>Alchimon-Code</strong></td></tr>
          <tr><th>Контакт автора</th><td><a class="linkbtn" href="mailto:alchimon.code@gmail.com">alchimon.code@gmail.com</a></td></tr>
          <tr><th>Официальный репозиторий</th><td><a class="linkbtn" href="https://github.com/Alchimon-Code/configurator/tree/ConfRust" target="_blank" rel="noopener">github.com/Alchimon-Code/configurator (ветка ConfRust) ↗</a></td></tr>
          <tr><th>Версия / сборка</th><td class="mono">ConfRust v${esc(META.engine_version)} · база каталога v${esc(META.data_version)} (${META.totals.brands} брендов, ${nf.format(META.totals.items)} поз.)</td></tr>
        </table>
        <div class="copy-card">
          <strong>Объект авторского права и условия использования</strong><br>
          Исключительные права распространяются на архитектуру приложения, исходный код серверной части (Rust), математические модули расчётов и подбора, генераторы чертежей и документов (AutoCAD DXF, Word DOCX, Excel XLSX), пользовательский интерфейс и структуру локальной базы данных.<br>
          Разрешается свободное использование официальной сборки <code>ConfRust.exe</code> для инженерных расчётов, подбора оборудования, формирования спецификаций, КП и проектной документации. Модификация исходного кода, удаление уведомлений об авторстве и распространение изменённых версий без согласия правообладателя (<strong>Alchimon-Code</strong>) не допускаются.
        </div>
        <div class="copy-card" style="margin-bottom:0">
          <strong>Права на товарные знаки производителей</strong><br>
          Все упоминаемые в каталоге торговые марки, логотипы, наименования серий, артикулы и ссылки на официальные сайты (${META.totals.brands} производителей: ОВЕН, КЭАЗ, IEK, EKF, Systeme Electric, Провенто, DKC, Connectwell, СТЭЗ, ABB, Siemens, Schneider Electric, WIKA, ZANDZ и др.) являются собственностью их законных правообладателей и используются исключительно в справочно-информационных целях для подбора и проектирования.
        </div>`;
    } else if (t === 'suppliers') {
      const aggr = META.ru_aggregators.map(a => `<a class="btn sm" href="${esc(a.tpl.replace('{SKU}', ''))}" target="_blank" rel="noopener">${esc(a.name)} ↗</a>`).join('');
      const cards = Object.entries(META.ru_suppliers).map(([bid, s]) => `<div class="sup-card">
        <div class="row-gap" style="justify-content:space-between">${brandBadge(bid)}<span class="tag ${s.mode === 'official' ? 'ok' : 'warn'}">${esc(s.badge)}</span></div>
        <p class="small muted" style="margin:0">${esc(s.note)}</p>
        <div class="sup-links">${s.dealers.map(dl => `<a href="${esc(dl.url)}" target="_blank" rel="noopener">${esc(dl.name)} (${esc(dl.city)}) ↗</a>`).join('')}</div>
      </div>`).join('');
      body.innerHTML = `<div class="row-gap" style="margin-bottom:8px"><span class="small muted">Агрегаторы наличия:</span>${aggr}</div><div class="sup-grid">${cards}</div>`;
    } else if (t === 'brands') {
      body.innerHTML = `<table class="data"><thead><tr><th>Бренд</th><th>Источник цен</th><th>Офиц. сайт</th><th class="num">Позиций</th><th></th></tr></thead><tbody>${META.brands.map(b => `<tr><td>${brandBadge(b.id)}</td><td>${esc(b.price_src)}</td><td>${b.site ? `<a class="site-link" href="${esc(b.site)}" target="_blank" rel="noopener noreferrer">↗ Сайт</a>` : '<span class="muted small">—</span>'}</td><td class="num">${nf.format(b.count)}</td><td><button type="button" class="btn sm" data-jumpbrand="${b.id}">Показать</button></td></tr>`).join('')}</tbody></table>`;
    } else if (t === 'prices') {
      const cnt = Object.keys(CUSTOM_PRICES).length;
      body.innerHTML = `<p class="small muted" style="margin-top:0">Загрузите свой прайс-лист (CSV <code>артикул;цена</code> или <code>бренд;артикул;цена</code>, либо JSON <code>{"HDR-60-24": 3100}</code>). Пользовательские цены применяются мгновенно во всём интерфейсе, расчётах и экспорте <code>.xlsx</code>.</p>
        <p class="small">Сейчас загружено пользовательских цен: <b>${cnt}</b></p>
        <textarea id="customPricesText" class="textarea" rows="7" placeholder="HDR-60-24;3150&#10;si;6ES7214-1AG40-0XB0;49500"></textarea>
        <div class="row-gap" style="margin-top:10px">
          <button type="button" class="btn primary" id="applyPricesBtn">Применить цены</button>
          <button type="button" class="btn" id="publishPricesLanBtn" title="Опубликовать пользовательские цены на сервере для всех в локальной сети">Опубликовать в LAN (${Object.keys(SHARED_PRICES).length})</button>
          <button type="button" class="btn danger" id="clearPricesBtn"${cnt ? '' : ' disabled'}>Сбросить все</button>
        </div>`;
    } else if (t === 'profile') {
      const list = getProfiles(), cur = activeProfId();
      body.innerHTML = `<p class="small muted">Несколько пользователей могут работать с одним сервером ConfRust: профили, спецификации, проекты, избранное и недавние изолированы в браузере каждого пользователя.</p>
        <div class="row-gap" style="margin:10px 0">
          <input id="newProfName" type="text" placeholder="Имя нового профиля" style="height:32px;padding:0 10px;border:1px solid var(--line);border-radius:var(--r-md);background:var(--surface-2)">
          <button type="button" class="btn sm primary" id="createProfBtn">Создать</button>
          <button type="button" class="btn sm" id="guestProfBtn">${cur === '__guest__' ? 'Выйти из гостевого' : 'Гостевой режим'}</button>
        </div>
        <table class="data"><tbody>
          <tr><td><strong>Общий</strong></td><td class="num">${cur === 'default' ? '<span class="tag ok">Активен</span>' : '<button type="button" class="btn sm" data-swprof="default">Выбрать</button>'}</td></tr>
          ${list.map(p => `<tr><td>${esc(p.name)}</td><td class="num">${cur === p.id ? '<span class="tag ok">Активен</span>' : `<button type="button" class="btn sm" data-swprof="${esc(p.id)}">Выбрать</button>`} <button type="button" class="btn sm danger" data-delprof="${esc(p.id)}">×</button></td></tr>`).join('')}
        </tbody></table>`;
    } else if (t === 'server') {
      const uc = META.url_coverage || {};
      const totUrl = uc.total_with_url ?? META.totals.total_with_url ?? META.totals.items;
      const dirUrl = uc.direct_urls ?? META.totals.direct_urls;
      const skuUrl = uc.sku_urls ?? META.totals.sku_urls;
      const covPct = uc.coverage_pct != null ? uc.coverage_pct : (META.totals.items ? ((totUrl / META.totals.items) * 100).toFixed(1) : '100.0');
      const urlRow = dirUrl != null
        ? `<tr><th>Прямые ссылки на сайты</th><td><span class="tag ok">${covPct}%</span> · ${nf.format(totUrl)} поз. (прямых карточек: ${nf.format(dirUrl)} · SKU-ссылок: ${nf.format(skuUrl || 0)})</td></tr>`
        : '';
      body.innerHTML = `<table class="kv-tbl">
        <tr><th>Движок</th><td>ConfRust v${esc(META.engine_version)} (Rust + Axum + Tokio)</td></tr>
        <tr><th>Каталог</th><td>v${esc(META.data_version)} (${esc(META.date)})</td></tr>
        <tr><th>Позиций / с ценой</th><td>${nf.format(META.totals.items)} / ${nf.format(META.totals.priced)}</td></tr>
        ${urlRow}
        <tr><th>Позиций с замечаниями</th><td>${nf.format(META.totals.issues || 0)}</td></tr>
        <tr><th>Брендов / разделов</th><td>${META.totals.brands} / ${META.totals.cats}</td></tr>
        <tr><th>Аксессуаров / профилей</th><td>${nf.format(META.totals.acc)} / ${nf.format(META.totals.prof)}</td></tr>
        <tr><th>Индексация при старте</th><td>${META.load_ms} мс</td></tr>
        <tr><th>Источник базы</th><td class="mono small">${esc(META.source)}</td></tr>
      </table>`;
    } else if (t === 'changelog') {
      body.innerHTML = `<h4 style="margin:0 0 6px">ConfRust v1.4.0 — 88 брендов РФ, 26 мастеров (ИБП/Стаб., Вент./ИТП), 14 калькуляторов, 3D-трассы проводов и коммерческая эргономика</h4>
        <ul class="small" style="line-height:1.6;padding-left:18px">
          <li><b>База расширена до 88 промышленных брендов (100% прямые SKU-ссылки)</b>: добавлены и обогащены прайсами <b>ГК «Штиль»</b>, <b>ONI (IEK Group)</b>, <b>INNOVERT</b>, <b>НПП «ЭЛЕМЕР»</b>, <b>НПП «ПРОМА»</b>, <b>КВТ</b>, <b>VARTON</b>, <b>АО «Взлёт»</b>, <b>РОСМА</b>, <b>ГОРЭЛТЕХ (Ex)</b> и <b>МЗТА «Контар»</b> + расширены перекрёстные РФ-аналоги и <b>18 правил Умного контроля (Co-Pilot)</b>.</li>
          <li><b>2 новых инженерных конфигуратора (24 → 26) и 2 новых калькулятора (12 → 14)</b>: мастер <b>«ИБП / Стаб.»</b> (<code>Alt+U</code>, расчёт АКБ по Пейкерту, кривая автономии SVG, комплекты ГК Штиль / ИМПУЛЬС / Бастион), мастер <b>«Вент. / ИТП»</b> (<code>Alt+X</code>, расчёт I/O-каналов, динамическая мнемосхема P&amp;ID SVG, комплекты ОВЕН / ONI / INNOVERT + ЭЛЕМЕР + Взлёт), а также калькуляторы <b>№13 «Трансформатор 10/0.4 кВ и ТТ учёта»</b> и <b>№14 «Кабельные вводы PG/MG и наконечники КВТ»</b>.</li>
          <li><b>3D-шкаф НКУ v2 и 11-файловый .ZIP</b>: 3D-слой <b>«Трассы проводов»</b> (жгуты по ГОСТ Р 50462), срез глубины <b>«Сечение Z»</b>, паспортные 3D-габариты новых брендов и 11-й файл <code>11_Svodka_Ssylok_Postavshchikam.csv</code> в пакетном экспорте <code>.ZIP</code>.</li>
          <li><b>Инструменты ежедневной рутины инженера</b>: встроенный калькулятор <b>«Маржа / НДС»</b> в подвале спецификации (С НДС 20% / Без НДС, скидка поставщика %, наценка %, монтаж/ПНР ₽, живая Закупка/Продажа/Маржа с автоотражением в КП и TSV/CSV), <b>сохранённые пресеты фильтров</b> (<code>★ Сохранить фильтр</code>), неблокирующий <b>Быстрый просмотр</b> (кнопка глаза / клавиша <code>Space</code> с Ш×В×Г, ссылкой и Топ-3 РФ-аналогами без потери прокрутки), обмен <b>JSON ⬇ / ⬆</b> и печатный <b>Чек-лист сборки НКУ</b> в 1 клик.</li>
        </ul>
        <h4 style="margin:12px 0 6px">ConfRust v1.3.0 — Интерактивный 3D шкаф НКУ (1:1 мм), 100% трассируемость ссылок и автоматизация инженерной рутины</h4>
        <ul class="small" style="line-height:1.6;padding-left:18px">
          <li><b>Интерактивная 3D-модель шкафа НКУ (100% оффлайн)</b>: 3-я вкладка <code>3D Модель (интерактив)</code> в мастере «Эскиз 2D / 3D» — орбитальное вращение, зум, панорамирование, 5 ракурсов камеры, плавное открытие двери 0°–115°, рентген корпуса (X-Ray), 3D-зоны охлаждения и дуги, тепловая карта Вт/см², взрыв-схема, клик по аппарату с 3D-инспектором и переходом на сайт, экспорт PNG и живая синхронизация Светлой/Тёмной темы.</li>
          <li><b>100% прямые ссылки на официальные сайты производителей</b>: каждая из ~311 600 позиций во всех 80 брендах (Каталог, Спецификация, Комплекты мастеров, Карточка товара, Аналоги, Избранное, Сравнение, ТКП и 3D-инспектор) снабжена кнопкой <code>↗ Сайт</code> с индикатором типа (<code>прямая</code> карточка / <code>SKU</code>-ссылка) + копирование списка ссылок для закупки в 1 клик (<code>↗ Ссылки</code>).</li>
          <li><b>Инженерная автоматизация рутины</b>: многоуровневая отмена/повтор (<code>Ctrl+Z</code> / <code>Ctrl+Shift+Z</code> / <code>Ctrl+Y</code>) с кнопками ↶/↷ и отменой в уведомлении, 4 готовых шаблона шкафов в 1 клик (ШУ насосной ПЛК210+ПЧ, ЩР 3Ф 63А, Щит КИП Exi КонтрАвт, АВР 100А Сеть+ДГУ), свёртываемые разделы спецификации с подитогами, быстрое редактирование цены/роли/порядка и дублирование строк <code>×2</code>, пакетный выбор в каталоге и пакетные действия в спецификации (РФ-аналоги, ×2/×3 шкафов, TSV, ссылки).</li>
          <li><b>Быстрая навигация и типографика уровня инженерной САПР</b>: мгновенный фильтр 24 инструментов и 80 брендов в сайдбаре, панель недавних инструментов и избранного, обновлённая палитра команд <code>Ctrl+K</code> v2 с живым поиском SKU и калиброванные Светлая/Тёмная палитры (WCAG AA).</li>
        </ul>
        <h4 style="margin:12px 0 6px">ConfRust v1.2.0 — Реальные чертежи устройств 1:1 мм, контроль глубины шкафа и строгие однолинейные схемы ГОСТ 2.755 / 2.702</h4>
        <ul class="small" style="line-height:1.6;padding-left:18px">
          <li><b>Библиотека паспортных габаритов производителей (Ш×В×Г мм) и реальные виды спереди (SVG + AutoCAD DXF)</b>: точные габариты и детализированные чертежи для ОВЕН ПЛК210/МВ210/ПЧВ/ПР200, Mean Well HDR/NDR, IEK ВА47-29/ВА88/АВДТ32/КМИ/ОПС1, КЭАЗ OptiMat D, INVT GD20, VEDA VF, Siemens S7-1200, Regul R500/R050, АБАК К2/К3, Меркурий 230/231/234, Энергомера CE102M/CE301, Moxa EDS, Finder/Shenler/СТЭЗ РПМ (6.2 мм) и КонтрАвт КА5000Ex (12.5 мм).</li>
          <li><b>Умная компоновка шкафа НКУ + вид сбоку (контроль глубины Г)</b>: функциональное зонирование рядов, учёт тепловых/дуговых зазоров (100 мм для ПЧ, 50–90 мм для MCCB), автоматический подбор корпуса по всем трём габаритам В×Ш×Г, контроль коллизий с дверью и таблица паспортных габаритов в UI и AutoCAD R2010 DXF.</li>
          <li><b>Строгие однолинейные схемы по ГОСТ 2.702-2011 / ГОСТ 2.755-87 / ГОСТ 2.721-74 / ГОСТ 21.613 (SVG + DXF)</b>: аутентичные УГО QF (крестик «×», тепловой ⊓ и электромагнитный ⊃ расцепители на пунктирной связи), QS (рубильник с ⊥), QFD (тор ТТНП с пунктирной связью), KM + KK + M 3~ (контакторная дуга, тепловое реле, заземлённый двигатель), UZ (ПЧ ~/f~ + QF + M 3~), G (БП ~/= + QF), WH1 + трансформаторы тока TA1 при I ≥ 100 А, FV1 (варистор УЗИП к PE), знак заземления PE, перемычка PEN при TN-C-S, засечки числа жил и единая таблица фидеров.</li>
        </ul>
        <h4 style="margin:12px 0 6px">ConfRust v1.1.0 — Профессиональный интерфейс рабочего места и раздел авторских прав</h4>
        <ul class="small" style="line-height:1.6;padding-left:18px">
          <li><b>Авторские права (© 2025–2026 Alchimon-Code)</b>: добавлена выделенная вкладка «Авторские права» в Справке и быстрая ссылка в подвале навигации с реквизитами правообладателя, условиями использования и уведомлением о товарных знаках.</li>
          <li><b>Структурированный сайдбар (2 вкладки + 4 инженерные дисциплины)</b>: вместо плоской стены из 24 плиток — чистый переключатель «Инструменты (24) / Каталог (80)» и 4 свёртываемые дисциплины (АСУ ТП и ПЛК, Электрика и НКУ, Инженерные расчёты, Документация и КП) с акцентным маркером и горячими клавишами.</li>
          <li><b>Однострочная полоса навигации внутри раздела</b>: освобождает ~90 px полезной высоты над сгибом в каждом конфигураторе.</li>
          <li><b>Сворачиваемые боковые панели (<code>[</code> и <code>]</code>) + плотность строк «Комфорт / Компакт»</b>: раскрытие чертежей 2D/SLD/ВТХ и таблиц на 100% ширины монитора.</li>
          <li><b>Эргономика панели «Спецификация»</b>: компактная 1-строчная панель инструментов, оптимизированный подвал (+130 px для позиций спецификации) и полезное пустое состояние со стартовыми действиями.</li>
        </ul>
        <h4 style="margin:12px 0 6px">ConfRust v1.0.0 — Производственный релиз (80 брендов · 311 579 поз. · 24 мастера · 10-файловый .ZIP)</h4>
        <ul class="small" style="line-height:1.6;padding-left:18px">
          <li><b>Умный поиск v2</b>: автоматическое исправление раскладки клавиатуры RU ↔ EN (<code>рвк-60-24</code> → <code>hdr-60-24</code>, <code>ы201</code> → <code>s201</code>) и быстрые фильтры диапазона цен прямо в каталоге.</li>
          <li><b>Сравнение ревизий спецификации (BOM Diff)</b>: 1-клик снятие ревизий («📸 Рев.»), построчное сравнение любых двух версий (<code>+ Добавлено</code>, <code>− Удалено</code>, <code>Δ Изменено</code>, Δ суммы и %) и копирование текстового отчёта заказчику.</li>
          <li><b>Панель готовности проекта (<code>Alt+D</code>)</b>: итоговый индекс готовности 0–100%, контроль 6 инженерных критериев (цены, Co-Pilot 15 правил, аудит НКУ, доля РФ, штамп ЕСКД) и чек-лист 10-файлового пакета <code>.ZIP</code>.</li>
        </ul>`;
    } else {
      body.innerHTML = `<table class="kv-tbl">
        <tr><th><kbd>Ctrl+K</kbd></th><td>Быстрый переход: инструменты, шаблоны, бренды и живой поиск SKU</td></tr>
        <tr><th><kbd>Ctrl+Z</kbd> / <kbd>Ctrl+Shift+Z</kbd></th><td>Многоуровневая отмена / повтор изменений спецификации (также <code>Ctrl+Y</code>)</td></tr>
        <tr><th><kbd>/</kbd></th><td>Фокус в поиск (с автоисправлением раскладки RU↔EN)</td></tr>
        <tr><th><kbd>[</kbd> / <kbd>]</kbd></th><td>Свернуть / развернуть левую и правую панели (режим фокуса на чертежах)</td></tr>
        <tr><th><kbd>Space</kbd> / <kbd>Esc</kbd></th><td>Быстрый просмотр выделенной строки каталога (габариты, ссылка, Топ-3 аналога) / закрыть</td></tr>
        <tr><th><kbd>↑</kbd> / <kbd>↓</kbd></th><td>Шаг значения в мастере (<code>Shift</code> ×10) или переход между строками каталога</td></tr>
        <tr><th><kbd>Alt+0</kbd></th><td>Каталог (88 брендов)</td></tr>
        <tr><th><kbd>Alt+1…9, L, B, N, A, G, S, V, E, J, W, O, Z, H, K, U, X, P</kbd></th><td>26 инженерных конфигураторов (<code>Alt+U</code> — ИБП/Стаб., <code>Alt+X</code> — Вент./ИТП)</td></tr>
        <tr><th><kbd>Alt+D</kbd></th><td>Панель готовности проекта, ревизии и BOM Diff</td></tr>
        <tr><th><kbd>Alt+F</kbd> / <kbd>Alt+C</kbd></th><td>Избранное / Сравнение</td></tr>
        <tr><th><kbd>Alt+T</kbd></th><td>Светлая / тёмная тема (синхронизируется с 3D-сценой)</td></tr>
      </table>`;
    }
  }

  /* ---------- Command Palette v2 (Tools + Templates + Brands + Categories + Live SKU Search) ---------- */
  function openCmd() {
    const dlg = $('#cmdDlg');
    $('#cmdInput').value = '';
    cmdSelIdx = 0;
    renderCmdList('');
    if (!dlg.open) dlg.showModal();
    $('#cmdInput').focus();
  }

  function renderCmdEntries(groups) {
    cmdEntries = [];
    const html = [];
    for (const grp of groups) {
      if (!grp.items.length) continue;
      html.push(`<div class="cmd-group-hdr">${esc(grp.title)}</div>`);
      for (const item of grp.items) {
        const idx = cmdEntries.length;
        cmdEntries.push(item);
        html.push(`<button type="button" class="cmd-item${idx === cmdSelIdx ? ' sel' : ''}" data-cmdi="${idx}">
          <span style="min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${item.html || esc(item.label)}</span>
          <span class="cmd-item-sub" style="flex:none">${esc(item.meta || '')}</span>
        </button>`);
      }
    }
    if (!cmdEntries.length) {
      $('#cmdList').innerHTML = '<div class="empty-row" style="padding:24px">Ничего не найдено — попробуйте ввести артикул или название бренда.</div>';
      return;
    }
    if (cmdSelIdx >= cmdEntries.length) cmdSelIdx = 0;
    $('#cmdList').innerHTML = html.join('');
    const selEl = $('#cmdList').querySelector(`[data-cmdi="${cmdSelIdx}"]`);
    if (selEl) selEl.classList.add('sel');
  }

  function renderCmdList(q, liveSkuHits = null) {
    const ql = (q || '').trim().toLowerCase();
    const wizMatches = WIZARDS
      .filter(w => !ql || `${w.title} ${w.short} ${w.id}`.toLowerCase().includes(ql))
      .slice(0, ql ? 8 : 6)
      .map(w => ({ label: w.title, meta: w.key, act: () => navigate(w.id) }));

    const tplMatches = STARTER_TEMPLATES
      .filter(t => !ql || `${t.title} ${t.badge} ${t.desc} шаблон`.toLowerCase().includes(ql))
      .slice(0, 4)
      .map(t => ({
        label: t.title,
        html: `<strong>Шаблон:</strong> ${esc(t.title)}`,
        meta: '1 клик → спец.',
        act: () => applyStarterTemplate(t.id, spec.length ? 'append' : 'replace'),
      }));

    const brandMatches = (META?.brands || [])
      .filter(b => b.count > 0 && (!ql || `${b.name} ${b.id}`.toLowerCase().includes(ql)))
      .slice(0, ql ? 6 : 4)
      .map(b => ({
        label: `Бренд: ${b.name}`,
        html: `${brandBadge(b.id)} ${esc(b.name)}`,
        meta: `${nf.format(b.count)} поз.`,
        act: () => { state.brand = b.id; state.cat = 'all'; state.used_acc = ''; state.q = ''; $('#globalSearch').value = ''; $('#searchClear').hidden = true; state.page = 1; navigate('catalog'); },
      }));

    const catMatches = (META?.cats || [])
      .filter(c => c.count > 0 && (!ql || c.name.toLowerCase().includes(ql)))
      .slice(0, ql ? 6 : 4)
      .map(c => ({
        label: c.name,
        meta: `${nf.format(c.count)} поз.`,
        act: () => { state.cat = c.id; state.used_acc = ''; state.brand = ''; state.series = ''; state.filters = {}; state.ranges = {}; state.q = ''; $('#globalSearch').value = ''; $('#searchClear').hidden = true; state.page = 1; navigate('catalog'); },
      }));

    const skuMatches = (liveSkuHits || []).map(it => ({
      label: `${it.s} ${it.n}`,
      html: `${brandBadge(it.b)} <span class="mono" style="font-weight:600">${esc(it.s)}</span> <span class="muted">${esc(it.n.slice(0, 52))}</span>`,
      meta: effPrice(it.b, it.s, it.p).p != null ? rub(effPrice(it.b, it.s, it.p).p) : 'по запросу',
      act: () => openDetail(it.b, it.s),
    }));

    const sfMatches = savedFilters
      .filter(p => !ql || `${p.name} фильтр пресет`.toLowerCase().includes(ql))
      .slice(0, 4)
      .map(p => ({ label: `★ ${p.name}`, meta: 'Пресет фильтра', act: () => applySavedFilter(p.id) }));

    const groups = [];
    if (skuMatches.length) groups.push({ title: `Каталог SKU — живой поиск (${skuMatches.length})`, items: skuMatches });
    if (wizMatches.length) groups.push({ title: 'Инструменты и мастера', items: wizMatches });
    if (sfMatches.length) groups.push({ title: 'Сохранённые фильтры каталога', items: sfMatches });
    if (tplMatches.length) groups.push({ title: 'Готовые шаблоны шкафов', items: tplMatches });
    if (brandMatches.length) groups.push({ title: `Бренды (${META?.totals?.brands || 88})`, items: brandMatches });
    if (catMatches.length) groups.push({ title: 'Разделы каталога', items: catMatches });

    if (ql.length >= 2 && liveSkuHits === null) {
      groups.push({
        title: 'Каталог SKU',
        items: [{
          label: `Искать «${q.trim()}» во всём каталоге`,
          meta: 'Enter',
          act: () => { state.q = q.trim(); state.used_acc = ''; state.page = 1; $('#globalSearch').value = state.q; $('#searchClear').hidden = false; navigate('catalog'); },
        }],
      });
    }

    renderCmdEntries(groups);
  }

  function scheduleCmdLiveSearch(q) {
    clearTimeout(cmdSearchTimer);
    if (cmdSearchAbort) { cmdSearchAbort.abort(); cmdSearchAbort = null; }
    const val = (q || '').trim();
    if (val.length < 2) return;
    cmdSearchTimer = setTimeout(async () => {
      cmdSearchAbort = new AbortController();
      try {
        const res = await api(`/api/items?q=${encodeURIComponent(val)}&limit=6`, { signal: cmdSearchAbort.signal });
        if ($('#cmdDlg')?.open && ($('#cmdInput')?.value || '').trim() === val) {
          renderCmdList(val, res.items || []);
        }
      } catch {}
    }, 110);
  }

  /* ---------- Router ---------- */
  async function render() {
    renderSidebar();
    writeHash(true);
    try {
      if (state.view === 'catalog') await renderCatalog();
      else if (state.view === 'favs') renderFavs();
      else if (state.view === 'cmp') renderCompare();
      else renderWizardShell(state.view);
    } catch (e) {
      if (e.name !== 'AbortError') $('#mainView').innerHTML = `<div class="panel empty-row">Ошибка: ${esc(e.message)}</div>`;
    }
  }
  function navigate(view) {
    if (view !== 'tkp') stopTkpPolling();
    if (view !== 'layout') destroy3dViewer();
    if (view !== 'catalog') closeQuickPeek();
    state.view = view;
    recordRecentTool(view);
    state.sideTabManual = false;
    $('#sidebar').classList.remove('open');
    $('#backdrop').hidden = true;
    $('#mainView').scrollTop = 0;
    render();
  }

  /* ---------- Top-Level Events ---------- */
  $('#globalSearch').addEventListener('input', e => {
    const val = e.target.value;
    $('#searchClear').hidden = !val;
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => {
      state.q = val.trim(); state.used_acc = ''; state.page = 1; state.view = 'catalog'; render();
    }, 120);
  });
  $('#searchClear').onclick = () => { $('#globalSearch').value = ''; $('#searchClear').hidden = true; state.q = ''; state.page = 1; render(); };
  $('#catFilter').addEventListener('input', renderSidebar);
  if ($('#sideFilterInput')) {
    $('#sideFilterInput').addEventListener('input', e => {
      sideFilterQ = e.target.value || '';
      renderSidebar();
    });
  }
  if ($('#sideFilterClear')) {
    $('#sideFilterClear').onclick = () => {
      sideFilterQ = '';
      if ($('#sideFilterInput')) $('#sideFilterInput').value = '';
      renderSidebar();
      $('#sideFilterInput')?.focus();
    };
  }
  $('#themeBtn').onclick = () => {
    const dark = document.documentElement.classList.toggle('dark');
    try { localStorage.setItem('confrust-theme', dark ? 'dark' : 'light'); } catch {}
    if (active3dCtrl && typeof active3dCtrl.setTheme === 'function') {
      try { active3dCtrl.setTheme(dark); } catch {}
    }
  };
  if ($('#templatesBtn')) $('#templatesBtn').onclick = openTemplatesModal;
  if ($('#specTemplatesBtn')) $('#specTemplatesBtn').onclick = openTemplatesModal;
  if ($('#specUndoBtn')) $('#specUndoBtn').onclick = undoSpec;
  if ($('#specRedoBtn')) $('#specRedoBtn').onclick = redoSpec;
  if ($('#specGroupBtn')) {
    $('#specGroupBtn').onclick = () => {
      if (!spec.length) { toast('Спецификация пуста'); return; }
      if (!specGrouped) {
        commitSpecMutation('Разбивка по разделам', () => {
          specGrouped = true;
          for (const r of spec) if (!r.sec) r.sec = classifyBomSection(r);
        }, { toastUndo: true, toastMsg: 'Позиции разбиты по инженерным разделам' });
      } else {
        commitSpecMutation('Плоский список спецификации', () => {
          specGrouped = false;
        });
      }
    };
  }
  if ($('#copyLinksBtn')) $('#copyLinksBtn').onclick = copySpecLinks;
  $('#cmdBtn').onclick = openCmd;
  $('#cmdInput').addEventListener('input', e => {
    cmdSelIdx = 0;
    renderCmdList(e.target.value);
    scheduleCmdLiveSearch(e.target.value);
  });
  $('#cmdInput').addEventListener('keydown', e => {
    if (!cmdEntries.length) return;
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      cmdSelIdx = (cmdSelIdx + (e.key === 'ArrowDown' ? 1 : -1) + cmdEntries.length) % cmdEntries.length;
      const list = $('#cmdList');
      list.querySelectorAll('.cmd-item').forEach((btn, idx) => btn.classList.toggle('sel', idx === cmdSelIdx));
      list.querySelector(`[data-cmdi="${cmdSelIdx}"]`)?.scrollIntoView({ block: 'nearest' });
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const chosen = cmdEntries[cmdSelIdx];
      if (chosen) { $('#cmdDlg').close(); chosen.act(); }
    }
  });
  $('#cmdDlg')?.addEventListener('close', () => {
    clearTimeout(cmdSearchTimer);
    if (cmdSearchAbort) { cmdSearchAbort.abort(); cmdSearchAbort = null; }
  });
  $('#favNavBtn').onclick = () => navigate('favs');
  $('#cmpNavBtn').onclick = () => navigate('cmp');
  $('#brandHome').onclick = e => { e.preventDefault(); state.q = ''; state.used_acc = ''; $('#globalSearch').value = ''; $('#searchClear').hidden = true; navigate('catalog'); };
  $('#infoBtn').onclick = () => { state.infoTab = 'copyright'; renderInfo(); $('#infoDlg').showModal(); };
  if ($('#sideCopyrightBtn')) $('#sideCopyrightBtn').onclick = () => { state.infoTab = 'copyright'; renderInfo(); $('#infoDlg').showModal(); };
  $('#profileBtn').onclick = () => { state.infoTab = 'profile'; renderInfo(); $('#infoDlg').showModal(); };
  $('#sideToggle').onclick = () => { $('#sidebar').classList.add('open'); $('#backdrop').hidden = false; };
  if ($('#sideCollapseBtn')) $('#sideCollapseBtn').onclick = () => {
    const col = document.body.classList.toggle('side-collapsed');
    try { localStorage.setItem('confrust-side-collapsed', col ? '1' : '0'); } catch {}
  };
  $('#specToggle').onclick = () => {
    if (window.innerWidth <= 1180) {
      $('#specPanel').classList.toggle('open');
      $('#backdrop').hidden = !$('#specPanel').classList.contains('open');
    } else {
      const col = document.body.classList.toggle('spec-collapsed');
      try { localStorage.setItem('confrust-spec-collapsed', col ? '1' : '0'); } catch {}
    }
  };
  $('#specClose').onclick = () => { $('#specPanel').classList.remove('open'); $('#backdrop').hidden = true; };
  $('#backdrop').onclick = () => { $('#sidebar').classList.remove('open'); $('#specPanel').classList.remove('open'); $('#backdrop').hidden = true; };

  $('#mainView').addEventListener('scroll', () => { $('#backToTop').hidden = $('#mainView').scrollTop < 360; });
  $('#backToTop').onclick = () => $('#mainView').scrollTo({ top: 0, behavior: 'smooth' });

  $('#projToggleBtn').onclick = () => { projDrawerOpen = !projDrawerOpen; renderProjectsDrawer(); };
  $('#projSaveBtn').onclick = () => {
    const name = ($('#projNameInput').value || '').trim();
    if (!name) { toast('Введите название проекта'); return; }
    projects[name] = JSON.parse(JSON.stringify(spec));
    saveJson('proj', projects);
    $('#projNameInput').value = '';
    renderProjectsDrawer(); updateCounters(); toast(`Проект «${name}» сохранён`);
  };
  if ($('#projExportSpecBtn')) $('#projExportSpecBtn').onclick = () => {
    if (!spec.length) { toast('Спецификация пуста'); return; }
    const slug = (DOC_META.project || new Date().toISOString().slice(0, 10)).replace(/[^a-zA-Zа-яА-Я0-9_-]+/g, '_').slice(0, 32);
    const payload = {
      format: 'confrust-spec',
      version: 3,
      source: 'ConfRust v1.4.0',
      date: new Date().toISOString(),
      meta: docMetaObj(),
      mult: specMult,
      specGrouped,
      tkpCalc,
      spec,
    };
    const blob = new Blob([JSON.stringify(payload, null, 2)], { type: 'application/json' });
    const a = document.createElement('a'); a.href = URL.createObjectURL(blob); a.download = `confrust_spec_${slug}.json`; a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1500);
    toast(`Спецификация сохранена в JSON (${spec.length} поз.)`);
  };
  $('#projExportBtn').onclick = () => {
    const payload = { version: 3, source: 'ConfRust v1.4.0', date: new Date().toISOString(), currentSpec: spec, projects, favs, mult: specMult, tkpCalc, meta: docMetaObj(), savedFilters };
    const blob = new Blob([JSON.stringify(payload, null, 2)], { type: 'application/json' });
    const a = document.createElement('a'); a.href = URL.createObjectURL(blob); a.download = 'confrust_backup.json'; a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1500);
    toast('Полная резервная копия .json сохранена');
  };
  $('#projImportBtn').onclick = () => $('#projImportFile').click();
  $('#projImportFile').addEventListener('change', async e => {
    const f = e.target.files?.[0];
    if (!f) return;
    try {
      const data = JSON.parse(await f.text());
      const nextSpec = Array.isArray(data)
        ? data
        : (Array.isArray(data.spec) ? data.spec : (Array.isArray(data.currentSpec) ? data.currentSpec : null));
      if (!Array.isArray(data) && data.projects && typeof data.projects === 'object') projects = Object.assign({}, projects, data.projects);
      if (!Array.isArray(data) && data.mult) specMult = Number(data.mult) || 1;
      if (!Array.isArray(data) && data.tkpCalc && typeof data.tkpCalc === 'object') {
        tkpCalc = Object.assign({ open: false, vatMode: 'with_vat', disc: 0, margin: 0, assembly: 0 }, data.tkpCalc);
        saveJson('tkpCalc', tkpCalc);
      }
      if (!Array.isArray(data) && data.meta && typeof data.meta === 'object') {
        DOC_META = Object.assign({}, DOC_META, data.meta);
        try { localStorage.setItem('confrust-doc-meta', JSON.stringify(DOC_META)); } catch {}
      }
      if (!Array.isArray(data) && Array.isArray(data.savedFilters)) {
        savedFilters = data.savedFilters;
        saveSavedFilters();
      }
      saveJson('proj', projects); saveJson('mult', specMult);
      $('#specMult').value = specMult;
      if (nextSpec) {
        commitSpecMutation('Импорт .json', () => {
          spec = nextSpec;
          if (!Array.isArray(data) && typeof data.specGrouped === 'boolean') specGrouped = data.specGrouped;
        }, { toastUndo: true, toastMsg: `Импортировано из JSON: ${nextSpec.length} поз.` });
      } else {
        renderSpec();
        toast('Импорт .json выполнен');
      }
      renderProjectsDrawer();
    } catch { toast('Ошибка чтения JSON файла'); }
    e.target.value = '';
  });

  if ($('#tkpCalcToggle')) $('#tkpCalcToggle').onclick = () => {
    tkpCalc.open = !tkpCalc.open;
    saveJson('tkpCalc', tkpCalc);
    renderTkpCalc();
  };
  if ($('#tkpCalcResetBtn')) $('#tkpCalcResetBtn').onclick = () => {
    tkpCalc = Object.assign(tkpCalc, { vatMode: 'with_vat', disc: 0, margin: 0, assembly: 0 });
    saveJson('tkpCalc', tkpCalc);
    renderTkpCalc();
    if ($('#docDlg')?.open && DOC_MODE === 'kp') renderDocPreview();
    toast('Параметры маржи и НДС сброшены');
  };
  ['tkpDiscIn', 'tkpMarginIn', 'tkpAsmIn'].forEach(fid => {
    const inp = document.getElementById(fid);
    if (!inp) return;
    inp.addEventListener('input', () => {
      const v = parseFloat(String(inp.value).replace(',', '.')) || 0;
      if (fid === 'tkpDiscIn') tkpCalc.disc = Math.min(95, Math.max(0, v));
      if (fid === 'tkpMarginIn') tkpCalc.margin = Math.max(0, v);
      if (fid === 'tkpAsmIn') tkpCalc.assembly = Math.max(0, v);
      saveJson('tkpCalc', tkpCalc);
      renderTkpCalc();
      if ($('#docDlg')?.open && DOC_MODE === 'kp') renderDocPreview();
    });
  });
  if ($('#tkpCopySummaryBtn')) $('#tkpCopySummaryBtn').onclick = async () => {
    if (!spec.length) { toast('Спецификация пуста'); return; }
    const exp = flattenSpecForExport();
    const baseTot = exp.reduce((s, r) => s + (r.p != null ? r.p * specMult * r.q : 0), 0);
    const fin = computeSpecFinancials(baseTot);
    const vatTag = fin.vatMode === 'no_vat' ? 'без НДС' : 'с НДС 20%';
    const lines = [
      `КОММЕРЧЕСКОЕ ПРЕДЛОЖЕНИЕ (${vatTag})`,
      ...exp.map((r, i) => {
        const u = r.p != null ? Math.round(r.p * specMult * fin.unitFactor) : null;
        const s = u != null ? u * r.q : null;
        return `${i + 1}. ${BRAND_MAP[r.b]?.name || r.b} ${r.s} — ${r.n} — ${r.q} шт. — ${s != null ? `${nf.format(s)} ₽` : 'по запросу'}`;
      }),
    ];
    if (fin.assembly > 0) lines.push(`Монтаж и ПНР: ${nf.format(Math.round(fin.assembly))} ₽`);
    lines.push(`ИТОГО (${vatTag}): ${nf.format(Math.round(fin.saleTotal))} ₽`);
    lines.push(fin.vatMode === 'no_vat'
      ? `НДС 20% сверху: ${nf.format(Math.round(fin.vatAmount))} ₽ (всего с НДС: ${nf.format(Math.round(fin.saleTotal * 1.2))} ₽)`
      : `в т.ч. НДС 20%: ${nf.format(Math.round(fin.vatAmount))} ₽`);
    if (fin.disc > 0 || fin.margin > 0) {
      lines.push(`[Внутр. расчёт] Закупка: ${nf.format(Math.round(fin.purchase))} ₽ · Маржа: ${nf.format(Math.round(fin.profitRub))} ₽ (${fin.marginPct.toFixed(1)}%)`);
    }
    const ok = await copyToClipboard(lines.join('\n'));
    toast(ok ? 'Коммерческое предложение (КП) скопировано' : 'Не удалось скопировать в буфер');
  };

  $('#specQ').addEventListener('input', e => { state.specQ = e.target.value; renderSpec(); });
  $('#specMult').addEventListener('input', e => {
    specMult = Math.max(0.1, parseFloat(String(e.target.value).replace(',', '.')) || 1);
    saveJson('mult', specMult); renderSpec();
  });
  $('#clearSpecBtn').onclick = () => {
    if (!spec.length) return;
    const cnt = spec.length;
    commitSpecMutation('Очистка спецификации', () => { spec = []; }, { toastUndo: true, toastMsg: `Спецификация очищена (${cnt} поз.)` });
  };
  $('#copyTsvBtn').onclick = async () => {
    if (!spec.length) return;
    const exp = flattenSpecForExport();
    const baseTot = exp.reduce((s, r) => s + (r.p != null ? r.p * specMult * r.q : 0), 0);
    const fin = computeSpecFinancials(baseTot);
    const vatHdr = fin.vatMode === 'no_vat' ? 'Цена без НДС' : 'Цена с НДС';
    const rows = [
      `Бренд\tАртикул\tНаименование\tРоль\tКол-во\t${vatHdr}\tСумма\tСсылка`,
      ...exp.map(r => `${BRAND_MAP[r.b]?.name || r.b}\t${r.s}\t${r.n}\t${r.role}\t${r.q}\t${r.p != null ? (r.p * specMult * fin.unitFactor).toFixed(2) : ''}\t${r.p != null ? (r.p * specMult * fin.unitFactor * r.q).toFixed(2) : ''}\t${r.u || ''}`),
    ];
    if (fin.assembly > 0) rows.push(`Услуги\tПНР\tМонтаж и пусконаладочные работы (ПНР)\t\t1\t${fin.assembly.toFixed(2)}\t${fin.assembly.toFixed(2)}\t`);
    if (fin.isCustom) rows.push(`\t\tИТОГО (${fin.vatMode === 'no_vat' ? 'без НДС' : 'с НДС 20%'})\t\t\t\t${fin.saleTotal.toFixed(2)}\t`);
    const ok = await copyToClipboard(rows.join('\n'));
    toast(ok ? 'Скопировано для Excel (TSV)' : 'Не удалось скопировать в буфер');
  };
  $('#exportCsvBtn').onclick = () => {
    if (!spec.length) return;
    const exp = flattenSpecForExport();
    const baseTot = exp.reduce((s, r) => s + (r.p != null ? r.p * specMult * r.q : 0), 0);
    const fin = computeSpecFinancials(baseTot);
    const qCsv = v => `"${String(v ?? '').replace(/"/g, '""')}"`;
    const vatHdr = fin.vatMode === 'no_vat' ? 'Цена без НДС' : 'Цена с НДС';
    const lines = [
      `Бренд;Артикул;Наименование;Роль;Кол-во;${vatHdr};Сумма;Ссылка`,
      ...exp.map(r => [BRAND_MAP[r.b]?.name || r.b, r.s, r.n, r.role, r.q, r.p != null ? (r.p * specMult * fin.unitFactor).toFixed(2) : '', r.p != null ? (r.p * specMult * fin.unitFactor * r.q).toFixed(2) : '', r.u || ''].map(qCsv).join(';')),
    ];
    if (fin.assembly > 0) lines.push(['Услуги', 'ПНР', 'Монтаж и пусконаладочные работы (ПНР)', '', 1, fin.assembly.toFixed(2), fin.assembly.toFixed(2), ''].map(qCsv).join(';'));
    const csv = '\uFEFF' + lines.join('\r\n');
    const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([csv], { type: 'text/csv;charset=utf-8' })); a.download = 'confrust_spec.csv'; a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1500);
    toast('Файл .csv скачан');
  };
  $('#exportXlsxBtn').onclick = async () => {
    if (!spec.length) { toast('Добавьте позиции в спецификацию'); return; }
    const res = await fetch('/api/export/xlsx', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ title: 'ConfRust', mult: specMult, rows: flattenSpecForExport(), meta: docMetaObj() }),
    });
    if (!res.ok) { toast('Ошибка экспорта .xlsx'); return; }
    const a = document.createElement('a'); a.href = URL.createObjectURL(await res.blob()); a.download = 'confrust_spec.xlsx'; a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1500);
    toast('2-листовый .xlsx (КП + ГОСТ) сформирован на Rust');
  };
  if ($('#exportBundleBtn')) $('#exportBundleBtn').onclick = async () => {
    if (!spec.length) { toast('Добавьте позиции в спецификацию для формирования пакета .ZIP'); return; }
    const res = await fetch('/api/export/bundle', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ title: 'ConfRust', mult: specMult, rows: flattenSpecForExport(), meta: docMetaObj() }),
    });
    if (!res.ok) { toast('Ошибка формирования пакета .ZIP'); return; }
    const a = document.createElement('a'); a.href = URL.createObjectURL(await res.blob()); a.download = 'confrust_project_package.zip'; a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1500);
    toast('Пакет проекта .ZIP (11 файлов: XLSX, DOCX, 4×DXF, Каб. журнал, Э4, Паспорт ПСИ, Аудит, Сводка ссылок .csv) скачан');
  };
  $('#specAuditBtn').onclick = openAudit;
  $('#specDocBtn').onclick = () => openDocModal();
  if ($('#specChecklistBtn')) $('#specChecklistBtn').onclick = () => {
    if (!spec.length) { toast('Добавьте позиции в спецификацию для печати чек-листа'); return; }
    openDocModal('checklist');
  };
  if ($('#dashBtn')) $('#dashBtn').onclick = openProjectDashboard;
  if ($('#projSnapBtn')) $('#projSnapBtn').onclick = () => {
    if (!spec.length) { toast('Спецификация пуста'); return; }
    const revNum = Object.keys(projects).filter(k => k.startsWith('Рев. ')).length + 1;
    const base = (DOC_META.project || '').trim();
    const nm = base ? `Рев. ${revNum} · ${base}` : `Рев. ${revNum} (${new Date().toLocaleTimeString('ru-RU', { hour: '2-digit', minute: '2-digit' })})`;
    projects[nm] = JSON.parse(JSON.stringify(spec));
    saveJson('proj', projects);
    updateCounters();
    renderProjectsDrawer();
    toast(`Снят снимок «${nm}» (${spec.length} поз.)`);
  };
  $('#projShareLanBtn').onclick = async () => {
    if (!spec.length) { toast('Спецификация пуста'); return; }
    const nm = ($('#projNameInput').value || '').trim() || `Проект ${new Date().toLocaleDateString('ru-RU')}`;
    await api('/api/workspace/projects', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ id: '', name: nm, author: $('#profName').textContent || '', customer: DOC_META.customer || '', mult: specMult, rows: spec }),
    });
    $('#projNameInput').value = '';
    projTab = 'lan';
    await refreshWorkspace();
    renderProjectsDrawer();
    toast(`Проект «${nm}» опубликован в LAN`);
  };
  const handleBulkFile = async file => {
    if (!file) return;
    const buf = await file.arrayBuffer();
    let bin = ''; const bytes = new Uint8Array(buf);
    for (let i = 0; i < bytes.length; i += 8192) bin += String.fromCharCode(...bytes.subarray(i, i + 8192));
    const b64 = btoa(bin);
    try {
      const res = await api('/api/lookup/file', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ filename: file.name, b64 }),
      });
      $('#bulkText').value = res.text || '';
      toast(`Файл «${file.name}» разобран на Rust`);
      $('#bulkRunBtn').click();
    } catch (e) { toast(`Ошибка чтения файла: ${e.message}`); }
  };
  $('#bulkFileBtn').onclick = () => $('#bulkFileInput').click();
  $('#bulkFileInput').addEventListener('change', e => { handleBulkFile(e.target.files?.[0]); e.target.value = ''; });
  const dz = $('#bulkDropZone');
  dz.addEventListener('dragover', e => { e.preventDefault(); dz.classList.add('drag'); });
  dz.addEventListener('dragleave', () => dz.classList.remove('drag'));
  dz.addEventListener('drop', e => { e.preventDefault(); dz.classList.remove('drag'); handleBulkFile(e.dataTransfer?.files?.[0]); });
  $('#specToCabBtn').onclick = () => {
    if (!spec.length) { toast('Спецификация пуста'); return; }
    let mod18 = 0, plc = 0, drives = 0, mccb = 0;
    for (const r of spec) {
      const nl = r.n.toLowerCase();
      if (/пч|частот|преобразователь|упп/.test(nl)) drives += r.q;
      else if (/плк|cpu|мв210|му210|мк210|мв110|му110|r500|abak|k3\.|k2\.|sm 12|sm 5|wbio/.test(nl)) plc += r.q;
      else if (/ва55|ва57|optimat|mccb|автомат.*силов|250|400|630/.test(nl)) mccb += r.q;
      else mod18 += r.q * 2;
    }
    Object.assign(state.cabinet, { src: 'fill', mod18: Math.max(6, mod18), plc_mods: plc, drives, mccb });
    navigate('cabinet');
    toast('Параметры перенесены из спецификации');
  };

  /* ---------- Bulk Lookup (with multi/fuzzy dropdown selector) ---------- */
  $('#bulkOpenBtn').onclick = () => { $('#bulkResult').innerHTML = ''; $('#bulkAddBtn').hidden = true; $('#bulkDlg').showModal(); };
  $('#bulkRunBtn').onclick = async () => {
    const data = await api('/api/lookup/bulk', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ text: $('#bulkText').value }) });
    LAST_BULK_ROWS = data.rows || [];
    const anyPickable = LAST_BULK_ROWS.some(r => r.item || (r.alternatives && r.alternatives.length));
    $('#bulkAddBtn').hidden = !anyPickable;
    $('#bulkResult').innerHTML = `<div class="small muted" style="margin-bottom:6px">Точных совпадений: <b>${data.matched}</b>, уточнить / не найдено: <b>${data.missing}</b> (${(data.took_us / 1000).toFixed(2)} мс)</div>
      <table class="kv-tbl">${LAST_BULK_ROWS.map((r, i) => {
        const opts = [...(r.item ? [r.item] : []), ...(r.alternatives || [])];
        if (!opts.length) return `<tr><td class="mono">${esc(r.query)}</td><td><span class="tag err">не найдено</span></td><td class="num">${r.qty}</td></tr>`;
        const selHtml = opts.length === 1
          ? `<span>${esc(opts[0].n)}</span> ${siteLinkHtml(opts[0], { compact: true })}`
          : `<select data-bulksel="${i}" style="max-width:340px;height:26px;font-size:12px">${opts.map((o, j) => `<option value="${j}">${esc(BRAND_MAP[o.b]?.name || o.b)} · ${esc(o.s)} — ${esc(o.n.slice(0, 60))}</option>`).join('')}</select> <span data-bulkurl="${i}">${siteLinkHtml(opts[0], { compact: true })}</span>`;
        const chk = `<input type="checkbox" data-bulkchk="${i}"${r.status !== 'fuzzy' ? ' checked' : ''}>`;
        const tag = r.status === 'ok' ? '' : (r.status === 'multi' ? '<span class="tag warn">дубли</span> ' : '<span class="tag info">≈ похожий</span> ');
        return `<tr><td class="mono">${chk} ${esc(r.query)}</td><td>${tag}${selHtml}</td><td class="num">${r.qty}</td></tr>`;
      }).join('')}</table>`;
  };
  $('#bulkAddBtn').onclick = () => {
    const picks = [];
    LAST_BULK_ROWS.forEach((r, i) => {
      const cb = document.querySelector(`[data-bulkchk="${i}"]`);
      if (!cb || !cb.checked) return;
      const opts = [...(r.item ? [r.item] : []), ...(r.alternatives || [])];
      const selEl = document.querySelector(`[data-bulksel="${i}"]`);
      const pick = opts[selEl ? Number(selEl.value) : 0];
      if (pick) picks.push({ b: pick.b, s: pick.s, n: pick.n, q: r.qty, p: pick.p, u: pick.u || '', uk: pick.uk || '', k: pick.k || '' });
    });
    if (!picks.length) return;
    commitSpecMutation(`Массовая вставка (${picks.length} поз.)`, () => {
      for (const p of picks) pushSpecRowRaw(p);
    }, { toastUndo: true, toastMsg: `Добавлено позиций: ${picks.length}` });
    $('#bulkDlg').close();
  };

  function runQuickAnalogMigration(target) {
    if (!spec.length) return;
    api('/api/bom/migrate', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ rows: flattenSpecForExport(), target_brand: target, only_priced: true }) })
      .then(res => {
        let replaced = 0;
        const flat = flattenSpecForExport();
        const next = [];
        (res.rows || []).forEach((r, i) => {
          if (r.best && r.best.item) {
            const p = r.best.item;
            const u = resolveItemUrl(p);
            next.push({ b: p.b, s: p.s, n: p.n, q: r.qty, p: p.p ?? null, u, uk: inferUrlKind(u, p.uk), k: p.k || '', role: `замена ${r.src_s}`, sec: specGrouped ? classifyBomSection(p) : '' });
            replaced += 1;
          } else if (flat[i]) {
            next.push(Object.assign({}, flat[i], { n: flat[i].n.replace(/^\s+↳\s+/, ''), uk: inferUrlKind(flat[i].u) }));
          }
        });
        if (!replaced) { toast('Аналоги для замены не найдены'); return; }
        const delta = Math.round(res.new_total - res.old_total);
        commitSpecMutation(`Замена на аналоги (${replaced} поз.)`, () => {
          spec = next;
        }, { toastUndo: true, toastMsg: `Заменено в 1 клик: ${replaced} поз. (${delta > 0 ? '+' : ''}${nf.format(delta)} ₽)` });
        if (state.view === 'analogs') refreshWizardResults('analogs');
      }).catch(e => toast(`Ошибка замены: ${e.message}`));
  }

  function saveInlineSpecPrice(idx) {
    const r = spec[idx];
    const inp = $('#specPriceInput');
    if (!r || !inp) { editingPriceIdx = null; renderSpec(); return; }
    const raw = String(inp.value || '').trim().replace(/\s/g, '').replace(',', '.');
    const key = `${r.b}:${r.s}`.toLowerCase();
    if (!raw) {
      commitSpecMutation(`Сброс цены ${r.s}`, () => {
        delete CUSTOM_PRICES[key];
      }, { withPrices: true, toastUndo: true, toastMsg: `Своя цена сброшена для ${r.s}` });
      if (state.view === 'catalog') renderCatalog();
      return;
    }
    const val = parseFloat(raw);
    if (isNaN(val) || val < 0) { toast('Введите корректную цену в рублях'); return; }
    commitSpecMutation(`Своя цена ${r.s}`, () => {
      CUSTOM_PRICES[key] = val;
    }, { withPrices: true, toastUndo: true, toastMsg: `Задана своя цена для ${r.s}: ${rub(val)}` });
    if (state.view === 'catalog') renderCatalog();
  }

  /* ---------- Delegated Click Handler ---------- */
  document.addEventListener('click', e => {
    const legTr = e.target.closest('tr[data-legend-tag]');
    if (legTr && !e.target.closest('button, a') && active3dCtrl && typeof active3dCtrl.selectDevice === 'function') {
      active3dCtrl.selectDevice(legTr.dataset.legendTag);
      return;
    }
    const el = e.target.closest('button, a');
    if (!el) return;
    const ds = el.dataset;
    if ('undo' in ds) { if (undoFn) { const f = undoFn; undoFn = null; f(); toast('Действие отменено'); } return; }
    if ('undostack' in ds) { undoSpec(); return; }
    if (ds.vatmode) {
      tkpCalc.vatMode = ds.vatmode === 'no_vat' ? 'no_vat' : 'with_vat';
      saveJson('tkpCalc', tkpCalc);
      renderTkpCalc();
      if ($('#docDlg')?.open && DOC_MODE === 'kp') renderDocPreview();
      return;
    }
    if (el.id === 'sfOpenSaveBtn') {
      sfSaveOpen = !sfSaveOpen;
      renderCatalog().then(() => { const inp = $('#sfNameInput'); if (inp) { inp.focus(); inp.select(); } });
      return;
    }
    if (el.id === 'sfCancelSaveBtn') { sfSaveOpen = false; renderCatalog(); return; }
    if (el.id === 'sfConfirmSaveBtn') { saveCurrentFilterPreset($('#sfNameInput')?.value); return; }
    if (ds.sfapply) { applySavedFilter(ds.sfapply); return; }
    if (ds.sfdel) {
      const target = savedFilters.find(x => x.id === ds.sfdel);
      savedFilters = savedFilters.filter(x => x.id !== ds.sfdel);
      saveSavedFilters();
      renderCatalog();
      if (target) toast(`Удалён пресет «${target.name}»`);
      return;
    }
    if (ds.peek != null) {
      const it = LAST_ITEMS.find(x => x.id === Number(ds.peek));
      if (it) openQuickPeek(it);
      return;
    }
    if (el.id === 'qpCloseBtn') { closeQuickPeek(); return; }
    if (el.id === 'qpAddBtn' && quickPeekItem) {
      const it = quickPeekItem;
      addToSpec({ b: it.b, s: it.s, n: it.n, q: 1, p: it.p, u: it.u || '', uk: it.uk || '', k: it.k || '' });
      toast(`Добавлено: ${it.s}`);
      return;
    }
    if (el.id === 'qpFavBtn' && quickPeekItem) {
      const it = quickPeekItem;
      const i = favs.findIndex(f => f.b === it.b && f.s === it.s);
      if (i >= 0) favs.splice(i, 1);
      else favs.unshift({ b: it.b, s: it.s, n: it.n, p: it.p, u: resolveItemUrl(it), uk: inferUrlKind(it.u, it.uk) });
      saveJson('favs', favs); updateCounters(); renderSidebar();
      el.classList.toggle('on', i < 0); el.textContent = i < 0 ? '★' : '☆';
      return;
    }
    if (el.id === 'qpCmpBtn' && quickPeekItem) {
      const it = quickPeekItem;
      const i = cmp.findIndex(c => c.b === it.b && c.s === it.s);
      if (i >= 0) cmp.splice(i, 1);
      else if (cmp.length >= 4) { toast('Максимум 4 позиции'); return; }
      else cmp.push(it);
      saveJson('cmp', cmp); updateCounters();
      el.classList.toggle('on', i < 0); el.textContent = i < 0 ? '✓' : '⇄';
      return;
    }
    if (ds.qpanadd != null) {
      const a = QUICK_PEEK_ANALOGS[Number(ds.qpanadd)];
      if (a && a.item) {
        addToSpec({ b: a.item.b, s: a.item.s, n: a.item.n, q: 1, p: a.item.p, u: a.item.u || '', uk: a.item.uk || '', k: a.item.k || '' });
        toast(`Добавлен аналог: ${a.item.s}`);
      }
      return;
    }
    if (el.id === 'docCopyChecklistBtn') {
      copyToClipboard(buildChecklistPlainText()).then(ok => toast(ok ? 'Чек-лист сборки скопирован' : 'Не удалось скопировать'));
      return;
    }
    if (ds.cmdi != null) { const entry = cmdEntries[Number(ds.cmdi)]; if (entry) { $('#cmdDlg')?.close(); entry.act(); } return; }
    if (ds.close) { document.getElementById(ds.close)?.close(); return; }
    if (ds.view) { navigate(ds.view); return; }
    if (ds.sidebrand) {
      state.brand = ds.sidebrand; state.cat = 'all'; state.used_acc = ''; state.q = ''; state.page = 1;
      $('#globalSearch').value = ''; $('#searchClear').hidden = true;
      sideFilterQ = ''; if ($('#sideFilterInput')) $('#sideFilterInput').value = '';
      navigate('catalog'); return;
    }
    if (el.id === 'sideFilterResetBtn') {
      sideFilterQ = ''; if ($('#sideFilterInput')) $('#sideFilterInput').value = '';
      renderSidebar(); return;
    }
    if (el.id === 'clearSpecQBtn') {
      state.specQ = ''; if ($('#specQ')) $('#specQ').value = '';
      renderSpec(); return;
    }
    if (ds.tplmode) {
      tplMode = ds.tplmode;
      el.parentElement.querySelectorAll('button').forEach(b => b.classList.toggle('on', b === el));
      return;
    }
    if (ds.applytpl) {
      const mode = $('#templatesDlg')?.open ? tplMode : 'replace';
      applyStarterTemplate(ds.applytpl, mode);
      return;
    }
    if (ds.spectglsec) {
      if (collapsedSections.has(ds.spectglsec)) collapsedSections.delete(ds.spectglsec);
      else collapsedSections.add(ds.spectglsec);
      renderSpec(); return;
    }
    if (ds.specbulk) {
      if (!spec.length) return;
      if (ds.specbulk === 'rf') { runQuickAnalogMigration('rf_domestic'); return; }
      if (ds.specbulk === 'x2' || ds.specbulk === 'x3') {
        const factor = ds.specbulk === 'x3' ? 3 : 2;
        commitSpecMutation(`Умножение кол-ва ×${factor}`, () => {
          for (const r of spec) r.q = Math.max(1, (Number(r.q) || 1) * factor);
        }, { toastUndo: true, toastMsg: `Количество всех позиций умножено ×${factor} (${factor} шкафа)` });
        return;
      }
      if (ds.specbulk === 'tsv') { $('#copyTsvBtn')?.click(); return; }
      if (ds.specbulk === 'links') { copySpecLinks(); return; }
    }
    if (el.id === 'catBulkAddBtn') {
      const items = [...selectedCatMap.values()];
      if (!items.length) return;
      commitSpecMutation(`Добавлено из каталога (${items.length} поз.)`, () => {
        for (const it of items) {
          pushSpecRowRaw({ b: it.b, s: it.s, n: it.n, q: 1, p: it.p, u: it.u || '', uk: it.uk || '', k: it.k || '' });
        }
      }, { toastUndo: true, toastMsg: `Добавлено в спецификацию: ${items.length} поз.` });
      selectedCatMap.clear();
      document.querySelectorAll('[data-catsel]').forEach(cb => { cb.checked = false; });
      document.querySelectorAll('[data-catrow]').forEach(row => row.classList.remove('selected'));
      syncCatSelectAll();
      renderCatBulkBar();
      return;
    }
    if (el.id === 'catBulkClearBtn') {
      selectedCatMap.clear();
      document.querySelectorAll('[data-catsel]').forEach(cb => { cb.checked = false; });
      document.querySelectorAll('[data-catrow]').forEach(row => row.classList.remove('selected'));
      syncCatSelectAll();
      renderCatBulkBar();
      return;
    }
    if (ds.sidetab) { state.sideTab = ds.sidetab; state.sideTabManual = true; syncSideTab(); return; }
    if (ds.wgrp) { if (state.openWizGrps.has(ds.wgrp)) state.openWizGrps.delete(ds.wgrp); else state.openWizGrps.add(ds.wgrp); renderSidebar(); return; }
    if (ds.density) {
      state.density = ds.density === 'compact' ? 'compact' : 'std';
      document.body.classList.toggle('density-compact', state.density === 'compact');
      try { localStorage.setItem('confrust-density', state.density); } catch {}
      renderCatalog(); return;
    }
    if (el.id === 'specEmptyBulkBtn') { $('#bulkOpenBtn')?.click(); return; }
    if (ds.fam) { if (state.openFams.has(ds.fam)) state.openFams.delete(ds.fam); else state.openFams.add(ds.fam); renderSidebar(); return; }
    if (ds.cat) { state.cat = ds.cat; state.used_acc = ''; state.brand = ''; state.series = ''; state.filters = {}; state.ranges = {}; state.page = 1; state.q = ''; $('#globalSearch').value = ''; $('#searchClear').hidden = true; navigate('catalog'); return; }
    if (ds.qscope) { state.qInCat = ds.qscope === 'cat'; state.page = 1; renderCatalog(); return; }
    if ('resetq' in ds) { state.q = ''; $('#globalSearch').value = ''; $('#searchClear').hidden = true; state.page = 1; renderCatalog(); return; }
    if (ds.brand != null) { state.brand = state.brand === ds.brand ? '' : ds.brand; state.page = 1; renderCatalog(); return; }
    if ('togglezerob' in ds) { showZeroBrands = !showZeroBrands; renderCatalog(); return; }
    if (ds.series) { state.series = state.series === ds.series ? '' : ds.series; state.page = 1; renderCatalog(); return; }
    if (ds.expp) { catExpParam[ds.expp] = !catExpParam[ds.expp]; renderCatalog(); return; }
    if (ds.trng) { catRangeOpen[ds.trng] = !catRangeOpen[ds.trng]; renderCatalog(); return; }
    if (el.id === 'moreParamsBtn') { moreParams = !moreParams; renderCatalog(); return; }
    if (ds.pf) { const [k, v] = ds.pf.split('|'); if (state.filters[k] === v) delete state.filters[k]; else state.filters[k] = v; state.page = 1; renderCatalog(); return; }
    if (ds.unpf) { delete state.filters[ds.unpf]; state.page = 1; renderCatalog(); return; }
    if (ds.unrng) { delete state.ranges[ds.unrng]; state.page = 1; renderCatalog(); return; }
    if ('unbrand' in ds) { state.brand = ''; state.page = 1; renderCatalog(); return; }
    if ('unseries' in ds) { state.series = ''; state.page = 1; renderCatalog(); return; }
    if ('unprice' in ds) { state.pmin = null; state.pmax = null; state.page = 1; renderCatalog(); return; }
    if (ds.prng != null) {
      const [lo, hi] = ds.prng.split('|');
      state.pmin = lo ? Number(lo) : null;
      state.pmax = hi ? Number(hi) : null;
      state.page = 1; renderCatalog(); return;
    }
    if (ds.applyfix) { state.q = ds.applyfix; $('#globalSearch').value = state.q; state.page = 1; renderCatalog(); return; }
    if ('unusedacc' in ds) { state.used_acc = ''; state.page = 1; renderCatalog(); return; }
    if ('clearfilters' in ds) { state.brand = ''; state.series = ''; state.used_acc = ''; state.filters = {}; state.ranges = {}; state.pmin = null; state.pmax = null; state.only_priced = false; state.hide_gone = false; state.issues_only = false; state.page = 1; renderCatalog(); return; }
    if (ds.vmode) { state.listMode = ds.vmode; try { localStorage.setItem(VMODE_KEY, ds.vmode); } catch {} renderCatalog(); return; }
    if (ds.pg) { state.page = Math.max(1, parseInt(ds.pg, 10)); renderCatalog(); $('#mainView').scrollTop = 0; return; }
    if (el.id === 'copyLinkBtn') { writeHash(true); copyToClipboard(location.href); toast('Ссылка скопирована'); return; }
    if (ds.copy != null) { copyToClipboard(ds.copy); toast(`Скопировано: ${ds.copy.slice(0, 48)}`); return; }
    if (ds.open) { const idx = ds.open.indexOf('|'); openDetail(ds.open.slice(0, idx), ds.open.slice(idx + 1)); return; }
    if (ds.findsku) { $('#detailDlg').close(); state.q = ds.findsku; state.cat = 'all'; state.qInCat = false; $('#globalSearch').value = ds.findsku; $('#searchClear').hidden = false; navigate('catalog'); return; }
    if (ds.usedacc) { if ($('#detailDlg').open) $('#detailDlg').close(); state.used_acc = ds.usedacc; state.q = ''; state.page = 1; navigate('catalog'); return; }
    if (ds.addacc != null) { const a = LAST_ACC_HITS[Number(ds.addacc)]; if (a) { addToSpec({ b: a.b, s: a.s, n: a.n, q: 1, p: a.p, u: a.u || '', uk: a.uk || '', role: 'Аксессуар' }); toast(`Добавлено: ${a.s}`); } return; }
    if (ds.add != null) { const it = LAST_ITEMS.find(x => x.id === Number(ds.add)); if (it) { addToSpec({ b: it.b, s: it.s, n: it.n, q: 1, p: it.p, u: it.u || '', uk: it.uk || '', k: it.k || '' }); toast(`Добавлено: ${it.s}`); } return; }
    if (ds.fav != null) { const it = LAST_ITEMS.find(x => x.id === Number(ds.fav)); if (it) { const i = favs.findIndex(f => f.b === it.b && f.s === it.s); if (i >= 0) favs.splice(i, 1); else favs.unshift({ b: it.b, s: it.s, n: it.n, p: it.p, u: resolveItemUrl(it), uk: inferUrlKind(it.u, it.uk) }); saveJson('favs', favs); updateCounters(); renderSidebar(); renderCatalog(); } return; }
    if (ds.favadd != null) { const it = favs[Number(ds.favadd)]; if (it) { addToSpec({ ...it, q: 1 }); toast(`Добавлено: ${it.s}`); } return; }
    if (ds.favdel != null) { favs.splice(Number(ds.favdel), 1); saveJson('favs', favs); updateCounters(); renderSidebar(); renderFavs(); return; }
    if (ds.recadd != null) { const it = recent[Number(ds.recadd)]; if (it) { addToSpec({ ...it, q: 1 }); toast(`Добавлено: ${it.s}`); } return; }
    if (el.id === 'clearRecentBtn') { recent = []; saveJson('recent', recent); renderFavs(); return; }
    if (ds.cmp != null) { const it = LAST_ITEMS.find(x => x.id === Number(ds.cmp)); if (it) { const i = cmp.findIndex(c => c.b === it.b && c.s === it.s); if (i >= 0) cmp.splice(i, 1); else if (cmp.length >= 4) toast('Максимум 4 позиции'); else cmp.push(it); saveJson('cmp', cmp); updateCounters(); renderCatalog(); } return; }
    if (ds.cmpdel != null) { cmp.splice(Number(ds.cmpdel), 1); saveJson('cmp', cmp); updateCounters(); renderCompare(); return; }
    if (ds.cmpadd != null) { const it = cmp[Number(ds.cmpadd)]; if (it) { addToSpec({ b: it.b, s: it.s, n: it.n, q: 1, p: it.p, u: it.u || '', uk: it.uk || '', k: it.k || '' }); toast(`Добавлено: ${it.s}`); } return; }
    if (el.id === 'clearCmpBtn') { cmp = []; saveJson('cmp', cmp); updateCounters(); renderCompare(); return; }
    if (ds.sdel != null) {
      const idx = Number(ds.sdel), removed = spec[idx];
      if (!removed) return;
      commitSpecMutation(`Удаление ${removed.s}`, () => { spec.splice(idx, 1); }, { toastUndo: true, toastMsg: `Удалено: ${removed.s}` });
      return;
    }
    if (ds.sdup != null) {
      const idx = Number(ds.sdup), src = spec[idx];
      if (!src) return;
      commitSpecMutation(`Дубликат ${src.s}`, () => {
        const copy = deepClone(src);
        spec.splice(idx + 1, 0, copy);
      }, { toastUndo: true, toastMsg: `Строка продублирована: ${src.s}` });
      return;
    }
    if (ds.smove) {
      const [idx, dir] = ds.smove.split('|').map(Number);
      const target = findAdjacentSpecIdx(idx, dir);
      if (target < 0 || !spec[idx]) return;
      commitSpecMutation(`Перемещение ${spec[idx].s}`, () => {
        const [item] = spec.splice(idx, 1);
        spec.splice(target, 0, item);
      });
      return;
    }
    if (ds.sprice != null) {
      editingPriceIdx = Number(ds.sprice);
      renderSpec();
      return;
    }
    if (ds.spriceok != null) {
      saveInlineSpecPrice(Number(ds.spriceok));
      return;
    }
    if ('spricecancel' in ds) {
      editingPriceIdx = null;
      renderSpec();
      return;
    }
    if (ds.sedit != null) {
      const idx = Number(ds.sedit), r = spec[idx];
      if (r) openDetail(r.b, r.s, { qty: r.q, editingIdx: idx, presetAcc: r.acc || [] });
      return;
    }
    if (ds.sstep) {
      const [i, d] = ds.sstep.split('|').map(Number);
      if (spec[i]) {
        const nextQ = Math.max(1, spec[i].q + d);
        if (nextQ !== spec[i].q) commitSpecMutation(`Кол-во ${spec[i].s} → ${nextQ}`, () => { spec[i].q = nextQ; });
      }
      return;
    }
    if (ds.mult) { specMult = Number(ds.mult) || 1; $('#specMult').value = specMult; saveJson('mult', specMult); renderSpec(); return; }
    if (ds.projload) {
      const nm = ds.projload;
      commitSpecMutation(`Загрузка «${nm}»`, () => { spec = deepClone(projects[nm] || []); }, { toastUndo: true, toastMsg: `Загружен проект «${nm}»` });
      return;
    }
    if (ds.projdiff) {
      const idx = ds.projdiff.indexOf('|');
      const kind = ds.projdiff.slice(0, idx), key = ds.projdiff.slice(idx + 1);
      if (kind === 'lan') {
        const p = SHARED_PROJECTS.find(x => x.id === key);
        if (p) openBomDiff(`LAN: ${p.name}`, p.rows || [], p.mult || 1);
      } else {
        openBomDiff(key, projects[key] || [], 1);
      }
      return;
    }
    if (ds.dashgo) { $('#dashDlg')?.close(); navigate(ds.dashgo); return; }
    if (el.id === 'dashZipBtn') { $('#dashDlg')?.close(); $('#exportBundleBtn')?.click(); return; }
    if (el.id === 'dashSnapBtn') { $('#projSnapBtn')?.click(); openProjectDashboard(); return; }
    if (el.id === 'diffCopyBtn' && LAST_DIFF) { navigator.clipboard?.writeText(LAST_DIFF.summary_text || ''); toast('Отчёт изменений скопирован в буфер'); return; }
    if (ds.projdel) { delete projects[ds.projdel]; saveJson('proj', projects); renderProjectsDrawer(); updateCounters(); return; }
    if (ds.projtab) { projTab = ds.projtab; if (projTab === 'lan') refreshWorkspace(); else renderProjectsDrawer(); return; }
    if (ds.lanload) {
      const p = SHARED_PROJECTS.find(x => x.id === ds.lanload);
      if (p) {
        specMult = Number(p.mult) || 1; $('#specMult').value = specMult; saveJson('mult', specMult);
        commitSpecMutation(`Загрузка LAN «${p.name}»`, () => { spec = deepClone(p.rows || []); }, { toastUndo: true, toastMsg: `Загружен общий проект «${p.name}»` });
      }
      return;
    }
    if (ds.landel) {
      api(`/api/workspace/projects/${encodeURIComponent(ds.landel)}`, { method: 'DELETE' }).then(() => { refreshWorkspace(); toast('Общий проект удалён'); });
      return;
    }
    if (ds.htoggle) { HINTS_COLLAPSED = !HINTS_COLLAPSED; renderSmartHints(); return; }
    if (ds.hdismiss) { DISMISSED_HINTS.add(ds.hdismiss); renderSmartHints(); return; }
    if (ds.hfix) {
      const [hid, fi] = ds.hfix.split('|');
      const h = LAST_HINTS.find(x => x.id === hid);
      const fix = h && h.fixes && h.fixes[Number(fi)];
      if (fix) { addToSpec({ b: fix.item.b, s: fix.item.s, n: fix.item.n, q: fix.qty, p: fix.item.p, u: fix.item.u || '', k: fix.item.k || '' }); toast(`Добавлено: ${fix.item.s} × ${fix.qty}`); }
      return;
    }
    if (ds.compadd && DLG_CTX?.detail?.companions) {
      const [gi, ii] = ds.compadd.split('|').map(Number);
      const ci = DLG_CTX.detail.companions[gi]?.items?.[ii];
      if (ci) { addToSpec({ b: ci.item.b, s: ci.item.s, n: ci.item.n, q: ci.rec_qty, p: ci.item.p, u: ci.item.u || '', k: ci.item.k || '', role: ci.role }); toast(`Добавлено: ${ci.item.s} × ${ci.rec_qty}`); }
      return;
    }
    if (el.id === 'specQuickAnalogBtn' || ds.applyvar) {
      const target = ds.applyvar || $('#specQuickAnalogTarget')?.value || 'best_priced';
      runQuickAnalogMigration(target);
      return;
    }
    if (el.id === 'xtFromSpecBtn') {
      let di = 0, doCh = 0, ai = 0, ao = 0;
      for (const r of spec) {
        const nl = r.n.toLowerCase();
        const mDi = nl.match(/(\d+)\s*di/); if (mDi) di += Number(mDi[1]) * r.q;
        const mDo = nl.match(/(\d+)\s*do/); if (mDo) doCh += Number(mDo[1]) * r.q;
        const mAi = nl.match(/(\d+)\s*ai/); if (mAi) ai += Number(mAi[1]) * r.q;
        const mAo = nl.match(/(\d+)\s*ao/); if (mAo) ao += Number(mAo[1]) * r.q;
      }
      if (di + doCh + ai + ao === 0) { toast('В спецификации не найдены модули с DI/DO/AI/AO'); return; }
      Object.assign(state.terminals, { di, do_ch: doCh, ai_2w: ai, ao });
      renderWizardShell('terminals');
      toast(`Подставлено из спецификации: ${di} DI / ${doCh} DO / ${ai} AI / ${ao} AO`);
      return;
    }
    // TKP collaborative actions
    if (ds.tkptpl) { TKP_STATE.tplPick = ds.tkptpl; el.parentElement.querySelectorAll('.tkp-tpl-card').forEach(c => c.classList.toggle('on', c === el)); return; }
    if (el.id === 'tkpCreateBtn' || el.id === 'tkpCreateFromSpecBtn') {
      const role = $('#tkpMyRole')?.value || TKP_STATE.role;
      TKP_STATE.role = role;
      const body = {
        name: $('#tkpNewName')?.value || '', process_type: TKP_STATE.tplPick,
        customer: $('#tkpNewCust')?.value || '', object: $('#tkpNewObj')?.value || '',
        author: $('#profName')?.textContent || 'Инженер', works_pct: 20, mult: specMult,
        seed_rows: el.id === 'tkpCreateFromSpecBtn' ? flattenSpecForExport() : [],
      };
      api('/api/tkp', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) })
        .then(d => { TKP_STATE.activeId = d.project.id; TKP_STATE.activeSecId = d.project.sections[0]?.id || ''; TKP_STATE.detail = d; TKP_STATE.lastRev = d.project.revision; renderTkpDetail(); renderSpecTkpBar(); startTkpPolling(); toast('ТКП создано на сервере LAN'); });
      return;
    }
    if (ds.tkpopen) { TKP_STATE.activeId = ds.tkpopen; TKP_STATE.activeSecId = ''; loadTkpView(); return; }
    if (ds.tkpdel) { api(`/api/tkp/${encodeURIComponent(ds.tkpdel)}`, { method: 'DELETE' }).then(() => { if (TKP_STATE.activeId === ds.tkpdel) TKP_STATE.activeId = ''; loadTkpView(); toast('ТКП удалено'); }); return; }
    if (el.id === 'tkpBackBtn') { TKP_STATE.activeId = ''; TKP_STATE.detail = null; stopTkpPolling(); renderSpecTkpBar(); loadTkpView(); return; }
    if (ds.tkpsec) { TKP_STATE.activeSecId = ds.tkpsec; renderTkpDetail(); renderSpecTkpBar(); return; }
    if (el.id === 'tkpAddSecBtn') {
      const title = ($('#tkpAddSecIn')?.value || '').trim(); if (!title || !TKP_STATE.activeId) return;
      api(`/api/tkp/${encodeURIComponent(TKP_STATE.activeId)}/meta`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ add_sec_title: title, add_sec_role: TKP_STATE.role, user: $('#profName')?.textContent || 'Инженер', role: TKP_STATE.role }) })
        .then(d => { TKP_STATE.detail = d; TKP_STATE.lastRev = d.project.revision; renderTkpDetail(); });
      return;
    }
    if (el.id === 'tkpImportSpecBtn' || el.id === 'pushSpecToTkpBtn') {
      if (!spec.length || !TKP_STATE.activeId || !TKP_STATE.activeSecId) return;
      api(`/api/tkp/${encodeURIComponent(TKP_STATE.activeId)}/items`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ sec_id: TKP_STATE.activeSecId, action: 'import_spec', rows: flattenSpecForExport(), user: $('#profName')?.textContent || 'Инженер', role: TKP_STATE.role }) })
        .then(d => { TKP_STATE.detail = d; TKP_STATE.lastRev = d.project.revision; if (state.view === 'tkp') renderTkpDetail(); renderSpecTkpBar(); toast(`Добавлено в узел ТКП (${spec.length} поз.)`); });
      return;
    }
    if (ds.tkprmdel) {
      api(`/api/tkp/${encodeURIComponent(TKP_STATE.activeId)}/items`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ sec_id: TKP_STATE.activeSecId, action: 'remove', sku: ds.tkprmdel, user: $('#profName')?.textContent || 'Инженер', role: TKP_STATE.role }) })
        .then(d => { TKP_STATE.detail = d; TKP_STATE.lastRev = d.project.revision; renderTkpDetail(); });
      return;
    }
    if (ds.tkpqty && TKP_STATE.activeId && TKP_STATE.activeSecId) {
      const [sku, qStr] = ds.tkpqty.split('|');
      api(`/api/tkp/${encodeURIComponent(TKP_STATE.activeId)}/items`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ sec_id: TKP_STATE.activeSecId, action: 'set_qty', sku, qty: Math.max(1, Number(qStr) || 1), user: $('#profName')?.textContent || 'Инженер', role: TKP_STATE.role }) })
        .then(d => { TKP_STATE.detail = d; TKP_STATE.lastRev = d.project.revision; renderTkpDetail(); });
      return;
    }
    if (ds.tkphitadd != null && TKP_STATE.activeId && TKP_STATE.activeSecId) {
      const it = (TKP_STATE.hits || [])[Number(ds.tkphitadd)];
      if (it) {
        api(`/api/tkp/${encodeURIComponent(TKP_STATE.activeId)}/items`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ sec_id: TKP_STATE.activeSecId, action: 'add', rows: [{ b: it.b, s: it.s, n: it.n, role: '', q: 1, p: effPrice(it.b, it.s, it.p).p ?? null, u: it.u || '' }], user: $('#profName')?.textContent || 'Инженер', role: TKP_STATE.role }) })
          .then(d => { TKP_STATE.detail = d; TKP_STATE.lastRev = d.project.revision; TKP_STATE.q = ''; TKP_STATE.hits = []; renderTkpDetail(); renderSpecTkpBar(); toast(`Добавлено в узел: ${it.s}`); });
      }
      return;
    }
    if (el.id === 'tkpDlXlsxBtn' && TKP_STATE.activeId) {
      fetch(`/api/tkp/${encodeURIComponent(TKP_STATE.activeId)}/export/xlsx`, { method: 'POST' })
        .then(r => r.blob()).then(b => { const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = 'tkp_confrust.xlsx'; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1500); toast('Сводное ТКП (узлы + работы + НДС) скачано в .xlsx'); });
      return;
    }
    if (el.id === 'tkpDlDocxBtn' && TKP_STATE.activeId) {
      fetch(`/api/tkp/${encodeURIComponent(TKP_STATE.activeId)}/export/docx`, { method: 'POST' })
        .then(r => r.blob()).then(b => { const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = 'tkp_gost_21_1101.docx'; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1500); toast('ГОСТ .docx по всем узлам ТКП сформирован'); });
      return;
    }
    if (el.id === 'tkpPullSpecBtn' && TKP_STATE.detail) {
      const merged = [];
      for (const s of TKP_STATE.detail.project.sections) {
        for (const r of s.rows) merged.push({ b: r.b, s: r.s, n: r.n, q: r.q, p: r.p ?? null, u: resolveItemUrl(r), uk: inferUrlKind(r.u, r.uk), role: s.title, sec: classifyBomSection(r) });
      }
      commitSpecMutation(`Импорт из ТКП (${merged.length} поз.)`, () => { spec = merged; }, { toastUndo: true, toastMsg: `Загружено в спецификацию: ${merged.length} поз.` });
      return;
    }
    if (el.id === 'tkpCmtBtn') {
      const text = ($('#tkpCmtIn')?.value || '').trim(); if (!text || !TKP_STATE.activeId) return;
      const sec = (TKP_STATE.detail?.project.sections || []).find(s => s.id === TKP_STATE.activeSecId);
      api(`/api/tkp/${encodeURIComponent(TKP_STATE.activeId)}/comment`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ user: $('#profName')?.textContent || 'Инженер', section_title: sec ? sec.title : '', text }) })
        .then(d => { TKP_STATE.detail = d; TKP_STATE.lastRev = d.project.revision; renderTkpDetail(); });
      return;
    }
    if (ds.audadd != null && LAST_AUDIT) {
      const f = LAST_AUDIT.findings[Number(ds.audadd)];
      if (f && f.suggest_item) { addToSpec({ b: f.suggest_item.b, s: f.suggest_item.s, n: f.suggest_item.n, q: f.suggest_qty || 1, p: f.suggest_item.p, u: f.suggest_item.u || '' }); toast(`Добавлено: ${f.suggest_item.s}`); openAudit(); }
      return;
    }
    if (ds.audgo) { $('#auditDlg').close(); navigate(ds.audgo); return; }
    if (ds.anadd != null) {
      const a = LAST_ANALOGS[Number(ds.anadd)];
      if (a) { addToSpec({ b: a.item.b, s: a.item.s, n: a.item.n, q: 1, p: a.item.p, u: a.item.u || '', k: a.item.k || '' }); toast(`Добавлен аналог: ${a.item.s}`); }
      return;
    }
    if (ds.gjump) {
      const [cat, q] = ds.gjump.split('|');
      if (cat) state.cat = cat;
      state.q = q || ''; state.qInCat = Boolean(cat); state.used_acc = ''; state.page = 1;
      $('#globalSearch').value = state.q; $('#searchClear').hidden = !state.q;
      navigate('catalog'); return;
    }
    if (el.id === 'applyMigBtn' && LAST_MIGRATE) {
      let replaced = 0;
      const flat = flattenSpecForExport();
      const next = [];
      LAST_MIGRATE.rows.forEach((r, i) => {
        const cb = document.querySelector(`[data-migchk="${i}"]`);
        const selEl = document.querySelector(`[data-migsel="${i}"]`);
        if (cb && cb.checked && r.alts.length) {
          const pick = r.alts[selEl ? Number(selEl.value) : 0].item;
          const u = resolveItemUrl(pick);
          next.push({ b: pick.b, s: pick.s, n: pick.n, q: r.qty, p: pick.p ?? null, u, uk: inferUrlKind(u, pick.uk), k: pick.k || '', role: `замена ${r.src_s}`, sec: specGrouped ? classifyBomSection(pick) : '' });
          replaced += 1;
        } else if (flat[i]) {
          next.push(Object.assign({}, flat[i], { n: flat[i].n.replace(/^\s+↳\s+/, ''), uk: inferUrlKind(flat[i].u) }));
        }
      });
      commitSpecMutation(`Замена аналогов (${replaced} поз.)`, () => { spec = next; }, { toastUndo: true, toastMsg: `Заменено позиций: ${replaced}` });
      refreshWizardResults('analogs');
      return;
    }
    if (el.id === 'dlWiringXlsxBtn') {
      fetch('/api/export/wiring_xlsx', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(Object.assign({ rows: flattenSpecForExport(), meta: docMetaObj() }, state.wiring)) })
        .then(r => r.blob()).then(b => { const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = 'confrust_wiring_e4.xlsx'; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1500); toast('Таблица Э4 + ПуГВ (.xlsx) скачана'); });
      return;
    }
    if (el.id === 'dlPassportDocxBtn' || el.id === 'dlPassportDocxBtn2') {
      fetch('/api/export/passport_docx', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(Object.assign({ rows: flattenSpecForExport(), meta: docMetaObj() }, state.wiring)) })
        .then(r => r.blob()).then(b => { const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = 'confrust_passport_psi.docx'; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1500); toast('Паспорт НКУ + Протокол ПСИ (.docx) сформирован на Rust'); });
      return;
    }
    if (el.id === 'dlLabelsSvgBtn' && LAST_LABELS_SVG) {
      const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([LAST_LABELS_SVG], { type: 'image/svg+xml' })); a.download = 'confrust_labels_sheet.svg'; a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1500);
      toast('Лист бирок и шильдиков .SVG скачан'); return;
    }
    if (el.id === 'dlLightSvgBtn' && LAST_LIGHT_SVG) {
      const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([LAST_LIGHT_SVG], { type: 'image/svg+xml' })); a.download = 'confrust_lighting_plan.svg'; a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1500);
      toast('План освещения .SVG скачан'); return;
    }
    if (el.id === 'dlGndSvgBtn' && LAST_GND_SVG) {
      const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([LAST_GND_SVG], { type: 'image/svg+xml' })); a.download = 'confrust_grounding_pue7.svg'; a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1500);
      toast('Чертёж контура заземления .SVG скачан'); return;
    }
    if (el.id === 'dlHeatSvgBtn' && LAST_HEAT_SVG) {
      const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([LAST_HEAT_SVG], { type: 'image/svg+xml' })); a.download = 'confrust_pipe_heating.svg'; a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1500);
      toast('Схема электрообогрева труб .SVG скачана'); return;
    }
    if (el.id === 'dlUpsSvgBtn' && LAST_UPS_SVG) {
      const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([LAST_UPS_SVG], { type: 'image/svg+xml' })); a.download = 'confrust_ups_autonomy.svg'; a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1500);
      toast('Схема ИБП и график автономии .SVG скачаны'); return;
    }
    if (el.id === 'dlHvacSvgBtn' && LAST_HVAC_SVG) {
      const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([LAST_HVAC_SVG], { type: 'image/svg+xml' })); a.download = 'confrust_hvac_pid.svg'; a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1500);
      toast('Мнемосхема P&ID .SVG скачана'); return;
    }
    if (ds.soil) {
      state.grounding.rho = Number(ds.soil);
      const inp = $('#w_grounding_rho'); if (inp) inp.value = state.grounding.rho;
      el.parentElement.querySelectorAll('.chip').forEach(c => c.classList.toggle('on', c === el));
      refreshWizardResults('grounding'); return;
    }
    if (ds.htpre) {
      const pre = {
        water50: { dn_mm: 57, length_m: 25, insul_mm: 30, insul_type: 'pe', t_maint_c: 5, t_amb_c: -25, valves: 2, flanges: 2, supports: 5, zone: 'comm' },
        ind89: { dn_mm: 89, length_m: 35, insul_mm: 40, insul_type: 'mineral', t_maint_c: 5, t_amb_c: -30, valves: 3, flanges: 4, supports: 8, zone: 'ind' },
        oil159: { dn_mm: 159, length_m: 60, insul_mm: 50, insul_type: 'mineral', t_maint_c: 25, t_amb_c: -30, valves: 4, flanges: 6, supports: 12, zone: 'ind' },
        arctic: { dn_mm: 108, length_m: 50, insul_mm: 60, insul_type: 'ppu', t_maint_c: 10, t_amb_c: -45, valves: 4, flanges: 6, supports: 10, zone: 'ind' },
      }[ds.htpre];
      if (pre) { Object.assign(state.heating, pre); renderWizardShell('heating'); }
      return;
    }
    if (ds.ltpre) {
      const pre = {
        workshop: { room_type: 'workshop', length_m: 18, width_m: 12, mount_h_m: 4.2, target_lux: 300, refl: '50_30_10', kz: 1.3, fixture_kind: 'arctic50' },
        office: { room_type: 'office', length_m: 10, width_m: 6, mount_h_m: 3.0, target_lux: 400, refl: '70_50_20', kz: 1.2, fixture_kind: 'office36' },
        warehouse: { room_type: 'warehouse', length_m: 30, width_m: 18, mount_h_m: 7.5, target_lux: 150, refl: '30_10_10', kz: 1.4, fixture_kind: 'insel120' },
        switchgear: { room_type: 'switchgear', length_m: 6, width_m: 4, mount_h_m: 3.2, target_lux: 200, refl: '70_50_20', kz: 1.2, fixture_kind: 'arctic36' },
      }[ds.ltpre];
      if (pre) { Object.assign(state.lighting, pre); renderWizardShell('lighting'); }
      return;
    }
    if (el.id === 'dlCableSchedXlsxBtn') {
      fetch('/api/export/cablesched_xlsx', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(Object.assign({ rows: flattenSpecForExport(), meta: docMetaObj() }, state.cablesched)),
      })
        .then(r => r.blob()).then(b => { const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = 'confrust_cable_schedule.xlsx'; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1500); toast('Кабельный журнал .xlsx (2 листа) сформирован на Rust'); });
      return;
    }
    if (el.id === 'dlLayoutDxfBtn' || el.id === 'dlDoorDxfBtn' || el.id === 'dlSldDxfBtn' || el.id === 'dlTermDxfBtn' || el.id === 'dlAvrDxfBtn' || el.id === 'dlGndDxfBtn') {
      const mode = el.id === 'dlSldDxfBtn' ? 'sld' : el.id === 'dlTermDxfBtn' ? 'terminals' : el.id === 'dlDoorDxfBtn' ? 'door' : el.id === 'dlAvrDxfBtn' ? 'avr' : el.id === 'dlGndDxfBtn' ? 'grounding' : 'layout';
      const body = { mode, meta: docMetaObj() };
      if (mode === 'sld') body.sld = Object.assign({ rows: flattenSpecForExport() }, state.sld);
      else if (mode === 'terminals') body.terminals = state.terminals;
      else if (mode === 'avr') body.avr = state.avr;
      else if (mode === 'grounding') body.grounding = state.grounding;
      else body.layout = Object.assign({ rows: flattenSpecForExport() }, state.layout);
      const fname = mode === 'sld' ? 'confrust_sld_gost.dxf' : mode === 'terminals' ? 'confrust_terminals_din.dxf' : mode === 'door' ? 'confrust_door_facade.dxf' : mode === 'avr' ? 'confrust_avr_gost.dxf' : mode === 'grounding' ? 'confrust_grounding_gost.dxf' : 'confrust_panel_layout.dxf';
      fetch('/api/export/dxf', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) })
        .then(r => r.blob()).then(b => { const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = fname; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1500); toast(`AutoCAD R2010 ${fname} сформирован на Rust`); });
      return;
    }
    if (el.id === 'dlAvrSvgBtn' && LAST_AVR_SVG) {
      const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([LAST_AVR_SVG], { type: 'image/svg+xml' })); a.download = 'confrust_avr_gost.svg'; a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1500);
      toast('Схема АВР .SVG скачана'); return;
    }
    if (el.id === 'dlSelSvgBtn' && LAST_SEL_SVG) {
      const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([LAST_SEL_SVG], { type: 'image/svg+xml' })); a.download = 'confrust_tcc_selectivity.svg'; a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1500);
      toast('Карта селективности ВТХ .SVG скачана'); return;
    }
    if (ds.avrcur) {
      state.avr.current_a = Number(ds.avrcur);
      const inp = $('#w_avr_current_a'); if (inp) inp.value = state.avr.current_a;
      el.parentElement.querySelectorAll('.chip').forEach(c => c.classList.toggle('on', c === el));
      refreshWizardResults('avr'); return;
    }
    if (ds.selpre) {
      const pre = {
        lsi_ok: { up_kind: 'mccb_lsi', up_in_a: 250, up_isd_mult: 6, up_tsd_s: 0.2, dn_kind: 'mcb_c', dn_in_a: 16, ik3_ka: 3.5, ik1_ka: 0.85, cable_cs: 2.5, cable_mat: 'cu_pvc' },
        tm_part: { up_kind: 'mccb_tm', up_in_a: 100, dn_kind: 'mcb_c', dn_in_a: 16, ik3_ka: 4.5, ik1_ka: 0.85, cable_cs: 2.5, cable_mat: 'cu_pvc' },
        mcb_bad: { up_kind: 'mcb_c', up_in_a: 32, dn_kind: 'mcb_c', dn_in_a: 16, ik3_ka: 4.5, ik1_ka: 0.85, cable_cs: 2.5, cable_mat: 'cu_pvc' },
        ik1_fail: { up_kind: 'mccb_lsi', up_in_a: 160, up_isd_mult: 6, up_tsd_s: 0.2, dn_kind: 'mcb_c', dn_in_a: 16, ik3_ka: 2.0, ik1_ka: 0.12, cable_cs: 1.5, cable_mat: 'cu_pvc' },
      }[ds.selpre];
      if (pre) { Object.assign(state.selectivity, pre); renderWizardShell('selectivity'); }
      return;
    }
    if (el.id === 'dlSldSvgBtn' && LAST_SLD_SVG) {
      const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([LAST_SLD_SVG], { type: 'image/svg+xml' })); a.download = 'confrust_sld_gost.svg'; a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1500);
      toast('Однолинейная схема .SVG скачана'); return;
    }
    if (el.id === 'printSldBtn' && LAST_SLD_SVG) {
      const w = window.open('', '_blank');
      if (w) { w.document.write(`<!doctype html><meta charset="utf-8"><title>Однолинейная схема</title><body style="margin:0;padding:12px">${LAST_SLD_SVG}<script>window.print();<\/script></body>`); w.document.close(); }
      return;
    }
    if (el.id === 'dlSvgBtn' && (LAST_LAYOUT_SVG || LAST_DOOR_SVG || active3dCtrl)) {
      if (state.layout.view_mode === '3d' && active3dCtrl && typeof active3dCtrl.exportPng === 'function') {
        active3dCtrl.exportPng();
        toast('Снимок 3D-модели .PNG скачан');
        return;
      }
      const isDoor = state.layout.view_mode === 'door';
      const svgText = isDoor ? LAST_DOOR_SVG : LAST_LAYOUT_SVG;
      const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([svgText], { type: 'image/svg+xml' })); a.download = isDoor ? 'confrust_door_facade.svg' : 'confrust_layout.svg'; a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1500);
      toast(isDoor ? 'Фасад двери .SVG скачан' : 'Чертёж .SVG скачан'); return;
    }
    if (el.id === 'printSvgBtn' && (LAST_LAYOUT_SVG || LAST_DOOR_SVG)) {
      const isDoor = state.layout.view_mode === 'door';
      const svgText = isDoor ? LAST_DOOR_SVG : LAST_LAYOUT_SVG;
      const w = window.open('', '_blank');
      if (w) { w.document.write(`<!doctype html><meta charset="utf-8"><title>${isDoor ? 'Фасад двери шкафа' : 'Эскиз шкафа'}</title><body style="margin:0;padding:12px">${svgText}<script>window.print();<\/script></body>`); w.document.close(); }
      return;
    }
    if (ds.docmode) { DOC_MODE = ds.docmode; el.parentElement.querySelectorAll('button').forEach(b => b.classList.toggle('on', b === el)); renderDocPreview(); return; }
    if (el.id === 'docPrintBtn') { window.print(); return; }
    if (el.id === 'docDocxBtn') {
      fetch('/api/export/docx', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ title: 'ГОСТ', mult: specMult, rows: flattenSpecForExport(), meta: docMetaObj() }) })
        .then(r => r.blob()).then(b => { const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = 'confrust_gost_spec.docx'; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1500); toast('ГОСТ .docx сформирован на Rust'); });
      return;
    }
    if (el.id === 'docXlsxBtn') {
      fetch('/api/export/xlsx', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ title: 'КП', mult: specMult, rows: flattenSpecForExport(), meta: docMetaObj() }) })
        .then(r => r.blob()).then(b => { const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = 'confrust_kp_gost.xlsx'; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1500); toast('2-листовый .xlsx сформирован на Rust'); });
      return;
    }
    if (el.id === 'publishPricesLanBtn') {
      api('/api/workspace/prices', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ prices: CUSTOM_PRICES, replace: false }) })
        .then(r => { refreshWorkspace(); renderInfo(); toast(`Опубликовано общих цен в LAN: ${r.count}`); });
      return;
    }
    if (ds.addkit) {
      const k = LAST_KITS.get(ds.addkit);
      if (k) {
        commitSpecMutation(`Комплект «${k.title}»`, () => {
          for (const r of k.bom) pushSpecRowRaw(r);
        }, { toastUndo: true, toastMsg: `Комплект «${k.title}» добавлен (${k.bom.length} поз.)` });
      }
      return;
    }
    if (ds.copykit) {
      const k = LAST_KITS.get(ds.copykit);
      if (k) {
        copyToClipboard(`${k.title}\n` + k.bom.map(r => `${r.q}× ${r.s} — ${r.n}${resolveItemUrl(r) ? ` — ${resolveItemUrl(r)}` : ''}`).join('\n'));
        toast('Комплект со ссылками скопирован');
      }
      return;
    }

    // Wizard controls (zero shell wipe except structural mode switches!)
    if (ds.preset) {
      const [wiz, pid] = ds.preset.split('|');
      const map = { sig: SIG_PRESETS, owen_plc: OPLC_PRESETS, board: BRD_PRESETS, cable: CBL_PRESETS, meter: MTR_PRESETS, eui: state.eui.tab === 'led' ? LED_PRESETS : EUI_PRESETS, sec: SEC_PRESETS, net: NET_PRESETS, ups: UPS_PRESETS, hvac: HVAC_PRESETS };
      const pr = (map[wiz] || []).find(p => p.id === pid);
      if (pr) { Object.assign(state[wiz], pr.v); renderWizardShell(state.view); toast(`Применён пример: ${pr.lbl}`); }
      return;
    }
    if (ds.drvkw) { state.drive.kw = Number(ds.drvkw); const inp = $('#w_drive_kw'); if (inp) inp.value = state.drive.kw; el.parentElement.querySelectorAll('.chip').forEach(c => c.classList.toggle('on', c === el)); refreshWizardResults('drive'); return; }
    if (ds.siggrp) { state.sig.group = ds.siggrp; refreshWizardResults('signals'); return; }
    if (ds.wstep) {
      const [wiz, key, deltaS] = ds.wstep.split('|');
      const delta = Number(deltaS);
      const inp = document.getElementById(`w_${wiz}_${key}`);
      const min = inp ? (Number(inp.dataset.min) || 0) : 0;
      const next = Math.max(min, Math.round(((Number(state[wiz][key]) || 0) + delta) * 100) / 100);
      state[wiz][key] = next;
      if (inp) inp.value = next;
      scheduleWizRefresh(state.view);
      return;
    }
    if (ds.seg) {
      const [st, k, v] = ds.seg.split('|');
      const numVal = k === 'auto_size' ? (v === '1' || v === 'true') : (['res', 'led_v', 'strips', 'cur', 'phases', 'rpm', 'uzo_leak', 'pwr_v', 'climate_zone', 'target_r', 'rod_len_m', 'dn_mm', 'insul_mm', 't_amb_c', 'bat_v', 'dc_bus_v', 'tx_n_units'].includes(k) && !isNaN(Number(v)) ? Number(v) : v);
      state[st][k] = numVal;
      if (ds.shell === '1') renderWizardShell(state.view);
      else { el.parentElement.querySelectorAll('button').forEach(b => b.classList.toggle('on', b === el)); refreshWizardResults(state.view); }
      return;
    }

    // Detail dialog & accessory configurator
    if (DLG_CTX) {
      const it = DLG_CTX.detail.item, pr = DLG_CTX.detail.prof_raw, accMap = DLG_CTX.detail.prof_acc || {};
      if (el.id === 'dlgAddQuick') { addToSpec({ b: it.b, s: it.s, n: it.n, q: 1, p: it.p, u: it.u || '', uk: it.uk || '', k: it.k || '' }); toast(`Добавлено: ${it.s}`); return; }
      if (el.id === 'dlgFavBtn') { const i = favs.findIndex(f => f.b === it.b && f.s === it.s); if (i >= 0) favs.splice(i, 1); else favs.unshift({ b: it.b, s: it.s, n: it.n, p: it.p, u: resolveItemUrl(it), uk: inferUrlKind(it.u, it.uk) }); saveJson('favs', favs); updateCounters(); renderSidebar(); el.classList.toggle('on', i < 0); el.textContent = i < 0 ? '★ В избранном' : '☆ В избранное'; return; }
      if (el.id === 'dlgCmpBtn') { const i = cmp.findIndex(c => c.b === it.b && c.s === it.s); if (i >= 0) cmp.splice(i, 1); else if (cmp.length >= 4) { toast('Максимум 4 позиции'); return; } else cmp.push(it); saveJson('cmp', cmp); updateCounters(); el.classList.toggle('on', i < 0); el.textContent = i < 0 ? '✓ В сравнении' : '⇄ Сравнить'; return; }
      if (ds.acctgl && pr) {
        const k = ds.acctgl;
        if (DLG_CTX.accSel[k]) delete DLG_CTX.accSel[k]; else incAcc(pr, DLG_CTX.accSel, k);
        renderDetailAccSection(); return;
      }
      if (ds.accinc && pr) { incAcc(pr, DLG_CTX.accSel, ds.accinc); renderDetailAccSection(); return; }
      if (ds.accdec) { decAcc(DLG_CTX.accSel, ds.accdec); renderDetailAccSection(); return; }
      if (ds.accrem) { delete DLG_CTX.accSel[ds.accrem]; renderDetailAccSection(); return; }
      if (el.id === 'dlgAccExpandBtn' && pr) {
        const allOpen = pr.s.every(([t]) => DLG_CTX.openSecs[t] !== false);
        pr.s.forEach(([t]) => { DLG_CTX.openSecs[t] = !allOpen; });
        renderDetailAccSection(); return;
      }
      if (el.id === 'dlgQtyDec') { DLG_CTX.qty = Math.max(1, DLG_CTX.qty - 1); renderDetailAccSection(); return; }
      if (el.id === 'dlgQtyInc') { DLG_CTX.qty += 1; renderDetailAccSection(); return; }
      if (el.id === 'dlgAddKitBtn' || el.id === 'dlgUpdSpecBtn') {
        const accArr = Object.entries(DLG_CTX.accSel).filter(([k]) => accMap[k]).map(([k, q]) => {
          const A = accMap[k]; return { k, b: A.b, s: A.s, n: A.n, q, p: A.p ?? null, u: resolveItemUrl(A), uk: inferUrlKind(A.u, A.uk) };
        });
        const newRow = { b: it.b, s: it.s, n: it.n, q: DLG_CTX.qty, p: it.p ?? null, u: resolveItemUrl(it), uk: inferUrlKind(it.u, it.uk), k: it.k || '', role: '', acc: accArr, accSig: accArr.map(a => `${a.k}:${a.q}`).sort().join(',') };
        if (el.id === 'dlgUpdSpecBtn' && DLG_CTX.editingIdx != null && spec[DLG_CTX.editingIdx]) {
          const editIdx = DLG_CTX.editingIdx;
          const keepSec = spec[editIdx].sec || '';
          const keepRole = spec[editIdx].role || '';
          newRow.sec = keepSec;
          newRow.role = keepRole;
          commitSpecMutation(`Обновление ${it.s}`, () => { spec[editIdx] = newRow; }, { toastUndo: true, toastMsg: 'Строка спецификации обновлена' });
        } else {
          pushSpecRow(newRow); toast(`Добавлен комплект: ${it.s}${accArr.length ? ` (+${accArr.length} аксесс.)` : ''}`);
        }
        $('#detailDlg').close(); return;
      }
    }

    // Info dialog actions
    if (ds.itab) { state.infoTab = ds.itab; renderInfo(); return; }
    if (ds.jumpbrand) { state.brand = ds.jumpbrand; state.cat = 'all'; state.used_acc = ''; state.q = ''; $('#infoDlg').close(); navigate('catalog'); return; }
    if (el.id === 'applyPricesBtn') {
      const txt = ($('#customPricesText').value || '').trim();
      let added = 0;
      if (txt.startsWith('{')) {
        try {
          const obj = JSON.parse(txt);
          for (const [k, v] of Object.entries(obj)) {
            const p = Number(String(v).replace(',', '.'));
            if (p > 0) { CUSTOM_PRICES[k.toLowerCase()] = p; added += 1; }
          }
        } catch { toast('Некорректный JSON'); return; }
      } else {
        for (const ln of txt.split(/\r?\n/)) {
          const parts = ln.split(/[;\t,]/).map(s => s.trim()).filter(Boolean);
          if (parts.length === 2) { const p = Number(parts[1].replace(/\s/g, '').replace(',', '.')); if (p > 0) { CUSTOM_PRICES[parts[0].toLowerCase()] = p; added += 1; } }
          else if (parts.length >= 3) { const p = Number(parts[2].replace(/\s/g, '').replace(',', '.')); if (p > 0) { CUSTOM_PRICES[`${parts[0]}:${parts[1]}`.toLowerCase()] = p; added += 1; } }
        }
      }
      saveCustomPrices(); renderInfo(); renderSpec(); if (state.view === 'catalog') renderCatalog();
      toast(`Применено пользовательских цен: ${added}`); return;
    }
    if (el.id === 'clearPricesBtn') { CUSTOM_PRICES = {}; saveCustomPrices(); renderInfo(); renderSpec(); toast('Пользовательские цены сброшены'); return; }
    if (el.id === 'createProfBtn') {
      const nm = ($('#newProfName').value || '').trim(); if (!nm) return;
      const id = 'p_' + Date.now(); const l = getProfiles(); l.push({ id, name: nm });
      localStorage.setItem(PROFILES_LIST_KEY, JSON.stringify(l)); sessionStorage.removeItem('confrust-guest'); localStorage.setItem(PROFILE_KEY, id);
      reloadProfileState(); renderInfo(); return;
    }
    if (el.id === 'guestProfBtn') {
      if (activeProfId() === '__guest__') sessionStorage.removeItem('confrust-guest'); else sessionStorage.setItem('confrust-guest', '1');
      reloadProfileState(); renderInfo(); return;
    }
    if (ds.swprof) { sessionStorage.removeItem('confrust-guest'); localStorage.setItem(PROFILE_KEY, ds.swprof); reloadProfileState(); renderInfo(); return; }
    if (ds.delprof) {
      const l = getProfiles().filter(p => p.id !== ds.delprof); localStorage.setItem(PROFILES_LIST_KEY, JSON.stringify(l));
      if (activeProfId() === ds.delprof) localStorage.setItem(PROFILE_KEY, 'default');
      reloadProfileState(); renderInfo(); return;
    }
  });

  /* ---------- Live input / change / arrow stepping (Zero Focus Loss!) ---------- */
  document.addEventListener('input', e => {
    const t = e.target;
    if (t.dataset.win) {
      const [wiz, k] = t.dataset.win.split('|');
      const v = parseFloat(String(t.value).replace(',', '.'));
      state[wiz][k] = isNaN(v) ? 0 : v;
      scheduleWizRefresh(state.view);
      return;
    }
    if (t.id === 'sldTitleIn') {
      state.sld.title = t.value;
      scheduleWizRefresh('sld');
      return;
    }
    if (t.id === 'csTitleIn') {
      state.cablesched.title = t.value;
      scheduleWizRefresh('cablesched');
      return;
    }
    if (t.id === 'wiringTitleIn') {
      state.wiring.title = t.value;
      scheduleWizRefresh('wiring');
      return;
    }
    if (t.id === 'tkpInlineQ') {
      TKP_STATE.q = t.value;
      clearTimeout(tkpSearchTimer);
      const val = t.value.trim();
      const hitsEl = $('#tkpInlineHits');
      if (val.length < 2) {
        TKP_STATE.hits = [];
        if (hitsEl) { hitsEl.hidden = true; hitsEl.innerHTML = ''; }
        return;
      }
      tkpSearchTimer = setTimeout(async () => {
        try {
          const res = await api(`/api/items?q=${encodeURIComponent(val)}&limit=8`);
          TKP_STATE.hits = res.items || [];
          const hBox = $('#tkpInlineHits');
          if (hBox) {
            hBox.hidden = !TKP_STATE.hits.length;
            hBox.innerHTML = renderTkpInlineHitsHtml();
          }
        } catch {}
      }, 140);
      return;
    }
    if (t.id === 'kspecQ' && DLG_CTX) { DLG_CTX.kspecQ = t.value; renderKspecRows(); return; }
    if (t.dataset.pfilter) {
      catPFilter[t.dataset.pfilter] = t.value;
      clearTimeout(searchTimer);
      searchTimer = setTimeout(() => {
        const key = t.dataset.pfilter, pos = t.selectionStart;
        renderCatalog().then(() => {
          const ni = document.querySelector(`[data-pfilter="${key}"]`);
          if (ni) { ni.focus(); try { ni.setSelectionRange(pos, pos); } catch {} }
        });
      }, 150);
      return;
    }
    if (t.dataset.srole != null) {
      const i = Number(t.dataset.srole);
      if (spec[i]) { spec[i].role = t.value; saveJson('spec', spec); }
      return;
    }
    if (t.id === 'dlgQtyIn' && DLG_CTX) {
      DLG_CTX.qty = Math.max(1, parseInt(t.value, 10) || 1);
      return;
    }
    if (['dmProject', 'dmObject', 'dmCustomer', 'dmAuthor'].includes(t.id)) {
      DOC_META = {
        project: $('#dmProject')?.value || '',
        object: $('#dmObject')?.value || '',
        customer: $('#dmCustomer')?.value || '',
        author: $('#dmAuthor')?.value || '',
      };
      try { localStorage.setItem('confrust-doc-meta', JSON.stringify(DOC_META)); } catch {}
      renderDocPreview();
      return;
    }
  });

  document.addEventListener('change', e => {
    const t = e.target;
    if (t.id === 'chkPriced') { state.only_priced = t.checked; state.page = 1; renderCatalog(); return; }
    if (t.id === 'chkHideGone') { state.hide_gone = t.checked; state.page = 1; renderCatalog(); return; }
    if (t.id === 'chkIssues') { state.issues_only = t.checked; state.page = 1; renderCatalog(); return; }
    if (t.id === 'chkCmpDiff') { state.cmpDiffOnly = t.checked; renderCompare(); return; }
    if (t.id === 'catSelAll') {
      const checked = t.checked;
      for (const it of LAST_ITEMS) {
        const k = catSelKey(it);
        if (checked) selectedCatMap.set(k, it);
        else selectedCatMap.delete(k);
      }
      document.querySelectorAll('[data-catsel]').forEach(cb => { cb.checked = checked; });
      document.querySelectorAll('[data-catrow]').forEach(row => row.classList.toggle('selected', checked));
      syncCatSelectAll();
      renderCatBulkBar();
      return;
    }
    if (t.dataset.catsel != null) {
      const it = LAST_ITEMS.find(x => x.id === Number(t.dataset.catsel));
      if (it) {
        const k = catSelKey(it);
        if (t.checked) selectedCatMap.set(k, it);
        else selectedCatMap.delete(k);
        const rowEl = t.closest('[data-catrow]');
        if (rowEl) rowEl.classList.toggle('selected', t.checked);
        syncCatSelectAll();
        renderCatBulkBar();
      }
      return;
    }
    if (t.dataset.migsel != null && LAST_MIGRATE) {
      const i = Number(t.dataset.migsel);
      const r = LAST_MIGRATE.rows?.[i];
      const pick = r?.alts?.[Number(t.value)]?.item;
      const urlSpan = document.querySelector(`[data-migurl="${i}"]`);
      if (urlSpan && pick) urlSpan.innerHTML = siteLinkHtml(pick, { compact: true });
      return;
    }
    if (t.dataset.ssec != null) {
      const i = Number(t.dataset.ssec);
      if (spec[i] && spec[i].sec !== t.value) {
        const nextSec = t.value;
        commitSpecMutation(`Раздел ${spec[i].s} → ${nextSec}`, () => { spec[i].sec = nextSec; });
      }
      return;
    }
    if (t.dataset.bulksel != null && LAST_BULK_ROWS) {
      const i = Number(t.dataset.bulksel);
      const r = LAST_BULK_ROWS[i];
      const opts = r ? [...(r.item ? [r.item] : []), ...(r.alternatives || [])] : [];
      const pick = opts[Number(t.value)];
      const urlSpan = document.querySelector(`[data-bulkurl="${i}"]`);
      if (urlSpan && pick) urlSpan.innerHTML = siteLinkHtml(pick, { compact: true });
      return;
    }
    if (t.dataset.srole != null) {
      const i = Number(t.dataset.srole);
      if (spec[i]) {
        const val = t.value;
        if (roleFocusSnap && roleFocusSnap.idx === i && roleFocusSnap.prevRole !== val) {
          const prevSpec = deepClone(spec);
          prevSpec[i].role = roleFocusSnap.prevRole;
          specUndoStack.push({ spec: prevSpec, grouped: specGrouped, label: `Примечание ${spec[i].s}` });
          if (specUndoStack.length > MAX_UNDO) specUndoStack.shift();
          specRedoStack = [];
          updateUndoButtons();
        }
        spec[i].role = val;
        saveJson('spec', spec);
        roleFocusSnap = null;
      }
      return;
    }
    if (t.id === 'sortSel') { state.sort = t.value; state.page = 1; renderCatalog(); return; }
    if (t.id === 'analogTargetSel') { state.analogs.target_brand = t.value; refreshWizardResults('analogs'); return; }
    if (t.id === 'tkpStageSel' && TKP_STATE.activeId) {
      api(`/api/tkp/${encodeURIComponent(TKP_STATE.activeId)}/meta`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ stage: t.value, user: $('#profName')?.textContent || 'Инженер', role: TKP_STATE.role }) })
        .then(d => { TKP_STATE.detail = d; TKP_STATE.lastRev = d.project.revision; renderTkpDetail(); });
      return;
    }
    if (t.id === 'tkpSecStatusSel' && TKP_STATE.activeId && TKP_STATE.activeSecId) {
      api(`/api/tkp/${encodeURIComponent(TKP_STATE.activeId)}/meta`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ sec_id: TKP_STATE.activeSecId, sec_status: t.value, user: $('#profName')?.textContent || 'Инженер', role: TKP_STATE.role }) })
        .then(d => { TKP_STATE.detail = d; TKP_STATE.lastRev = d.project.revision; renderTkpDetail(); });
      return;
    }
    if (t.dataset.rlo) {
      const k = t.dataset.rlo;
      state.ranges[k] = Object.assign({}, state.ranges[k], { lo: t.value === '' ? null : Number(t.value) });
      if (state.ranges[k].lo == null && state.ranges[k].hi == null) delete state.ranges[k];
      state.page = 1; renderCatalog(); return;
    }
    if (t.dataset.rhi) {
      const k = t.dataset.rhi;
      state.ranges[k] = Object.assign({}, state.ranges[k], { hi: t.value === '' ? null : Number(t.value) });
      if (state.ranges[k].lo == null && state.ranges[k].hi == null) delete state.ranges[k];
      state.page = 1; renderCatalog(); return;
    }
    if (t.dataset.cslen) {
      const v = Math.max(1, Math.min(500, parseFloat(String(t.value).replace(',', '.')) || 25));
      state.cablesched.lengths[t.dataset.cslen] = v;
      refreshWizardResults('cablesched');
      return;
    }
    if (t.dataset.sqty != null) {
      const i = Number(t.dataset.sqty);
      if (spec[i]) {
        const nextQ = Math.max(1, parseInt(t.value, 10) || 1);
        if (nextQ !== spec[i].q) commitSpecMutation(`Кол-во ${spec[i].s} → ${nextQ}`, () => { spec[i].q = nextQ; });
      }
      return;
    }
    if (t.dataset.wchk) {
      const [st, k] = t.dataset.wchk.split('|');
      state[st][k] = t.checked;
      if (k === 'add_lps') renderWizardShell(state.view);
      else refreshWizardResults(state.view);
      return;
    }
    if (t.id === 'dlgQtyIn' && DLG_CTX) {
      DLG_CTX.qty = Math.max(1, parseInt(t.value, 10) || 1);
      renderDetailAccSection();
      return;
    }
  });

  document.addEventListener('focusin', e => {
    const t = e.target;
    if (t.dataset?.srole != null) {
      const i = Number(t.dataset.srole);
      if (spec[i]) roleFocusSnap = { idx: i, prevRole: spec[i].role || '' };
    }
  });

  document.addEventListener('toggle', e => {
    const t = e.target;
    if (t.dataset?.accsec && DLG_CTX) DLG_CTX.openSecs[t.dataset.accsec] = t.open;
  }, true);

  document.addEventListener('keydown', e => {
    const t = e.target;
    if (t.id === 'specPriceInput' && editingPriceIdx != null) {
      if (e.key === 'Enter') { e.preventDefault(); saveInlineSpecPrice(editingPriceIdx); return; }
      if (e.key === 'Escape') { e.preventDefault(); editingPriceIdx = null; renderSpec(); return; }
    }
    if (t.id === 'sfNameInput') {
      if (e.key === 'Enter') { e.preventDefault(); saveCurrentFilterPreset(t.value); return; }
      if (e.key === 'Escape') { e.preventDefault(); sfSaveOpen = false; renderCatalog(); return; }
    }
    if (e.key === 'Escape' && quickPeekKey && !document.querySelector('dialog[open]')) {
      e.preventDefault();
      closeQuickPeek();
      return;
    }
    if (e.code === 'Space' && state.view === 'catalog' && !document.querySelector('dialog[open]')) {
      const ae = document.activeElement;
      const row = ae?.closest ? ae.closest('[data-catrow]') : null;
      const isCtrl = ae && ['INPUT', 'TEXTAREA', 'SELECT', 'BUTTON', 'A'].includes(ae.tagName);
      if (row && (ae === row || !isCtrl)) {
        const it = LAST_ITEMS.find(x => x.id === Number(row.dataset.catrow));
        if (it) { e.preventDefault(); openQuickPeek(it); return; }
      }
    }
    if ((e.key === 'ArrowDown' || e.key === 'ArrowUp') && state.view === 'catalog' && !document.querySelector('dialog[open]')) {
      const ae = document.activeElement;
      if (ae && ae.matches && ae.matches('[data-catrow]')) {
        const rows = [...document.querySelectorAll('[data-catrow]')];
        const idx = rows.indexOf(ae);
        const nextRow = rows[idx + (e.key === 'ArrowDown' ? 1 : -1)];
        if (nextRow) {
          e.preventDefault();
          nextRow.focus();
          if (quickPeekKey) {
            const it = LAST_ITEMS.find(x => x.id === Number(nextRow.dataset.catrow));
            if (it) openQuickPeek(it);
          }
          return;
        }
      }
    }
    if (t.dataset?.win && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
      e.preventDefault();
      const [wiz, key] = t.dataset.win.split('|');
      const baseStep = Number(t.dataset.step) || 1;
      const step = baseStep * (e.shiftKey ? 10 : 1) * (e.key === 'ArrowUp' ? 1 : -1);
      const min = Number(t.dataset.min) || 0;
      const next = Math.max(min, Math.round(((Number(state[wiz][key]) || 0) + step) * 100) / 100);
      state[wiz][key] = next;
      t.value = next;
      scheduleWizRefresh(state.view);
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.code === 'KeyK') { e.preventDefault(); openCmd(); return; }
    const inEditable = ['INPUT', 'TEXTAREA', 'SELECT'].includes(document.activeElement?.tagName) || document.activeElement?.isContentEditable;
    if ((e.ctrlKey || e.metaKey) && !e.altKey && !inEditable) {
      if (e.code === 'KeyZ' && !e.shiftKey) { e.preventDefault(); undoSpec(); return; }
      if ((e.code === 'KeyZ' && e.shiftKey) || e.code === 'KeyY') { e.preventDefault(); redoSpec(); return; }
    }
    if (e.key === '/' && !inEditable) { e.preventDefault(); $('#globalSearch').focus(); return; }
    if (e.key === '[' && !e.ctrlKey && !e.altKey && !inEditable) { e.preventDefault(); $('#sideCollapseBtn')?.click(); return; }
    if (e.key === ']' && !e.ctrlKey && !e.altKey && !inEditable) { e.preventDefault(); $('#specToggle')?.click(); return; }
    if (e.altKey) {
      const map = { Digit0: 'catalog', Digit1: 'signals', Digit2: 'owen_plc', Digit3: 'drive', Digit4: 'board', Digit5: 'cable', Digit6: 'busbar', Digit7: 'cabinet', Digit8: 'calcs', Digit9: 'meter', KeyL: 'eui', KeyB: 'sec', KeyN: 'net', KeyA: 'analogs', KeyG: 'layout', KeyS: 'sld', KeyV: 'avr', KeyE: 'selectivity', KeyJ: 'cablesched', KeyW: 'wiring', KeyO: 'lighting', KeyZ: 'grounding', KeyH: 'heating', KeyK: 'terminals', KeyU: 'ups', KeyX: 'hvac', KeyP: 'tkp', KeyF: 'favs', KeyC: 'cmp' };
      if (map[e.code]) { e.preventDefault(); navigate(map[e.code]); return; }
      if (e.code === 'KeyD') { e.preventDefault(); openProjectDashboard(); return; }
      if (e.code === 'KeyT') { e.preventDefault(); $('#themeBtn').click(); return; }
    }
  });

  window.addEventListener('beforeunload', destroy3dViewer);
  window.addEventListener('hashchange', () => { readHash(); render(); });
  window.addEventListener('storage', () => reloadProfileState());

  async function boot() {
    document.body.classList.toggle('density-compact', state.density === 'compact');
    try {
      if (localStorage.getItem('confrust-side-collapsed') === '1') document.body.classList.add('side-collapsed');
      if (localStorage.getItem('confrust-spec-collapsed') === '1') document.body.classList.add('spec-collapsed');
    } catch {}
    META = await api('/api/meta');
    for (const b of META.brands) BRAND_MAP[b.id] = b;
    for (const c of META.cats) CAT_MAP[c.id] = c;
    $('#brandSub').textContent = `${META.totals.brands} брендов · ${nf.format(META.totals.items)} поз.`;
    const btb = $('#brandsTabBtn'); if (btb) btb.textContent = `Бренды (${META.totals.brands})`;
    const bsc = $('#brandsSideCnt'); if (bsc) bsc.textContent = META.totals.brands;
    const ttc = $('#toolsTabCnt'); if (ttc) ttc.textContent = WIZARDS.length;
    readHash();
    reloadProfileState();
    await refreshWorkspace();
    await render();
  }

  boot().catch(err => {
    $('#mainView').innerHTML = `<div class="panel empty-row">Не удалось загрузить метаданные: ${esc(err.message)}</div>`;
  });
})();
