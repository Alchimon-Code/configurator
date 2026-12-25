"""Shenler (bonpet.tech): промежуточные и силовые реле, розетки (цоколи), фиксаторы, перемычки, маркировка, модули.

Источники:
- sources/brands/shenler/products.jsonl (справочник моделей и цен)
- sources/brands/shenler/bonpet_shenler.json (актуальные цены и ссылки bonpet.tech при наличии)
- Ссылки карточек и контакты ведут на bonpet.tech (https://bonpet.tech/nizkovoltnye-izdeliya/proizvoditel_shenler).

Совместимость розеток (цоколей) и фиксаторов/перемычек/маркировки определяется строго
по физической паре (серия, число контактов / шаг выводов / исполнение):
- RKE/RKE-LS/RKF/JQX/TKB 4CO (14-pin MY4) → только 14-контактные розетки + SK36F/SK36M/SY36S/SK4P
- RKE/RKF/RKF-LTS/JQX/TKB 2CO (8-pin MY2) → только 8-контактные розетки + SK36F/SK36M/SY36S/SK2P
- RFT 1CO (5-pin) → SRU05-E, SRU05-ST, SRT05-ES+SR20L, SRT05-P + SR*
- RFT 2CO (8-pin) → SRU08-E, SRU08-S, SRU08-ST, SRT08-ES+SR20L, SRT08-P + SR*
- R2G1CO* (3.5 мм) → SRC05-E + SR*; R2G1CH*/R2G2CH* (5 мм) → SRC08 / SRB08 + SR*
- RKL 1CO/2CO → STB08-E + ST01CC; RKL 3CO → STB11-E + ST36M3C/ST01CC; RKL 4CO → STB14-E + ST36M4C/ST01CC
- REH / REH-LTS → SEB11-E, SEB11-ES, SEB11-P + SE48M/SE52M
- RUB 3CO → SUB11-E + SU60M/SU3P
- RNC 1CO → SNC05-* + SN20A/SN20B/SN20S/SN64P
- RNC:KIT (комплект с колодкой) → без дублирующих розеток, только SN20A/SN20B/SN20S/SN64P
- RGF → силовое реле без цоколя (монтаж на панель/DIN)
"""
import json
import os
import re

_BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'shenler')
_PATH = os.path.join(_BASE, 'products.jsonl')
_BONPET = os.path.join(_BASE, 'bonpet_shenler.json')
BRAND = 'h'
PREFIX = 'h'
_BONPET_LIST = 'https://bonpet.tech/nizkovoltnye-izdeliya/proizvoditel_shenler'

CATS_EXTRA = [
    ('sh_rel', 'Shenler: промежуточные и силовые реле'),
    ('sh_acc', 'Shenler: модули и индикаторы для реле'),
]
PARAMS_EXTRA = {'sh_rel': ['cnt', 'cur', 'coil'], 'sh_acc': ['group']}

_RE_MODEL = re.compile(r'Shenler\s+([A-Za-z0-9][A-Za-z0-9\-\./+]*)')
_RE_FULL = re.compile(r'Shenler\s+(.+)')
_RE_CNT = re.compile(r'(\d)\s?([CСNN][OО])\b')
_RE_CUR = re.compile(r'(\d+(?:[.,]\d+)?)\s?[AАA]\b')
_RE_COIL = re.compile(r'(\d+(?:[-~_.,]\d+)?\s?V(?:AC|DC)(?:/(?:AC|DC))?)')
_RE_SERIES = re.compile(r'^([A-Z]+)')

_SOCK_PREFIXES = (
    'SNC05', 'SY14', 'SKB', 'SKC', 'SKF', 'STB', 'STF',
    'SYF', 'SRU', 'SRC', 'SRB', 'SRT', 'SEB', 'SUB',
)
_FIX_EXACT = {'SN20S'}

_RNC_COIL_MAP = {
    '005': '5VDC',
    '012': '12VDC',
    '018': '18VDC',
    '024A': '24VAC/DC',
    '024': '24VDC',
    '048': '48VDC',
    '060A': '60VAC/DC',
    '060': '60VDC',
}

# Проверенная таблица совместимости розеток (ключ профиля -> список кодов розеток)
_VERIFIED_SOCKETS = {
    'RKE:4CO': ['SKB14-E', 'SKC14-E', 'SKC14-ST', 'SKF14-E', 'SYF14A-E', 'STF14A', 'SY14-P'],
    'RKE-LS:4CO': ['SKB14-E', 'SKC14-E', 'SKC14-ST', 'SKF14-E', 'SYF14A-E', 'STF14A', 'SY14-P'],
    'RKF:4CO': ['SKB14-E', 'SKC14-E', 'SKC14-ST', 'SKF14-E', 'SYF14A-E', 'STF14A', 'SY14-P'],
    'JQX:4CO': ['SKB14-E', 'SKC14-E', 'SKC14-ST', 'SKF14-E', 'SYF14A-E', 'STF14A', 'SY14-P'],
    'TKB:4CO': ['SKB14-E', 'SKC14-E', 'SKC14-ST', 'SKF14-E', 'SYF14A-E', 'STF14A', 'SY14-P'],
    'RKE:2CO': ['SKB08-E', 'SKC08-E', 'SKF08-E', 'SYF08A-E', 'SYF08A', 'STF08A'],
    'RKF:2CO': ['SKB08-E', 'SKC08-E', 'SKF08-E', 'SYF08A-E', 'SYF08A', 'STF08A'],
    'RKF-LTS:2CO': ['SKB08-E', 'SKC08-E', 'SKF08-E', 'SYF08A-E', 'SYF08A', 'STF08A'],
    'JQX:2CO': ['SKB08-E', 'SKC08-E', 'SKF08-E', 'SYF08A-E', 'SYF08A', 'STF08A'],
    'TKB:2CO': ['SKB08-E', 'SKC08-E', 'SKF08-E', 'SYF08A-E', 'SYF08A', 'STF08A'],
    'RFT:1CO': ['SRU05-E', 'SRU05-ST', 'SRT05-ES+SR20L', 'SRT05-P'],
    'RFT:2CO': ['SRU08-E', 'SRU08-S', 'SRU08-ST', 'SRT08-ES+SR20L', 'SRT08-P'],
    'R2G:1CO': ['SRC05-E'],
    'R2G:CH': ['SRC08-E', 'SRC08-ST', 'SRB08-E', 'SRC08-P'],
    'RKL:12CO': ['STB08-E'],
    'RKL:3CO': ['STB11-E'],
    'RKL:4CO': ['STB14-E'],
    'REH': ['SEB11-E', 'SEB11-ES', 'SEB11-P'],
    'REH-LTS': ['SEB11-E', 'SEB11-ES', 'SEB11-P'],
    'RUB:3CO': ['SUB11-E'],
    'RNC:1CO': ['SNC05-E-A', 'SNC05-S-A', 'SNC05-E-DL', 'SNC05-P'],
    'RNC:KIT': [],
    'RGF': [],
}

# Проверенная таблица совместимости фиксаторов, перемычек и маркировки по сериям
_VERIFIED_FIX = {
    'RKE:4CO': ['SK36F', 'SK36M', 'SY36S', 'SK4P'],
    'RKE-LS:4CO': ['SK36F', 'SK36M', 'SY36S', 'SK4P'],
    'RKF:4CO': ['SK36F', 'SK36M', 'SY36S', 'SK4P'],
    'JQX:4CO': ['SK36F', 'SK36M', 'SY36S', 'SK4P'],
    'TKB:4CO': ['SK36F', 'SK36M', 'SY36S', 'SK4P'],
    'RKE:2CO': ['SK36F', 'SK36M', 'SY36S', 'SK2P'],
    'RKF:2CO': ['SK36F', 'SK36M', 'SY36S', 'SK2P'],
    'RKF-LTS:2CO': ['SK36F', 'SK36M', 'SY36S', 'SK2P'],
    'JQX:2CO': ['SK36F', 'SK36M', 'SY36S', 'SK2P'],
    'TKB:2CO': ['SK36F', 'SK36M', 'SY36S', 'SK2P'],
    'RFT:1CO': ['SR15L', 'SR20T', 'SR25C', 'SR27M', 'SR32M', 'SR1520M', 'SR08B', 'SR08C', 'SR2P'],
    'RFT:2CO': ['SR15L', 'SR20T', 'SR25C', 'SR27M', 'SR32M', 'SR1520M', 'SR08B', 'SR08C', 'SR2P'],
    'R2G:1CO': ['SR15L', 'SR20T', 'SR25C', 'SR27M', 'SR32M', 'SR1520M', 'SR08B', 'SR08C', 'SR2P'],
    'R2G:CH': ['SR15L', 'SR20T', 'SR25C', 'SR27M', 'SR32M', 'SR1520M', 'SR08B', 'SR08C', 'SR2P'],
    'RKL:12CO': ['ST01CC'],
    'RKL:3CO': ['ST36M3C', 'ST01CC'],
    'RKL:4CO': ['ST36M4C', 'ST01CC'],
    'REH': ['SE48M', 'SE52M'],
    'REH-LTS': ['SE48M', 'SE52M'],
    'RUB:3CO': ['SU60M', 'SU3P'],
    'RNC:1CO': ['SN20A', 'SN20B', 'SN20S', 'SN64P'],
    'RNC:KIT': ['SN20A', 'SN20B', 'SN20S', 'SN64P'],
    'RGF': [],
}

_PROFILE_NOTES = {
    'RKE:4CO': '14-pin (MY4 / 55.34): совместимы только 14-контактные розетки и фиксаторы/маркировка SK*/SY36S (сверено с bonpet.tech).',
    'RKE-LS:4CO': '14-pin (MY4 / 55.34): совместимы только 14-контактные розетки и фиксаторы/маркировка SK*/SY36S.',
    'RKF:4CO': '14-pin (MY4 / 55.34): совместимы только 14-контактные розетки и фиксаторы/маркировка SK*/SY36S.',
    'JQX:4CO': '14-pin (MY4): совместимы только 14-контактные розетки и фиксаторы SK*/SY36S.',
    'TKB:4CO': '14-pin (MY4): совместимы только 14-контактные розетки и фиксаторы SK*/SY36S.',
    'RKE:2CO': '8-pin (MY2 / 55.32): совместимы только 8-контактные розетки и фиксаторы/маркировка SK*/SY36S.',
    'RKF:2CO': '8-pin (MY2 / 55.32): совместимы только 8-контактные розетки и фиксаторы/маркировка SK*/SY36S.',
    'RKF-LTS:2CO': '8-pin (MY2 / 55.32): совместимы только 8-контактные розетки и фиксаторы/маркировка SK*/SY36S.',
    'JQX:2CO': '8-pin (MY2): совместимы только 8-контактные розетки и фиксаторы SK*/SY36S.',
    'TKB:2CO': '8-pin (MY2): совместимы только 8-контактные розетки и фиксаторы SK*/SY36S.',
    'RFT:1CO': '5-pin (шаг 5 мм): совместимы только 5-контактные розетки SRU05 / SRT05 и аксессуары SR*.',
    'RFT:2CO': '8-pin (шаг 5 мм): совместимы только 8-контактные розетки SRU08 / SRT08 и аксессуары SR*.',
    'R2G:1CO': 'Исполнение 1CO (шаг 3.5 мм): розетка SRC05-E и аксессуары SR*.',
    'R2G:CH': 'Исполнения 1CH/2CH (шаг 5 мм): розетки SRC08 / SRB08 и аксессуары SR*.',
    'RKL:12CO': '8-pin (LY1 / LY2 / 56.32): розетка STB08-E.',
    'RKL:3CO': '11-pin (LY3): розетка STB11-E и фиксатор ST36M3C.',
    'RKL:4CO': '14-pin (LY4 / 56.34): розетка STB14-E и фиксатор ST36M4C.',
    'REH': '11-pin силовое реле (62.31/32/33): розетки SEB11 и фиксаторы SE*.',
    'REH-LTS': '11-pin силовое реле (62.31/32/33): розетки SEB11 и фиксаторы SE*.',
    'RUB:3CO': '11-pin октальное (60.13 / R15): розетка SUB11-E и аксессуары SU*.',
    'RNC:1CO': 'Ультратонкое 6.2 мм (34.51): розетки SNC05 и перемычки/маркировка SN*.',
    'RNC:KIT': 'Комплект уже включает колодку на DIN-рейку — отдельно доступны перемычки и маркировка.',
    'RGF': 'Силовое реле с монтажом на панель/DIN — розетка не требуется.',
}


def _bonpet_url(art, bp_it=None):
    if bp_it and bp_it.get('url'):
        return bp_it['url']
    if art and re.fullmatch(r'[A-Za-z0-9\-\.+]+', art):
        return f'https://bonpet.tech/product/{art.lower()}'
    return _BONPET_LIST


def _kind(name, art=''):
    n = name.lower()
    au = (art or '').upper()
    if au in _FIX_EXACT:
        return 'fix'
    if 'комплект' in n and 'с колодкой' in n:
        return 'rel'
    if au.startswith(_SOCK_PREFIXES) or 'розетк' in n or 'цоколь' in n or n.startswith('колодк'):
        return 'sock'
    if 'фиксатор' in n or 'перемычк' in n or 'маркировочн' in n or 'клипс' in n or 'держател' in n or 'разъединительн' in n:
        return 'fix'
    if 'модуль' in n or 'rc-фильтр' in n or 'индикатор' in n or 'диодн' in n:
        return 'mod'
    return 'rel'


def _profile_id(series, art, cnt, is_rnc_kit=False):
    au = (art or '').upper()
    ser = (series or '').upper()
    if is_rnc_kit:
        return 'RNC:KIT'
    if ser in ('RKE', 'RKE-LS', 'RKF', 'RKF-LTS', 'JQX', 'TKB'):
        if cnt == '4CO':
            return f'{ser}:4CO'
        if cnt == '2CO':
            return f'{ser}:2CO'
    if ser == 'RFT':
        if cnt == '1CO':
            return 'RFT:1CO'
        if cnt == '2CO':
            return 'RFT:2CO'
    if ser == 'R2G':
        if au.startswith('R2G1CO'):
            return 'R2G:1CO'
        return 'R2G:CH'
    if ser == 'RKL':
        if cnt in ('1CO', '2CO'):
            return 'RKL:12CO'
        if cnt == '3CO':
            return 'RKL:3CO'
        if cnt == '4CO':
            return 'RKL:4CO'
    if ser in ('REH', 'REH-LTS'):
        return ser
    if ser == 'RUB' and cnt == '3CO':
        return 'RUB:3CO'
    if ser == 'RNC':
        return 'RNC:1CO'
    if ser == 'RGF':
        return 'RGF'
    return ser or None


def _cnt_from_name(name):
    m = _RE_CNT.search(name or '')
    if not m:
        return None
    return f'{m.group(1)}{"NO" if m.group(2)[0] in "NN" else "CO"}'


def _prepare():
    """Общие данные из products.jsonl + обогащение ценами и позициями из bonpet_shenler.json."""
    if not os.path.exists(_PATH):
        return []
    recs = [json.loads(l) for l in open(_PATH, encoding='utf-8') if l.strip()]
    bonpet_map = {}
    if os.path.exists(_BONPET):
        bp = json.load(open(_BONPET, encoding='utf-8'))
        for it in bp.get('items', []):
            sku = (it.get('sku') or '').strip()
            if sku:
                bonpet_map[sku.upper()] = it

    models = []
    for r in recs:
        m = _RE_MODEL.search(r.get('name') or '')
        models.append(m.group(1).rstrip('.,') if m else None)
    counts = {}
    for m in models:
        counts[m] = counts.get(m, 0) + 1

    out = []
    seen = set()
    for r, m in zip(recs, models):
        name = (r.get('name') or '').strip()
        if m and counts[m] == 1:
            art = m
        else:
            f = _RE_FULL.search(name)
            art = f.group(1).split(',')[0].strip() if f else m
        if not art or not name or art in seen:
            continue
        seen.add(art)
        bp_it = bonpet_map.get(art.upper())
        r_copy = dict(r)
        if _price(r_copy) is None and bp_it and bp_it.get('price'):
            r_copy['price'] = bp_it['price']
        r_copy['url'] = _bonpet_url(art, bp_it)
        # Удаляем вводящее в заблуждение поле «Напряжение контактов» на shenler.pro (там часто напряжение катушки)
        specs = dict(r_copy.get('specs') or {})
        if specs.get('Напряжение контактов'):
            coil_ms = _RE_COIL.findall(name)
            if coil_ms and str(specs['Напряжение контактов']).strip() in coil_ms[-1]:
                specs.pop('Напряжение контактов', None)
        r_copy['specs'] = specs
        kind = _kind(name, art)
        sm = _RE_SERIES.match(art)
        series = specs.get('Серия') or (sm.group(1) if sm else None)
        is_rnc_kit = ('комплект' in name.lower() and 'с колодкой' in name.lower() and 'RNC' in art.upper())
        cnt = '1CO' if is_rnc_kit else _cnt_from_name(name)
        coil_ovr = None
        if is_rnc_kit:
            mc = re.search(r'RNC1CO(\d{3}A?)', art.upper())
            if mc:
                coil_ovr = _RNC_COIL_MAP.get(mc.group(1))
        pid = _profile_id(series, art, cnt, is_rnc_kit=is_rnc_kit) if kind == 'rel' else None
        out.append({
            'r': r_copy, 'art': art, 'name': name, 'kind': kind,
            'series': series, 'cnt': cnt, 'coil_ovr': coil_ovr, 'pid': pid,
        })

    # Добавляем недостающие позиции из bonpet_shenler.json
    seen_upper = {k.upper() for k in seen}
    for key_u, bp_it in bonpet_map.items():
        if key_u in seen_upper:
            continue
        art = bp_it['sku']
        name = (bp_it.get('name') or '').strip()
        if not art or not name:
            continue
        kind = _kind(name, art)
        sm = _RE_SERIES.match(art)
        series = sm.group(1) if sm else None
        is_rnc_kit = ('комплект' in name.lower() and 'с колодкой' in name.lower() and 'RNC' in art.upper())
        cnt = '1CO' if is_rnc_kit else _cnt_from_name(name)
        coil_ovr = None
        if is_rnc_kit:
            mc = re.search(r'RNC1CO(\d{3}A?)', art.upper())
            if mc:
                coil_ovr = _RNC_COIL_MAP.get(mc.group(1))
        pid = _profile_id(series, art, cnt, is_rnc_kit=is_rnc_kit) if kind == 'rel' else None
        r_new = {'name': name, 'price': bp_it.get('price'), 'url': _bonpet_url(art, bp_it), 'specs': {'Серия': series} if series else {}}
        out.append({
            'r': r_new, 'art': art, 'name': name, 'kind': kind,
            'series': series, 'cnt': cnt, 'coil_ovr': coil_ovr, 'pid': pid,
        })
        seen_upper.add(key_u)

    return out


def _price(r):
    try:
        p = float(r.get('price') or 0)
    except (TypeError, ValueError):
        p = 0
    return int(round(p)) if p > 0 else None


def _relay_attrs(x):
    a = {'group': 'Реле'}
    desc = x['r'].get('description') or ''
    name = x['name']
    if x['cnt']:
        a['cnt'] = x['cnt']
    m = _RE_CUR.search(name) or _RE_CUR.search(desc)
    if m:
        a['cur'] = float(m.group(1).replace(',', '.'))
    if x.get('coil_ovr'):
        a['coil'] = x['coil_ovr']
    else:
        ms = _RE_COIL.findall(name) or _RE_COIL.findall(desc)
        if ms:
            a['coil'] = re.sub(r'\s', '', ms[-1])
    if x['series']:
        a['series'] = x['series']
    return a


def items(add):
    """add(b, c, s, n, a, **kw) — функция из build.py. Возвращает число добавленных позиций."""
    rows = _prepare()
    if not rows:
        return 0
    n = 0
    for x in rows:
        if x['kind'] in ('sock', 'fix'):
            continue  # принадлежности идут в профили реле (см. accessories)
        price = _price(x['r'])
        st = None if price is not None else 'Цена по запросу'
        u = x['r'].get('url') or _BONPET_LIST
        if x['kind'] == 'rel':
            key = f"{PREFIX}:{x['pid']}" if x['pid'] else None
            add(BRAND, 'sh_rel', x['art'], x['name'], _relay_attrs(x),
                u=u, p=price, st=st, f=None, k=key)
        else:
            a = {'group': 'Модули и индикаторы'}
            add(BRAND, 'sh_acc', x['art'], x['name'], a, u=u, p=price, st=st, f=None)
        n += 1
    return n


def accessories(add_acc, prof, convert_profile):
    """Принадлежности и профили реле по проверенной паре (серия, число контактов / шаг выводов)."""
    rows = _prepare()
    if not rows:
        return 0
    acc = {x['art']: x for x in rows if x['kind'] in ('sock', 'fix')}
    for x in acc.values():
        price = _price(x['r'])
        u = x['r'].get('url') or _BONPET_LIST
        add_acc(f"{PREFIX}:{x['art']}", n=x['name'], p=price,
                st=None if price is not None else 'Цена по запросу', u=u)
    pids = sorted({x['pid'] for x in rows if x['kind'] == 'rel' and x['pid']})
    for pid in pids:
        raw_socks = _VERIFIED_SOCKETS.get(pid, [])
        sock_codes = [c for c in raw_socks if c in acc and acc[c]['kind'] == 'sock']
        raw_fix = _VERIFIED_FIX.get(pid, [])
        fix_codes = [c for c in raw_fix if c in acc and acc[c]['kind'] == 'fix']
        sec = []
        if sock_codes:
            sec.append(['Розетки (цоколи)', sock_codes])
        if fix_codes:
            sec.append(['Фиксаторы, перемычки, маркировка', fix_codes])
        note = _PROFILE_NOTES.get(pid) or ('Розетки этой серии не подтверждены; подберите по паспорту реле.' if not sock_codes else 'Проверьте совместимость по паспорту реле.')
        pr = {'sec': sec, 'limits': [], 'rules': [], 'notes': [note]}
        prof[f'{PREFIX}:{pid}'] = convert_profile(PREFIX, pr)
    return len(acc)
