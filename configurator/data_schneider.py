# -*- coding: utf-8 -*-
"""Schneider Electric (schneider-pro.ru, параллельный импорт в РФ): Acti 9, Easy9, TeSys, Compact NSX, ЭУИ."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'schneider', 'schneider_catalog.json.gz')
BRAND = 'se'

CATS_EXTRA = [
    ('se_mod', 'Schneider Electric: Acti 9, Easy9, TeSys, NSX'),
    ('se_eui', 'Schneider Electric: розетки, рамки и прочее'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        p = rec.get('p')
        add(BRAND, rec['c'], rec['s'], rec['n'], rec.get('a') or {},
            u=rec['u'], p=p, st='Под заказ (парал. импорт)' if p is not None else 'Цена по запросу')
        n += 1
    return n
