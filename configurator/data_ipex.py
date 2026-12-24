"""IPEX (ipex.pro, ООО ЭЛКОМ, Уфа): линейные распределительные корпуса и аксессуары.

Источник: sources/brands/ipex/products.jsonl (fetch_products.py: страницы /cat/... из sitemap-iblock-21.xml,
таблица «Название / Артикул / Ширина, мм / Высота, мм / Глубина, мм» по каждому исполнению).
Цен на сайте нет («Скоро здесь появится прайс»), в каталоге PDF цен нет -> «Цена по запросу».
Готовые шкафы собираются по составному артикулу (каталог IPEX, стр. 6–10); здесь — комплектующие и каркасы из карточек сайта.
"""
import json
import os
import re

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'ipex', 'products.jsonl')
BRAND = 'x'
SITE = 'https://ipex.pro'

CATS_EXTRA = [
    ('x_cab', 'IPEX: готовые шкафы автоматизации'),
    ('x_frame', 'IPEX: каркасы, цоколи и шасси'),
    ('x_panel', 'IPEX: монтажные, боковые, задние и потолочные панели'),
    ('x_door', 'IPEX: двери'),
    ('x_acc', 'IPEX: комплектующие и аксессуары'),
]

_FRAME = {'Каркасы', 'Цоколи', 'Шасси', 'Соединительные комплекты', 'Сейсмостойкость', 'Шинная система'}
_PANEL = {'Панели монтажные', 'Панели потолочные', 'Панели основания', 'Панели боковые', 'Панели задние',
          'Пластроны', 'Секционирование'}


def _cat(section):
    if section in _FRAME:
        return 'x_frame'
    if section in _PANEL:
        return 'x_panel'
    if section == 'Двери':
        return 'x_door'
    return 'x_acc'


def _mm(v):
    m = re.match(r'^\s*(\d+(?:[.,]\d+)?)', str(v or ''))
    if not m:
        return None
    n = int(round(float(m.group(1).replace(',', '.'))))
    return str(n) if n > 0 else None


def _attrs(r, section):
    a = {'group': section}
    for k in ('w', 'h', 'd'):
        v = _mm(r.get(k))
        if v:
            a[k] = v
    spec = r.get('spec') or ''
    m = re.search(r'Цвет\s+(RAL\s?\d{4})', spec)
    if m:
        a['color'] = m.group(1).replace(' ', '')
    m = re.search(r'\bIP\s?(\d{2})\b', spec)
    if m:
        a['ip'] = 'IP' + m.group(1)
    m = re.search(r'Материал\s+([^,0-9]{3,40})', spec)
    if m:
        a['material'] = m.group(1).strip()
    return a


_CAB = os.path.join(os.path.dirname(_PATH), 'cabinets.json')


def cabinets(add):
    """Готовые шкафы из страниц /autoit/ сайта IPEX; код проверен по составу шкафа."""
    if not os.path.exists(_CAB):
        return 0
    n = 0
    for c in json.load(open(_CAB, encoding='utf-8')):
        add(BRAND, 'x_cab', c['sku'], c['name'],
            {'group': 'Шкафы автоматизации', 'w': str(c['w']), 'h': str(c['h']), 'd': str(c['d']),
             'color': 'RAL7035', 'material': 'Сталь', 'door': c['door']},
            u=c['page'], p=None, st='Цена по запросу', f=None)
        n += 1
    return n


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
        crumbs = r.get('crumbs') or []
        section = crumbs[1] if len(crumbs) > 1 else ''
        cat = _cat(section)
        add(BRAND, cat, sku, name, _attrs(r, section), u=r.get('page') or SITE, p=None,
            st='Цена по запросу', f=None)
        n += 1
    return n
