# -*- coding: utf-8 -*-
"""Энергомера (energomera.ru): счётчики электроэнергии CE101/CE102/CE207/CE301/CE307/CE308/CE68xx."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'energomera', 'energomera_catalog.json.gz')
BRAND = 'q'

CATS_EXTRA = [
    ('q_meter', 'Энергомера: счётчики электроэнергии CE'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        add(BRAND, 'q_meter', rec['s'], rec['n'], rec.get('a') or {},
            u=rec['u'], p=None, st='Цена по запросу')
        n += 1
    return n
