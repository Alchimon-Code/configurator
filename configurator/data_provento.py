"""Provento (Провенто): вся номенклатура по прайс-листу provento-electro.ru (/upload/price.xlsx, цена с 01.12.2026, с НДС).

Источник: sources/brands/provento_el/price_items.json (разбор price_parse.py).
Разделы прайса: 3–7 — корпуса и шкафы; 1–2 — клеммы, реле, ИБП, микроклимат; 8–10 — крепёж, принадлежности, фурнитура.
Габариты (высота, ширина, глубина) для серий M и S берутся из кода корпуса по техническому каталогу (catalog_codes.json):
код 800×1000×250 мм — это MED 80.100.25. Для 19-дюймовых серий размеры — по странице каталога.
Позиции, выведенные из ассортимента, показываются с предупреждением и артикулом замены из прайса.
"""
import json
import os

_HERE = os.path.dirname(os.path.abspath(__file__))
_PRICE = os.path.join(_HERE, '..', 'sources', 'brands', 'provento_el', 'price_items.json')
_CODES = os.path.join(_HERE, '..', 'sources', 'brands', 'provento_el', 'catalog_codes.json')
PRICE_URL = 'https://www.provento-electro.ru/upload/price.xlsx'
CATALOG_PDF = 'https://www.ros-electric.ru/upload/provento%20ros-electric.ru.pdf'

CATS_EXTRA = [
    ('p_cab', 'Шкафы и корпуса Провенто'),
    ('p_el', 'Клеммы, реле, ИБП и микроклимат Провенто'),
    ('p_acc', 'Принадлежности и фурнитура Провенто'),
]

PARAMS_EXTRA = {
    'p_cab': ['h', 'w', 'd'],
    'p_el': ['group'],
    'p_acc': ['group'],
}

_SECTION_CAT = {
    '1': 'p_el', '2': 'p_el',
    '3': 'p_cab', '4': 'p_cab', '5': 'p_cab', '6': 'p_cab', '7': 'p_cab',
    '8': 'p_acc', '9': 'p_acc', '10': 'p_acc',
}
_SECTION_NAME = {'p_cab': 'Корпуса и шкафы', 'p_el': 'Клеммы, реле, ИБП, микроклимат', 'p_acc': 'Принадлежности и фурнитура'}


def _num(v):
    try:
        return int(v)
    except (TypeError, ValueError):
        return None


def items(add):
    """add(b, c, s, n, a, **kw) — функция из build.py. Возвращает число добавленных позиций."""
    if not os.path.exists(_PRICE):
        return 0
    codes = json.load(open(_CODES, encoding='utf-8')) if os.path.exists(_CODES) else {}
    rows = json.load(open(_PRICE, encoding='utf-8'))
    n = 0
    seen = set()
    for r in rows:
        art = r['art']
        if art in seen:
            continue
        seen.add(art)
        sec = (r.get('sec') or '').split('.')[0].strip()
        cat = _SECTION_CAT.get(sec, 'p_acc')
        a = {'group': _SECTION_NAME[cat]}
        flags = []
        dims = codes.get(art)
        # размеры из кода проверены по таблицам каталога только для серий M и S;
        # для 19-дюймовых стоек и крейтов (IBS, IPV и др.) первое число — количество юнитов U
        if dims and cat == 'p_cab' and art[:1] in ('M', 'S'):
            a.update({'h': str(dims['H']), 'w': str(dims['W']), 'd': str(dims['D'])})
        elif dims and cat == 'p_cab' and art.startswith('IBS '):
            # 19-дюймовый крейт: первое число — высота в юнитах U (1U = 44,45 мм), ширина 482,6 мм (код 48), глубина — как в коде
            u = int(art.split()[1].split('.')[0])
            a.update({'h': str(round(u * 44.45)), 'w': '483', 'd': str(dims['D'])})
        price = _num(r.get('new'))
        note = (r.get('note') or '').strip()
        st = None
        if note:
            flags.append(['warn', f'Прайс-лист: {note}.'])
        if price is None:
            st = 'Цена по запросу'
        page = dims and dims.get('page')
        url = f'{CATALOG_PDF}#page={page}' if page else PRICE_URL
        add('p', cat, art, r['name'], a, u=url, p=price, st=st, f=flags or None)
        n += 1
    return n
