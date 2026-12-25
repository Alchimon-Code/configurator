# -*- coding: utf-8 -*-
"""НПК «РЭЛСИБ» (relsib.com): датчики температуры/влажности, регуляторы, регистраторы EClerk."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'relsib', 'relsib_catalog.json.gz')
BRAND = 'rs'

CATS_EXTRA = [
    ('rs_kip', 'РЭЛСИБ: датчики, регуляторы, регистраторы EClerk'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        p = rec.get('p')
        add(BRAND, 'rs_kip', rec['s'], rec['n'], rec.get('a') or {},
            u=rec['u'], p=p, st='Цена по запросу' if p is None else 'В наличии')
        n += 1
    return n
