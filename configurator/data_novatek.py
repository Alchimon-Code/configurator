# -*- coding: utf-8 -*-
"""Новатек-Электро (novatek-electro.ru): реле напряжения РН, УБЗ, ОМ, ПЭФ, РЭВ, ТР, ЩАП."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'novatek', 'novatek_catalog.json.gz')
BRAND = 'nv'

CATS_EXTRA = [
    ('nv_rel', 'Новатек-Электро: реле РН, УБЗ, ОМ, ПЭФ, РЭВ'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        add(BRAND, 'nv_rel', rec['s'], rec['n'], rec.get('a') or {},
            u=rec['u'], p=rec.get('p'), st=rec.get('st'))
        n += 1
    return n
