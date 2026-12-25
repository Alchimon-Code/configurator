# -*- coding: utf-8 -*-
"""НПП «ЭЛЕМЕР» (elemer.ru): датчики давления АИР, термопреобразователи ТСП/ТХА, ИРТ, БК."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'elemer', 'elemer_catalog.json.gz')
BRAND = 'el'

CATS_EXTRA = [
    ('el_kip', 'ЭЛЕМЕР: датчики давления, температуры, КИПиА'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        add(BRAND, 'el_kip', rec['s'], rec['n'], rec.get('a') or {},
            u=rec['u'], p=None, st='Цена по запросу')
        n += 1
    return n
