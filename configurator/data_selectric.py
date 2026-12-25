"""Selectric (selectric.ru): карточки товаров с сайта.

Источник: sources/brands/selectric_products.jsonl (fetch_cards.py: h1, блок «Код», «Цена:», пары характеристик).
Артикул — «Код» с карточки. У ~1 650 карточек (в основном электродвигатели) кода и цены на сайте нет:
тогда артикул — модель из названия, позиция помечена, цена «Цена по запросу».
Габариты — «Габариты (WxHxD), мм» (мм). Цена — с сайта, если опубликована.
Категории: автоматы (литые/воздушные), ИБП и ПЧ — по типам карточек сайта; остальное — по разделу.
"""
import json
import os
import re

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'selectric_products.jsonl')
BRAND = 'l'
SITE = 'https://selectric.ru'

CATS_EXTRA = [
    ('l_motor', 'Selectric: электродвигатели'),
    ('l_rp', 'Selectric: релейная защита, датчики и мониторинг'),
    ('l_other', 'Selectric: прочее (ПО, кабели, шлюзы)'),
]

_DIMS = re.compile(r'(\d+(?:[.,]\d+)?)\s*[xх×]\s*(\d+(?:[.,]\d+)?)(?:\s*[xх×]\s*(\d+(?:[.,]\d+)?))?')


def _num(v):
    try:
        return float(str(v).replace(' ', '').replace(',', '.'))
    except (TypeError, ValueError):
        return None


def _category(name, url):
    n = name or ''
    u = url or ''
    if n.startswith('Автоматический выключатель в литом') or 'avtomaticheskiy-vyklyuchatel-v-litom' in u:
        return 'mccb'
    if n.startswith('Воздушный автоматический') or 'vozdushnyy-avtomaticheskiy' in u:
        return 'acb'
    if n.startswith('ИБП') or n.startswith('Преобразователь частоты') or n.startswith('Устройство плавного пуска'):
        return 'psu' if n.startswith('ИБП') else 'l_motor'
    if n.startswith('Электродвигатель'):
        return 'l_motor'
    if n.startswith('Низковольтные комплектные') or n.startswith('Шкаф'):
        return 'enc'
    if n.startswith('Многофункциональный измерительный'):
        return 'meas'
    if re.match(r'(Реле|Датчик|Сенсор|Температурный|Распределенный|Распределённый)', n):
        return 'l_rp'
    return 'l_other'


def _model(name):
    m = re.search(r'Selectric\s+(\S+)', name or '')
    return m.group(1) if m else None


_SER_FRAME = re.compile(r'Selectric\s+(SGP-(?:MCZ|MC|AC))-(\d{2,4})', re.I)


def _attrs(r, cat):
    ch = r.get('chars') or {}
    name = r.get('name') or ''
    a = {}
    if cat == 'l_motor':
        if name.startswith('Преобразователь частоты'):
            a['group'] = 'Преобразователи частоты'
        elif name.startswith('Устройство плавного пуска'):
            a['group'] = 'Устройства плавного пуска'
        elif name.startswith('Электродвигатель'):
            a['group'] = 'Электродвигатели'
    if cat in ('mccb', 'acb'):
        m_sf = _SER_FRAME.search(name)
        if m_sf:
            a['series'] = f'{m_sf.group(1).upper()} (Selectric)'
            a['frame'] = f'{m_sf.group(2)}AF'
    poles = ch.get('Количество полюсов')
    if poles:
        a['poles'] = f'{str(poles).strip()}P'
    cur = _num(ch.get('Номинальный ток, A'))
    if cur is not None:
        a['cur'] = cur
    icu = _num(ch.get('Уровень отключающей способности Icu, при AC 400В, kA'))
    if icu is not None:
        a['icu'] = f'{icu:g} кА'
    typ = ch.get('Тип расцепителя')
    if typ:
        a['trip'] = str(typ).strip()
    m = _DIMS.search(ch.get('Габариты (WxHxD), мм') or '')
    if m:
        a['w'] = str(int(round(float(m.group(1).replace(',', '.')))))
        a['h'] = str(int(round(float(m.group(2).replace(',', '.')))))
        if m.group(3):
            a['d'] = str(int(round(float(m.group(3).replace(',', '.')))))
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
        name = (r.get('name') or '').strip()
        url = r.get('url') or ''
        code = (r.get('code') or '').strip()
        flags = None
        if code:
            sku = code
        else:
            sku = _model(name)
            if not sku:
                continue
            flags = [['info', 'Артикул на сайте не указан: в позицию взята модель из названия. Цена по запросу.']]
        if sku in seen:
            continue
        seen.add(sku)
        cat = _category(name, url)
        price = r.get('price')
        try:
            price = int(round(float(price))) if price not in (None, '', 0) else None
        except (TypeError, ValueError):
            price = None
        add(BRAND, cat, sku, name, _attrs(r, cat), u=url, p=price,
            st=None if price is not None else 'Цена по запросу', f=flags)
        n += 1
    return n
