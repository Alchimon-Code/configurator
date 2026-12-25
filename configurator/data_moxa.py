# -*- coding: utf-8 -*-
"""Moxa (moxa.ru): промышленный Ethernet EDS/PT/SFP, серверы NPort, шлюзы MGate, модули ioLogik."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'moxa', 'moxa_catalog.json.gz')
BRAND = 'mx'

CATS_EXTRA = [
    ('mx_eth', 'Moxa: пром. Ethernet EDS / PT / SFP'),
    ('mx_com', 'Moxa: NPort, MGate, ioLogik, конвертеры'),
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
