# -*- coding: utf-8 -*-
"""Arlight (arlight.ru): источники питания 12/24В, контроллеры DALI/DMX/0-10В, ЭУИ и светодиодные ленты."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'arlight', 'arlight_catalog.json.gz')
BRAND = 'ar'

CATS_EXTRA = [
    ('ar_psu', 'Arlight: источники питания 12/24/48В'),
    ('ar_ctrl', 'Arlight: диммеры и контроллеры LED'),
    ('ar_eui', 'Arlight: электроустановочные изделия'),
    ('ar_led', 'Arlight: светодиодные ленты'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        p = rec.get('p')
        add(BRAND, rec['c'], rec['s'], rec['n'], rec.get('a') or {},
            u=rec['u'], p=p, st='В наличии' if p is not None else 'Цена по запросу')
        n += 1
    return n
