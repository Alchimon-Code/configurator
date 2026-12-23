"""Позиции АКЭЛ ВА57-AKSOL из файла сверки sources/akel/not_added_2026-12-22.csv.

Артикулы и наименования взяты из каталога ВА57-AKSOL (2021 г.), строки которого не попали в конфигуратор.
Расшифровка обозначения ВА57-AKSOL-<Icu>-<код габарита><полюсы 03>[НР|ЭМ|ЭДТ]<In>-<исполнение>:
  • первые цифры после дефиса — код габарита (1 → 100 AF/125 AF, 2 → 250 AF, 4 → 400 AF, 6 → 630 AF, 16 → 1600 AF);
  • «03» — 3 полюса (то же соглашение, что у уже добавленных позиций ВА57-AKSOL НР);
  • СТ — стационарное, ВЦП / ВЗЦ — втычное переднее / заднее подключение.
"""
import csv
import os
import re

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'akel', 'not_added_2026-12-22.csv')
_RX = re.compile(r'ВА57-AKSOL-(\d+)-\s*(\d+)(НР|ЭМ|ЭДТ)(\d+)-(СТ|ВЦП|ВЗЦ)')
_MOUNT = {'СТ': ('С', 'стационарный'), 'ВЦП': ('ВТ', 'втычной, переднее подключение'),
          'ВЗЦ': ('ВТ', 'втычной, заднее подключение')}


def rows():
    """→ список позиций: (артикул, наименование, параметры, стр. каталога, исходное наименование)."""
    if not os.path.exists(_PATH):
        return []
    out = []
    with open(_PATH, encoding='utf-8-sig') as f:
        for r in csv.reader(f, delimiter=';'):
            if len(r) < 4 or not r[0].strip().isdigit():
                continue
            sku, pg, raw = r[0].strip(), r[2].strip(), r[3]
            m = _RX.search(raw)
            if not m:
                continue
            icu, code, trip, cur, ex = m.groups()
            fr = re.search(r'(\d+)AF', raw)
            i_m = re.search(r'In\s*=\s*(\d+)\s*A', raw)
            if not (fr and i_m):
                continue
            poles = 3 if code.endswith('03') else None
            if poles is None:
                continue
            frame_code = code[:-2]
            mnt, mnt_txt = _MOUNT[ex]
            name = (f'Выключатель автоматический в литом корпусе ВА57-AKSOL-{icu}-{code}{trip}{cur}-{ex}, '
                    f'{poles}P, {cur} А, {icu} кА, расцепитель {trip}, {mnt_txt}, АКЭЛ')
            a = {'series': f'ВА57-AKSOL {trip} (АКЭЛ)', 'frame': f'{fr.group(1)}AF', 'poles': f'{poles}P',
                 'cur': int(cur), 'icu': f'{icu} кА', 'trip': trip, 'mount': mnt}
            out.append((sku, name, a, pg, raw, frame_code))
    return out


def items(add, have):
    """add(b, c, s, n, a, **kw) — функция из build.py; have — уже добавленные артикулы."""
    n = 0
    for sku, name, a, pg, raw, _ in rows():
        if sku in have:
            continue
        have.add(sku)
        flags = [('info', 'Позиция из каталога ВА57-AKSOL 2021 г. (стр. %s). Актуальность проверьте по каталогу 2026 г.' % pg)]
        add('a', 'mccb', sku, name, a, d=raw, f=flags, k=None, note=None,
            u='https://ak-el.ru/', pg=pg, inf=None)
        n += 1
    return n
