# -*- coding: utf-8 -*-
"""ИЦ «Энергосервис» (enip2.ru): ЭНИП-2, ЭНМВ-1, ЭНМИ, ЭНКС-3, ЭНКМ-3, шкафы телемеханики ЭНТМ."""
import gzip
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'energoservis', 'energoservis_catalog.json.gz')
BRAND = 'es'

CATS_EXTRA = [
    ('es_tm', 'Энергосервис: ЭНИП-2, ЭНМВ, ЭНКС, телемеханика'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        p = rec.get('p')
        add(BRAND, 'es_tm', rec['s'], rec['n'], rec.get('a') or {},
            u=rec['u'], p=p, st='Цена по запросу' if p is None else 'В наличии')
        n += 1
    return n
