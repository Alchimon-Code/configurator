"""Provento (Провенто): корпуса и шкафы — по артикулам технического каталога; аксессуары — с сайта provento-electro.ru.

Корпуса и шкафы: sources/brands/provento_el/catalog_codes.json (артикулы и размеры из каталога, см. catalog_codes.py).
Каждая строка каталога (артикул с размерами) — отдельная позиция. Цены по размерам на сайте нет: «Цена по запросу».
Аксессуары: sources/brands/provento_el/cards.jsonl (выгрузка crawl_provento.py). У них на сайте нет артикулов,
поэтому поле артикула пока содержит адрес карточки — проверяйте по каталогу.
"""
import json
import os

_HERE = os.path.dirname(os.path.abspath(__file__))
_CARDS = os.path.join(_HERE, '..', 'sources', 'brands', 'provento_el', 'cards.jsonl')
_CODES = os.path.join(_HERE, '..', 'sources', 'brands', 'provento_el', 'catalog_codes.json')
CATALOG_PDF = 'https://www.ros-electric.ru/upload/provento%20ros-electric.ru.pdf'

CATS_EXTRA = [
    ('p_cab', 'Шкафы и корпуса Провенто'),
    ('p_acc', 'Аксессуары и прочее Провенто'),
]

PARAMS_EXTRA = {
    'p_cab': ['h', 'w', 'd'],
    'p_acc': ['group'],
}


def _cabinets(add, seen):
    if not os.path.exists(_CODES):
        return 0
    codes = json.load(open(_CODES, encoding='utf-8'))
    n = 0
    for code, r in codes.items():
        if code in seen:
            continue
        seen.add(code)
        fam = code.split()[0]
        a = {'h': str(r['H']), 'w': str(r['W']), 'd': str(r['D']), 'family': fam}
        name = f"Корпус электротехнический Провенто {code}, {r['H']}×{r['W']}×{r['D']} мм"
        add('p', 'p_cab', code, name, a, u=f"{CATALOG_PDF}#page={r['page']}", p=None,
            st='Цена по запросу',
            f=[['info', f"Артикул и размеры — по техническому каталогу Провенто, стр. {r['page']}. Цену уточняйте у производителя."]])
        n += 1
    return n


def items(add):
    """add(b, c, s, n, a, **kw) — функция из build.py. Возвращает число добавленных позиций."""
    seen = set()
    n = _cabinets(add, seen)
    if not os.path.exists(_CARDS):
        return n
    for line in open(_CARDS, encoding='utf-8'):
        card = json.loads(line)
        slug = card['slug']
        if 'shkaf' in slug or slug.startswith('korpus') or 'korpus' in slug:
            continue  # корпуса и шкафы берём из каталога по артикулам
        s = slug[:120]
        if s in seen:
            continue
        seen.add(s)
        name = card['name'] or slug
        add('p', 'p_acc', s, name, {'group': 'Аксессуар / прочее'}, u=card['url'], p=card.get('price'),
            st='Цена по запросу' if card.get('price') is None else None,
            f=[['warn', 'Артикул на сайте не указан: в конфигураторе показан адрес карточки. Уточните артикул по каталогу.']])
        n += 1
    return n
