#!/usr/bin/env python3
"""Сжатие выгрузки keaz.ru (catalog_all.jsonl) в keaz_full.json для сборки конфигуратора.

Оставляем только то, что нужно для поиска, фильтров и карточки:
  s — артикул (он же номер товара в адресе карточки), n — название,
  c — индекс пути каталога в таблице cats (хлебные крошки без «Продукция»),
  a — параметры для фильтров. Ссылка на карточку строится из s.
Полные характеристики и описания остаются в рабочей выгрузке и в HTML не попадают.
"""
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
WORK = os.environ.get('KEAZ_WORK', '/home/user/sources/keaz')
SRC = os.path.join(WORK, 'catalog_all.jsonl')
OUT = os.path.join(HERE, 'keaz_full.json')

# название характеристики на сайте -> поле параметра в конфигураторе
MAP = [
    ('cur', ['Номинальный ток In (А)', 'Номинальный ток (А)', 'Номинальный рабочий ток Ie (А)']),
    ('poles', ['Количество полюсов']),
    ('icu', ['Предельная коммутационная способность переменного тока Icu при 400АС (кА)',
             'Предельная коммутационная способность переменного тока Icu (кА)',
             'Предельная отключающая способность Icn (кА)']),
    ('leak', ['Номинальный отключающий дифференциальный ток (мА)', 'Номинальный отключающий дифференциальный ток I∆n (мА)']),
    ('curve', ['Характеристика срабатывания', 'Тип характеристики срабатывания']),
    ('type', ['Тип УЗО', 'Тип дифференциального тока']),
]


def clean_num(v):
    v = v.replace('\xa0', ' ').replace(' ', '').replace(',', '.')
    m = re.match(r'^\d+(\.\d+)?$', v)
    if not m:
        return None
    return int(float(v)) if float(v).is_integer() else float(v)


def main():
    seen = {}
    cats = []
    cidx = {}
    for line in open(SRC, encoding='utf-8'):
        r = json.loads(line)
        sp = {}
        for k, v in r.get('specs', []):
            sp.setdefault(k, v)
        a = {}
        for field, names in MAP:
            for nm in names:
                if nm in sp:
                    val = sp[nm].strip()
                    if field in ('cur', 'poles', 'leak'):
                        num = clean_num(val)
                        if num is not None:
                            a[field] = num
                    elif field == 'icu':
                        num = clean_num(re.sub(r'[^\d,.\s]', '', val))
                        if num is not None:
                            a[field] = f'{num} кА'
                    else:
                        a[field] = val
                    break
        cpath = [p.strip() for p in r.get('category', '').split(' / ') if p.strip()]
        if cpath and cpath[0] == 'Продукция':
            cpath = cpath[1:]
        cp = ' / '.join(cpath)
        if cp not in cidx:
            cidx[cp] = len(cats)
            cats.append(cp)
        rec = dict(s=r['id'], n=r['name'] or '', c=cidx[cp], a=a)
        seen[r['id']] = rec
    out = sorted(seen.values(), key=lambda x: int(x['s']))
    json.dump(dict(cats=cats, items=out), open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, separators=(',', ':'))
    print('позиций', len(out), 'размер', os.path.getsize(OUT), file=sys.stderr)


if __name__ == '__main__':
    main()
