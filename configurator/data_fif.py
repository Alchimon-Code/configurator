# -*- coding: utf-8 -*-
"""Евроавтоматика F&F (fif.by): реле времени, напряжения, фаз, таймеры, АВР, импульсные реле, БП."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'fif', 'fif_catalog.json.gz')
BRAND = 'j'

CATS_EXTRA = [
    ('j_auto', 'Евроавтоматика F&F: реле, таймеры, АВР и автоматика'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        add(BRAND, 'j_auto', rec['s'], rec['n'], rec.get('a') or {},
            u=rec['u'], p=rec.get('p'), st=rec.get('st') or 'Цена по запросу')
        n += 1
    return n
