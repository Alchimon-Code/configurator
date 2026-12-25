# -*- coding: utf-8 -*-
"""КВТ (kvt.su): наконечники ТМЛ/ТМЛс/ТМ/ТА/ТАМ/НКИ/НВИ/НШВИ и гильзы ГМЛ/ГА/ГАМ."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'kvt', 'kvt_catalog.json.gz')
BRAND = 't'

CATS_EXTRA = [
    ('c_lug', 'КВТ: наконечники ТМЛ/ТА/НШВИ, гильзы, арматура'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        add(BRAND, 'c_lug', rec['s'], rec['n'], rec.get('a') or {}, u=rec['u'], p=None, st='Цена по запросу')
        n += 1
    return n
