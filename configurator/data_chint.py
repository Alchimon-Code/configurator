"""CHINT (ensmas.ru / chint.ru, CHINT Россия): карточки товаров.

Источник: sources/brands/chint/products.jsonl (fetch_products.py: JSON-LD Product + additionalProperty).
Раздел назначения — по адресу каталога (silovye/modulnye/differentsialnye/dvigatel/signalizatsii/...)
и по названию (реле, контакторы). Размеры — «Габаритные и установочные размеры (ШхВхГ), мм».
Цена — с сайта (offers.price), если опубликована; иначе «Цена по запросу».
"""
import json
import os
import re

import route

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'chint', 'products.jsonl')
BRAND = 'n'
SITE = 'https://chint.ru'

CATS_EXTRA = [
    ('n_other', 'Chint: прочее'),
    ('n_ctl', 'Chint: сигнальная и управляющая арматура'),
]

_DIMS = re.compile(r'(\d+(?:[.,]\d+)?)\s*[xх×]\s*(\d+(?:[.,]\d+)?)(?:\s*[xх×]\s*(\d+(?:[.,]\d+)?))?')


def _num(v):
    try:
        return float(str(v).replace(' ', '').replace(',', '.'))
    except (TypeError, ValueError):
        return None


def _category(path, name):
    p = '/'.join(path).lower()
    last = path[-2] if len(path) > 1 else ''
    if re.match(r'^(УЗИП|ОПН|Ограничитель перенапряж)', name, re.I) or 'uzip' in p:
        return 'surge'
    if re.match(r'^(Реле|Программируемое реле|Реле электротепл|ТЕПЛОВОЕ РЕЛЕ|Тепловое реле)', name, re.I):
        return 'relay'
    if route.KM_RE.match(name):
        return 'km'
    if 'izmeritel' in p:
        return 'meas'
    if 'shkaf' in p:
        return 'enc'
    if 'osvetit' in p:
        return 'i_light'
    if 'differentsialn' in p:
        return 'avdt' if 'avtomaticheskie' in last else 'uzo'
    if 'dvigatel' in p:
        return 'mcb'
    if 'modulnye_apparaty_raspredeleniya' in p and 'avtomaticheskie' in p:
        return 'mcb'
    if 'silovye' in p:
        return 'acb' if 'vozdush' in p else 'mccb'
    if 'kompensatsii' in p:
        return 'psu'
    if 'signalizatsii' in p or 'avtomaticheskogo_vvoda' in p:
        return 'n_ctl'
    if 'modulnye_pereklyuchateli' in p or 'vyklyuchateli' in p or 'rubilnik' in p:
        return 'vn'
    return 'n_other'


def _attrs(r, cat):
    pr = r.get('props') or {}
    a = {}
    if cat in ('meas', 'psu', 'n_ctl', 'n_other') and pr.get('Тип изделия'):
        a['group'] = str(pr['Тип изделия']).strip()
    poles = pr.get('Общее количество полюсов') or pr.get('Количество полюсов')
    if poles:
        a['poles'] = f'{str(poles).strip()}P'
    cur = _num(pr.get('Номинальный ток, А'))
    if cur is not None:
        a['cur'] = cur
    icu = _num(pr.get('Номинальная отключающая способность по IEC 60947-2, кА'))
    if icu is not None:
        a['icu'] = f'{icu:g} кА'
    curve = pr.get('Характеристика срабатывания (кривая тока)')
    if curve:
        a['curve'] = str(curve).strip()
    elif cat in ('mcb', 'avdt'):
        mc = re.search(r'х-ка\s*([BCDKZ])\b|\(([BCDKZ])\)', r.get('name') or '', re.I)
        if mc:
            a['curve'] = (mc.group(1) or mc.group(2)).upper()
    if 'cur' not in a and cat in ('mcb', 'avdt', 'uzo', 'mccb', 'acb', 'vn', 'km'):
        mcur = re.search(r'(?<!\d)(\d+(?:[.,]\d+)?)\s*[АA]\b', r.get('name') or '')
        if mcur:
            cv = float(mcur.group(1).replace(',', '.'))
            if 0 < cv <= 6300:
                a['cur'] = int(cv) if cv.is_integer() else cv
    leak = _num(pr.get('Номинальный ток утечки, А'))
    if leak is not None:
        a['leak'] = int(round(leak * 1000)) if leak < 1 else int(round(leak))
    typ = pr.get('Тип по току утечки')
    if typ:
        a['type'] = str(typ).strip()
    dims = pr.get('Габаритные и установочные размеры (ШхВхГ), мм') or pr.get('Габаритные размеры (ШхВ), мм')
    m = _DIMS.search(str(dims or ''))
    if m:
        a['w'] = str(int(round(float(m.group(1).replace(',', '.')))))
        a['h'] = str(int(round(float(m.group(2).replace(',', '.')))))
        if m.group(3):
            a['d'] = str(int(round(float(m.group(3).replace(',', '.')))))
    if pr.get('Серия'):
        a['series'] = str(pr['Серия']).strip()
    if cat == 'relay':
        a = route._from_name(r.get('name') or '', a)
    return {k: v for k, v in a.items() if v not in (None, '')}


def items(add):
    """add(b, c, s, n, a, **kw) — функция из build.py. Возвращает число добавленных позиций."""
    if not os.path.exists(_PATH):
        return 0
    n = 0
    seen = set()
    for line in open(_PATH, encoding='utf-8'):
        try:
            r = json.loads(line)
        except Exception:
            continue
        sku = (r.get('sku') or '').strip()
        name = (r.get('name') or '').strip()
        if not sku or not name or sku in seen:
            continue
        seen.add(sku)
        cat = _category(r.get('path') or [], name)
        price = r.get('price')
        try:
            price = int(round(float(price))) if price not in (None, '', 0) else None
        except (TypeError, ValueError):
            price = None
        add(BRAND, cat, sku, name, _attrs(r, cat), u=r.get('url'), p=price,
            st=None if price is not None else 'Цена по запросу', f=None)
        n += 1
    return n
