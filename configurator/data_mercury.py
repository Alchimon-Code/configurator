# -*- coding: utf-8 -*-
"""Меркурий / Инкотекс (incotexcom.ru): счётчики электроэнергии Меркурий 150/200/201/206/230/231/234/236/238."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'mercury', 'mercury_catalog.json.gz')
BRAND = 'mr'

CATS_EXTRA = [
    ('mr_meter', 'Меркурий (Инкотекс): счётчики электроэнергии'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        add(BRAND, 'mr_meter', rec['s'], rec['n'], rec.get('a') or {},
            u=rec['u'], p=None, st='Цена по запросу')
        n += 1
    return n
