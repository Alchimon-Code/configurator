# -*- coding: utf-8 -*-
"""Delta Electronics (deltronics.ru): ПЛК DVP/AS, HMI DOP-100, ПЧ VFD/MS300/CP2000, БП CliQ/Chrome."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'delta', 'delta_catalog.json.gz')
BRAND = 'dl'

CATS_EXTRA = [
    ('dl_plc', 'Delta Electronics: ПЛК DVP/AS, HMI DOP, модули'),
    ('dl_drv', 'Delta Electronics: ПЧ VFD/MS300 и БП DIN'),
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
