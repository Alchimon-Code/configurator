# -*- coding: utf-8 -*-
"""RUBEZH (products.rubezh.ru): АСПС R3, ОС, СОУЭ Sonar, ИБП ИВЭПР и СКУД Strazh."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'rubezh', 'rubezh_catalog.json.gz')
BRAND = 'rb'

CATS_EXTRA = [
    ('rb_aps', 'Рубеж: АСПС R3, ОС, СОУЭ, ИБП'),
    ('rb_skud', 'Рубеж: СКУД Strazh и доступ'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        p = rec.get('p')
        add(BRAND, rec['c'], rec['s'], rec['n'], rec.get('a') or {},
            u=rec['u'], p=p, st='В наличии' if p is not None else 'Цена по запросу')
        n += 1
    return n
