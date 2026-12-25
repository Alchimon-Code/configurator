"""DKC (dkc.ru, АО «ДКС»): карточки товаров с официального сайта.

Источник: sources/brands/dkc/products.jsonl (выгрузка fetch_products.py: JSON-LD + таблица характеристик).
Размеры — из характеристик карточки «Высота, мм», «Ширина, мм», «Глубина, мм» (уже в мм).
Цены на сайте скрыты («Цена по запросу») — все позиции «Цена по запросу».
Разделы — по верхнему уровню хлебных крошек сайта.
"""
import json
import os
import re

_IP_RE = re.compile(r'\bIP\s*(\d{2})\b', re.I)
_RAL_RE = re.compile(r'\bRAL\s*(\d{4})\b', re.I)

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'dkc', 'products.jsonl')
BRAND = 'c'
SITE = 'https://www.dkc.ru'

# верхний раздел сайта → раздел конфигуратора
SECTION = {
    'Оборудование низкого и среднего напряжения': 'dk_lv',
    'Системы электропроводки и маркировки': 'dk_wire',
    'Взрывозащищённое оборудование': 'dk_ex',
    'Система контроля микроклимата «RAM klima»': 'dk_ram',
    'Электроустановочные изделия': 'dk_sock',
    'Корпусные решения для автоматизации': 'dk_enc',
    'Система организации рабочих мест': 'dk_work',
    'Системы молниезащиты и заземления': 'dk_ground',
    'Огнестойкие системы защиты кабеля': 'dk_fire',
    'Источники бесперебойного питания': 'dk_ups',
    'Металлические кабельные каналы': 'dk_wire',
}
CATS_EXTRA = [
    ('dk_lv', 'DKC: оборудование низкого и среднего напряжения'),
    ('dk_wire', 'DKC: электропроводка и маркировка'),
    ('dk_ex', 'DKC: взрывозащищённое оборудование'),
    ('dk_ram', 'DKC: контроль микроклимата RAM klima'),
    ('dk_sock', 'DKC: электроустановочные изделия'),
    ('dk_enc', 'DKC: корпусные решения и шкафы'),
    ('dk_work', 'DKC: организация рабочих мест'),
    ('dk_ground', 'DKC: молниезащита и заземление'),
    ('dk_fire', 'DKC: огнестойкие системы кабеля'),
    ('dk_ups', 'DKC: источники бесперебойного питания'),
    ('dk_other', 'DKC: прочее'),
]
PARAMS_EXTRA = {c: ['h', 'w', 'd'] for c, _ in CATS_EXTRA}
_DIM = {'Высота': 'h', 'Ширина': 'w', 'Глубина': 'd'}


def _sec(r):
    crumbs = r.get('crumbs') or []
    top = crumbs[0] if crumbs else ''
    if top in SECTION:
        return SECTION[top]
    if (r.get('category') or '').lower().startswith('корпус') or 'шкаф' in (r.get('name') or '').lower():
        return 'dk_enc'
    return 'dk_other'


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
        art = (r.get('sku') or '').strip()
        name = (r.get('name') or '').strip()
        if not art or not name or art in seen:
            continue
        seen.add(art)
        crumbs = r.get('crumbs') or []
        sub = crumbs[1].replace('\xa0', ' ').strip() if len(crumbs) > 2 else (r.get('category') or '').replace('\xa0', ' ').strip()
        a = {}
        if sub:
            a['group'] = sub
        dims = r.get('dims') or {}
        for k, key in _DIM.items():
            v = dims.get(k)
            if v:
                a[key] = str(int(round(float(v))))
        mip = _IP_RE.search(name)
        if mip:
            a['ip'] = 'IP' + mip.group(1)
        mral = _RAL_RE.search(name)
        if mral:
            a['color'] = 'RAL' + mral.group(1)
        add(BRAND, _sec(r), art, name, a, u=r.get('url') or r.get('src'), p=None, st='Цена по запросу', f=None)
        n += 1
    return n
