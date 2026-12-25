# -*- coding: utf-8 -*-
"""PERCo (perco.ru): турникеты, электронные проходные, контроллеры СКУД, считыватели и замки."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'perco', 'perco_catalog.json.gz')
BRAND = 'pc'

CATS_EXTRA = [
    ('pc_skud', 'PERCo: СКУД, турникеты, контроллеры'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        p = rec.get('p')
        add(BRAND, 'pc_skud', rec['s'], rec['n'], rec.get('a') or {},
            u=rec['u'], p=p, st='В наличии' if p is not None else 'Цена по запросу')
        n += 1
    return n
