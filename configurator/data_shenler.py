"""Shenler (shenler.pro): промежуточные и силовые реле, розетки (цоколи), фиксаторы, перемычки, маркировка, модули.

Источники: sources/brands/shenler/products.jsonl (карточки каталога) и sources/brands/shenler/sockets.json
(совместимые розетки со страниц реле: поле «Тип используемой розетки»).

Артикул: код модели из названия («Shenler <МОДЕЛЬ>»). Поле «Артикул» на странице общее для исполнений,
поэтому не используется. При повторе модели артикулом становится текст после «Shenler» до запятой.

Реле: серия, число контактов, номинальный ток, напряжение катушки — из названия.
Аксессуары реле (розетки, фиксаторы, перемычки, маркировка) — не отдельные позиции, а принадлежности
профиля реле (как у КЭАЗ и EKF): реле выбирает их в блоке «Принадлежности».
Розетки: если на странице реле указана розетка — она совместима. Для остальных реле той же серии
розетки подбираются по серии и помечаются как «подобрано по серии, уточните».
Модули и индикаторы (AMD-*, RC-фильтры) — отдельная категория, в профили не входят.
Цены: публикуются на сайте; цена 0 — «Цена по запросу». Габариты на сайте не публикуются.
"""
import json
import os
import re

_BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'shenler')
_PATH = os.path.join(_BASE, 'products.jsonl')
_SOCK = os.path.join(_BASE, 'sockets.json')
BRAND = 'h'
PREFIX = 'h'

CATS_EXTRA = [
    ('sh_rel', 'Shenler: промежуточные и силовые реле'),
    ('sh_acc', 'Shenler: модули и индикаторы для реле'),
]
PARAMS_EXTRA = {'sh_rel': ['cnt', 'cur', 'coil'], 'sh_acc': ['group']}

_RE_MODEL = re.compile(r'Shenler\s+([A-Za-z0-9][A-Za-z0-9\-\./]*)')
_RE_FULL = re.compile(r'Shenler\s+(.+)')
_RE_CNT = re.compile(r'(\d)\s?([CСNN][OО])\b')
_RE_CUR = re.compile(r'(\d+(?:[.,]\d+)?)\s?[AАA]\b')
_RE_COIL = re.compile(r'(\d+(?:[-~_.,]\d+)?\s?V(?:AC|DC)(?:/(?:AC|DC))?)')
_RE_SERIES = re.compile(r'^([A-Z]+)')


def _kind(name):
    n = name.lower()
    if 'розетк' in n or 'цоколь' in n:
        return 'sock'
    if 'фиксатор' in n or 'перемычк' in n or 'маркировочн' in n:
        return 'fix'
    if 'модуль' in n or 'rc-фильтр' in n or 'индикатор' in n:
        return 'mod'
    return 'rel'


def _prepare():
    """Общие данные для позиций и принадлежностей: артикул, вид, серия, розетки со страницы реле."""
    if not os.path.exists(_PATH):
        return []
    recs = [json.loads(l) for l in open(_PATH, encoding='utf-8') if l.strip()]
    models = []
    for r in recs:
        m = _RE_MODEL.search(r.get('name') or '')
        models.append(m.group(1).rstrip('.,') if m else None)
    counts = {}
    for m in models:
        counts[m] = counts.get(m, 0) + 1
    socks = json.load(open(_SOCK, encoding='utf-8')) if os.path.exists(_SOCK) else {}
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
        kind = _kind(name)
        sm = _RE_SERIES.match(art)
        series = (r.get('specs') or {}).get('Серия') or (sm.group(1) if sm else None)
        out.append({'r': r, 'art': art, 'name': name, 'kind': kind, 'series': series,
                    'socks': socks.get(r.get('src'), []) if kind == 'rel' else []})
    return out


def _series_sockets(rows):
    """серия → розетки, известные по страницам реле этой серии."""
    out = {}
    for x in rows:
        if x['kind'] == 'rel' and x['socks'] and x['series']:
            out.setdefault(x['series'], set()).update(x['socks'])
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
    m = _RE_CNT.search(name)
    if m:
        a['cnt'] = f'{m.group(1)}{"NO" if m.group(2)[0] in "NN" else "CO"}'
    m = _RE_CUR.search(name) or _RE_CUR.search(desc)
    if m:
        a['cur'] = float(m.group(1).replace(',', '.'))
    ms = _RE_COIL.findall(name) or _RE_COIL.findall(desc)
    if ms:
        a['coil'] = re.sub(r'\s', '', ms[-1])
    if (x['r'].get('specs') or {}).get('Серия'):
        a['series'] = x['r']['specs']['Серия']
    return a


def items(add):
    """add(b, c, s, n, a, **kw) — функция из build.py. Возвращает число добавленных позиций."""
    rows = _prepare()
    if not rows:
        return 0
    sser = _series_sockets(rows)
    n = 0
    for x in rows:
        if x['kind'] in ('sock', 'fix'):
            continue  # принадлежности идут в профили реле (см. accessories)
        price = _price(x['r'])
        st = None if price is not None else 'Цена по запросу'
        if x['kind'] == 'rel':
            key = f"{PREFIX}:{x['series']}" if x['series'] else None
            add(BRAND, 'sh_rel', x['art'], x['name'], _relay_attrs(x),
                u=x['r'].get('src'), p=price, st=st, f=None, k=key)
        else:
            a = {'group': 'Модули и индикаторы'}
            d = x['r'].get('description') or ''
            add(BRAND, 'sh_acc', x['art'], x['name'], a, u=x['r'].get('src'), p=price, st=st, f=None)
        n += 1
    return n


def accessories(add_acc, prof, convert_profile):
    """Принадлежности и профили реле. add_acc(key, **kw) и prof — из build.py; convert_profile — из build.py.
    Профиль создаётся для каждой серии реле: розетки серии (если известны со страниц реле) и общие
    фиксаторы, перемычки и маркировка. Возвращает число принадлежностей."""
    rows = _prepare()
    if not rows:
        return 0
    sser = _series_sockets(rows)
    acc = {x['art']: x for x in rows if x['kind'] in ('sock', 'fix')}
    for x in acc.values():
        price = _price(x['r'])
        add_acc(f"{PREFIX}:{x['art']}", n=x['name'], p=price,
                st=None if price is not None else 'Цена по запросу', u=x['r'].get('src'))
    fix_codes = sorted(k for k, v in acc.items() if v['kind'] == 'fix')
    series_all = sorted({x['series'] for x in rows if x['kind'] == 'rel' and x['series']})
    for series in series_all:
        sock_codes = sorted(c for c in sser.get(series, set()) if c in acc and acc[c]['kind'] == 'sock')
        sec = []
        if sock_codes:
            sec.append(['Розетки (цоколи)', sock_codes])
        if fix_codes:
            sec.append(['Фиксаторы, перемычки, маркировка', fix_codes])
        pr = {'sec': sec, 'limits': [], 'rules': [],
              'notes': ['Розетки взяты со страниц реле этой серии; проверьте совместимость с конкретной моделью.']
              if sock_codes else ['Розетки этой серии на сайте не указаны; подберите по паспорту реле.']}
        prof[f'{PREFIX}:{series}'] = convert_profile(PREFIX, pr)
    return len(acc)
