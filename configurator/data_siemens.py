# -*- coding: utf-8 -*-
"""Siemens (siemens-pro.ru, параллельный импорт в РФ): SIMATIC S7-1200/1500, ET 200SP, LOGO!, HMI, SINAMICS, SITOP, SIRIUS."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'siemens', 'siemens_catalog.json.gz')
BRAND = 'si'

CATS_EXTRA = [
    ('si_plc', 'Siemens: SIMATIC S7-1200/1500, LOGO!, HMI'),
    ('si_drv', 'Siemens: SINAMICS V20/G120, SITOP, SIRIUS'),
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
