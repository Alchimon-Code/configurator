# -*- coding: utf-8 -*-
"""Werkel (werkel.ru): розетки, выключатели, умный дом, рамки 1–5 постов и модульная автоматика."""
import gzip
import json
import os
import re

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'werkel', 'werkel_catalog.json.gz')
BRAND = 'wk'

CATS_EXTRA = [
    ('wk_mech', 'Werkel: розетки, выключатели, умный дом'),
    ('wk_frame', 'Werkel: рамки 1–5 постов'),
    ('wk_mod', 'Werkel: модульная автоматика'),
]


def _clean_name(n):
    n = re.sub(r'^(WL\d{2}-[A-Z0-9-]+)\s+\1\s*[/\-:]?\s*', '', n, flags=re.I)
    n = re.sub(r'^(WL\d{2}-[A-Z0-9-]+)\s+', '', n, flags=re.I)
    return n.strip()


def _fix_attrs(c, n, a):
    out = dict(a or {})
    if c == 'wk_frame':
        m = re.search(r'на\s*(\d)\s*пост', n, re.I)
        if m:
            out['group'] = f'Рамка {m.group(1)} пост'
        if 'color' not in out:
            nl = n.lower()
            for kw, lbl in [('белый','Белый'),('черный','Черный'),('чёрный','Черный'),('графит','Графит'),('айвори','Айвори'),('шампань','Шампань'),('серебр','Серебро'),('золот','Золото'),('бронз','Бронза'),('хром','Хром'),('никель','Никель')]:
                if kw in nl:
                    out['color'] = lbl
                    break
    return out


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(gzip.open(_PATH, 'rt', encoding='utf-8'))
    n = 0
    for rec in data.get('items') or []:
        p = rec.get('p')
        nm = _clean_name(rec['n'])
        add(BRAND, rec['c'], rec['s'], nm, _fix_attrs(rec['c'], nm, rec.get('a')),
            u=rec['u'], p=p, st='В наличии' if p is not None else 'Цена по запросу')
        n += 1
    return n
