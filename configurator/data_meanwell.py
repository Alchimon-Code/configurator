# -*- coding: utf-8 -*-
"""Mean Well (mean-well.ru): промышленные БП на DIN-рейку, DC-UPS, LRS/RSP и LED HLG/ELG."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'meanwell', 'meanwell_catalog.json.gz')
BRAND = 'mw'

CATS_EXTRA = [
    ('mw_din', 'Mean Well: БП на DIN-рейку и DC-UPS'),
    ('mw_psu', 'Mean Well: БП LRS/RSP и LED HLG/ELG'),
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
