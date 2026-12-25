# -*- coding: utf-8 -*-
"""Regul (Прософт-Системы): контроллеры R500, R400, R100, R200 и модули ввода-вывода."""
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'regul', 'modules.json')
BRAND = 'r'

CATS_EXTRA = [
    ('r_plc', 'Regul: контроллеры, ЦПУ, питание и шасси'),
    ('r_io', 'Regul: модули ввода-вывода R500 / R200'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(open(_PATH, encoding='utf-8'))
    n = 0
    for m in data.get('modules', []):
        st = m.get('st') or 'Цена по запросу'
        fl = m.get('f') or None
        add(BRAND, m['c'], m['s'], m['n'], m.get('a') or {},
            p=None, st=st, u=m.get('u'), f=fl)
        n += 1
    return n
