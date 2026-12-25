# -*- coding: utf-8 -*-
"""Меандр (meandr.ru): УЗМ, РКН, РКФ, РНПП, АВР/МАВР, УЗДП, реле времени/тока/МРП, БП."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'meandr', 'meandr_catalog.json.gz')
BRAND = 'z'

CATS_EXTRA = [
    ('z_prot', 'Меандр: УЗМ, РКН, РКФ, АВР, УЗДП'),
    ('z_relay', 'Меандр: реле времени, тока, МРП, БП'),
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
