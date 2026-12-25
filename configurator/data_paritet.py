# -*- coding: utf-8 -*-
"""Паритет (paritet.su): контрольные кабели, КИП/RS-485, комбинированные и пожарные кабели РФ."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'paritet', 'paritet_catalog.json.gz')
BRAND = 'f'

CATS_EXTRA = [
    ('c_ctrl', 'Контрольные, КИП, RS-485 и пожарные кабели (РФ)'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        add(BRAND, 'c_ctrl', rec['s'], rec['n'], rec.get('a') or {}, u=rec['u'], p=None, st='Цена по запросу')
        n += 1
    return n
