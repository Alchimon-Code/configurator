#!/usr/bin/env python3
"""Все характеристики карточек КЭАЗ (keaz.ru) в компактном виде для конфигуратора.

Вход:  KEAZ_WORK/catalog_all.jsonl (рабочая выгрузка compact-шага, см. crawl_catalog.py)
Выход: keaz_specs.json:
  keys  — словарь названий характеристик (+ «Описание» для текста карточки)
  vals  — словарь уникальных значений
  cards — {артикул: [ключ, значение, ключ, значение, ...]} (индексы в keys/vals)
Порядок характеристик на карточке сохраняется.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
WORK = os.environ.get('KEAZ_WORK', '/home/user/sources/keaz')
SRC = os.path.join(WORK, 'catalog_all.jsonl')
OUT = os.path.join(HERE, 'keaz_specs.json')
DESC_KEY = 'Описание'


def main():
    keys, kidx, vals, vidx = [], {}, [], {}

    def ki(k):
        if k not in kidx:
            kidx[k] = len(keys)
            keys.append(k)
        return kidx[k]

    def vi(v):
        if v not in vidx:
            vidx[v] = len(vals)
            vals.append(v)
        return vidx[v]

    cards = {}
    n_pairs = 0
    for line in open(SRC, encoding='utf-8'):
        r = json.loads(line)
        flat = []
        seen = set()
        for k, v in r.get('specs', []):
            if k in seen or not v:
                continue
            seen.add(k)
            flat += [ki(k), vi(v)]
        if r.get('desc'):
            flat += [ki(DESC_KEY), vi(r['desc'])]
        if flat:
            cards[r['id']] = flat
            n_pairs += len(flat) // 2
    out = dict(keys=keys, vals=vals, cards=cards)
    json.dump(out, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, separators=(',', ':'))
    print('карточек', len(cards), 'пар', n_pairs, 'ключей', len(keys), 'значений', len(vals),
          'размер', os.path.getsize(OUT), file=sys.stderr)


if __name__ == '__main__':
    main()
