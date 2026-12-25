# -*- coding: utf-8 -*-
"""Kyland (kyland.com.ru): промышленные Ethernet-коммутаторы SICOM, Opal, KIEN, серверы KPS, SFP."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'kyland', 'kyland_catalog.json.gz')
BRAND = 'ky'

CATS_EXTRA = [
    ('ky_eth', 'Kyland: пром. Ethernet SICOM, Opal, KIEN, KPS'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        p = rec.get('p')
        add(BRAND, 'ky_eth', rec['s'], rec['n'], rec.get('a') or {},
            u=rec['u'], p=p, st='В наличии' if p is not None else 'Цена по запросу')
        n += 1
    return n
