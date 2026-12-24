"""Shenler (shenler.pro): промежуточные и силовые реле, розетки, модули и принадлежности.

Источник: sources/brands/shenler/products.jsonl (выгрузка fetch_products.py с каталога shenler.pro/catalog/).
Артикул: код модели из названия («Shenler <МОДЕЛЬ>»). На странице поле «Артикул» общее для исполнений
(RKF4CO220LT для RKF4CO220LT и RKF4CO220LTM), поэтому оно не используется. Если модель повторяется
(комплекты с разными колодками, модули на разные напряжения), артикулом становится название после «Shenler»
до запятой.
Параметры реле: серия (со страницы), число контактов, номинальный ток, напряжение катушки — из названия.
Цены: публикуются на сайте; цена 0 на сайте — «Цена по запросу».
Габариты на сайте не публикуются — размеры не заполнены.
Розетки получают пометку, для каких реле подходят («для RFT1CO…» из описания).
"""
import json
import os
import re

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'shenler', 'products.jsonl')
BRAND = 'h'
SITE = 'https://www.shenler.pro'
PHONE = '+7 (495) 135-135-5'

CATS_EXTRA = [
    ('sh_rel', 'Shenler: промежуточные и силовые реле'),
    ('sh_acc', 'Shenler: розетки, модули и принадлежности'),
]
PARAMS_EXTRA = {'sh_rel': ['cnt', 'cur', 'coil'], 'sh_acc': ['group']}

_RE_MODEL = re.compile(r'Shenler\s+([A-Za-z0-9][A-Za-z0-9\-\./]*)')
_RE_FULL = re.compile(r'Shenler\s+(.+)')
_RE_CNT = re.compile(r'(\d)\s?([CСNN][OО])\b')
_RE_CUR = re.compile(r'(\d+(?:[.,]\d+)?)\s?[AАA]\b')
_RE_COIL = re.compile(r'(\d+(?:[-~_.,]\d+)?\s?V(?:AC|DC)(?:/(?:AC|DC))?)')
_RE_FOR = re.compile(r'для\s+([^.;]+)', re.I)


def _articles(recs):
    """артикул = модель из названия; при повторе модели — текст после «Shenler» до запятой."""
    models = []
    for r in recs:
        m = _RE_MODEL.search(r.get('name') or '')
        models.append(m.group(1).rstrip('.,') if m else None)
    counts = {}
    for m in models:
        counts[m] = counts.get(m, 0) + 1
    out = []
    for r, m in zip(recs, models):
        if m and counts[m] == 1:
            out.append(m)
        else:
            f = _RE_FULL.search(r.get('name') or '')
            out.append(f.group(1).split(',')[0].strip() if f else m)
    return out


def _kind(name):
    n = name.lower()
    if 'розетк' in n or 'цоколь' in n:
        return 'sh_acc', 'Розетки'
    if 'модуль' in n or 'rc-фильтр' in n or 'индикатор' in n or 'фиксатор' in n or 'перемычк' in n or 'маркировочн' in n:
        return 'sh_acc', 'Модули и принадлежности'
    return 'sh_rel', None


def _num(s):
    return float(s.replace(',', '.'))


def items(add):
    """add(b, c, s, n, a, **kw) — функция из build.py. Возвращает число добавленных позиций."""
    if not os.path.exists(_PATH):
        return 0
    recs = [json.loads(l) for l in open(_PATH, encoding='utf-8') if l.strip()]
    arts = _articles(recs)
    n = 0
    seen = set()
    for r, art in zip(recs, arts):
        name = (r.get('name') or '').strip()
        if not art or art in seen or not name:
            continue
        seen.add(art)
        cat, group = _kind(name)
        a = {}
        flags = None
        if cat == 'sh_rel':
            m = _RE_CNT.search(name)
            if m:
                a['cnt'] = f'{m.group(1)}{"NO" if m.group(2)[0] in "NN" else "CO"}'
            desc = r.get('description') or ''
            m = _RE_CUR.search(name) or _RE_CUR.search(desc)
            if m:
                a['cur'] = _num(m.group(1))
            ms = _RE_COIL.findall(name) or _RE_COIL.findall(desc)
            if ms:
                a['coil'] = re.sub(r'\s', '', ms[-1])
            if (r.get('specs') or {}).get('Серия'):
                a['series'] = r['specs']['Серия']
            a['group'] = 'Реле'
        else:
            a['group'] = group
            d = (r.get('description') or '')
            f = _RE_FOR.search(d)
            if group == 'Розетки' and f:
                flags = [['info', f'Для реле: {f.group(1).strip()}']]
        price = None
        try:
            p = float(r.get('price') or 0)
            price = int(round(p)) if p > 0 else None
        except (TypeError, ValueError):
            price = None
        st = None if price is not None else 'Цена по запросу'
        add(BRAND, cat, art, name, {k: v for k, v in a.items() if v not in (None, '')},
            u=r.get('src'), p=price, st=st, f=flags)
        n += 1
    return n
