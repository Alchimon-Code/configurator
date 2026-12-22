#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Парсер каталога ВА57 (BA57_04.2026-с): таблицы заказа, стр. 53-58 PDF.
Позиции: ВА57(ТС|ТД)<frame>-<Icu><НР|ТР|ЭМ|ВН><cur> <poles>СТ [АП|АЗП].
Аксессуары: стр. 57-58 (код, обозначение, описание).
Конфликт каталога: 109637 указан дважды — стр. 54 (ВА57ТС800-100НР800 3СТ)
и стр. 56 (ВА57ТС160-50ЭМ160 3СТ, блок 109635-109638). Принят вариант стр. 56."""
import json, re

SRC = '/home/user/repo/sources/akel/new/BA57_04.2026-с.txt'
OUT = '/home/user/repo/sources/akel/ba57_04_items.json'

lines = open(SRC, encoding='utf-8').read().splitlines()
pages, cur = {}, None
for ln in lines:
    m = re.match(r'=== PAGE (\d+) ===', ln)
    if m:
        cur = int(m.group(1)); pages[cur] = []
    elif cur is not None:
        pages[cur].append(ln)

CODE = re.compile(r'^\d{6}$')
LAT = str.maketrans({'A': 'А', 'B': 'В', 'C': 'С', 'E': 'Е', 'H': 'Н',
                     'M': 'М', 'O': 'О', 'P': 'Р', 'T': 'Т', 'X': 'Х'})

def fix(n):
    return ' '.join((w.translate(LAT) if re.search(r'[А-Яа-я]', w)
                     and re.search(r'[A-Za-z]', w) else w) for w in n.split(' '))

NAME = re.compile(r'^ВА57(ТС|ТД)(\d{2,4})-(?:(\d{2,3})(НР|ТР|ЭМ|ТМ|ЭБ|МР)|(ВН))(\d{1,4}(?:,\d)?)\s*([134])(?:СТ|CT)(?:\s+(АП|АЗП))?$')

items, accs, warnings = {}, [], []
for pg in range(53, 59):
    ls = [l.strip() for l in pages.get(pg, [])]
    i = 0
    while i < len(ls):
        if not CODE.match(ls[i]):
            i += 1; continue
        code = ls[i]
        j = i + 1
        while j < len(ls) and not ls[j]:
            j += 1
        raw = ls[j] if j < len(ls) else ''
        name = fix(raw) if pg <= 56 else raw  # аксессуарам оставляем латиницу AC/DC, как в сборке
        if pg <= 56:  # позиции ВА57
            m = NAME.match(name)
            if not m:
                warnings.append(f'p{pg} {code}: не разобрано: {name!r}')
                i += 1; continue
            kind, frame, icu, trip, vn, cur_, pole, suf = m.groups()
            trip = trip or vn
            rec = dict(s=code, pg=pg, src='BA57_04.2026-с', n=name, kind=kind,
                       frame=int(frame), icu=int(icu) if icu else None, trip=trip,
                       cur=float(cur_.replace(',', '.')) if ',' in cur_ else int(cur_),
                       poles={'1': '1P', '3': '3P', '4': '4P'}[pole],
                       mount='СТ', suf=suf)
            if code in items:
                warnings.append(f'p{pg} {code}: дубль, было {items[code]["n"]!r}, стало {name!r}')
                if items[code]['pg'] > pg:  # ранняя страница важнее
                    items[code] = rec
            else:
                items[code] = rec
            i = j + 1
        else:  # аксессуары: код, обозначение, описание
            k = j + 1
            while k < len(ls) and not ls[k]:
                k += 1
            desc = ls[k] if k < len(ls) else ''
            accs.append(dict(s=code, pg=pg, src='BA57_04.2026-с', n=name, desc=desc))
            i = k + 1

# конфликт 109637: стр. 56 (ЭМ160, блок 109635-109638) принят; стр. 54 — опечатка каталога
if '109637' in items and items['109637']['n'] != 'ВА57ТС160-50ЭМ160 3СТ':
    warnings.append('109637: принят вариант стр. 56 (ВА57ТС160-50ЭМ160 3СТ); '
                    'стр. 54 (ВА57ТС800-100НР800 3СТ) — дубль в каталоге, уточните у поставщика')
    items['109637'] = dict(s='109637', pg=56, src='BA57_04.2026-с', n='ВА57ТС160-50ЭМ160 3СТ',
                           kind='ТС', frame=160, icu=50, trip='ЭМ', cur=160, poles='3P',
                           mount='СТ', suf=None)

print(f'позиций: {len(items)}, аксессуаров: {len(accs)}')
for w in warnings:
    print('WARN:', w)
json.dump({'items': list(items.values()), 'acc': accs, 'warnings': warnings},
          open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('->', OUT)
