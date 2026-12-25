# -*- coding: utf-8 -*-
"""НВП «Болид» (bolid.ru): контроллеры С2000/М3000, ИБП РИП-12/24, АПС, СКУД, ШПС."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'bolid', 'bolid_catalog.json.gz')
BRAND = 'bl'

CATS_EXTRA = [
    ('bl_orion', 'Болид: контроллеры С2000, АПС, СКУД, М3000'),
    ('bl_rip', 'Болид: ИБП РИП-12/24, датчики, шкафы ШПС'),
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
