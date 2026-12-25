# -*- coding: utf-8 -*-
"""Промрукав (promrukav.ru): гофротрубы, металлорукав, лотки, кабель-каналы, коробки, ОКЛ."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'promrukav', 'promrukav_catalog.json.gz')
BRAND = 'u'

CATS_EXTRA = [
    ('u_pipe', 'Промрукав: гофротрубы, трубы, металлорукав'),
    ('u_tray', 'Промрукав: кабельные лотки и аксессуары'),
    ('u_chan', 'Промрукав: кабель-каналы и аксессуары'),
    ('u_box', 'Промрукав: коробки, сальники, крепёж, ОКЛ'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        add(BRAND, rec['c'], rec['s'], rec['n'], rec.get('a') or {},
            u=rec['u'], p=rec.get('p'), st=rec.get('st'))
        n += 1
    return n
