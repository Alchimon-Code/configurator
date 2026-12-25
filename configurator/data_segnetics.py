# -*- coding: utf-8 -*-
"""Segnetics (segnetics.com): контроллеры ОВиК/ИТП (SMH 4, SMH 2Gi, Pixel 2, Matrix, Trim 5, Korsar) и модули FMR."""
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'segnetics', 'modules.json')
BRAND = 'g'

CATS_EXTRA = [
    ('g_plc', 'Segnetics: контроллеры ОВиК/ИТП и модули FMR'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(open(_PATH, encoding='utf-8'))
    n = 0
    for m in data.get('modules', []):
        add(BRAND, m['c'], m['s'], m['n'], m.get('a') or {},
            p=None, st=m.get('st') or 'Цена по запросу', u=m.get('u'))
        n += 1
    return n
