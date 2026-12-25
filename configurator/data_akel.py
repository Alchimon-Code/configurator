import os
"""Разбор каталогов АКЭЛ (PDF из sources/akel) в позиции конфигуратора.

Всё, что можно, читается из PDF по координатам; ручные таблицы аксессуаров
проверяются в build.py на наличие каждого артикула в тексте каталога.
"""
import importlib.util
import json
import re
import collections
import sys

_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, '..', 'sources', 'akel'))
sys.path.insert(0, _HERE)
from vanorm import norm  # noqa: E402
from grid import rows as grid_rows  # noqa: E402

SRC = os.path.join(_HERE, '..', 'sources', 'akel') + os.sep
AK = 'https://ak-el.ru/upload/pdf/'
URL = {
    'nhl': AK + 'BA47%20N-H-L%2012.2026-%D1%81.pdf',
    'aks': AK + 'BA47_AKSOL_10.2026-%D1%81.pdf',
    'va': AK + '%D0%92%D0%9055-PRO_12.2026.pdf',
    'mcd': AK + '%D0%92%D0%9047%20MC-D%2007.2026-%D1%81.pdf',
}
PDF = {
    'nhl': SRC + 'nhl_12.2026.pdf',
    'aks': SRC + 'aksol_10.2026.pdf',
    'va': SRC + 'va55pro_12.2026.pdf',
    'mcd': SRC + 'mcd_07.2026.pdf',
}
DOCS = {}


def pdfs_available():
    return importlib.util.find_spec('pymupdf') is not None and all(os.path.exists(p) for p in PDF.values())


def _get_doc(src):
    if src not in DOCS:
        import pymupdf
        DOCS[src] = pymupdf.open(PDF[src])
    return DOCS[src]


ITEMS = []


def add(cat, sku, name, params, src, page, flags=None, profile=None, inferred=False, printed=None):
    ITEMS.append(dict(b='akel', c=cat, s=sku, n=name, a=params, src=src, pg=page,
                      f=list(flags or []), k=profile, inf=inferred, pr=printed))


def words(src, page):
    return _get_doc(src)[page - 1].get_text('words')


def column(src, page, x, tol=14, pat=r'\d{5,9}|-', ymin=0, ymax=1e9):
    ws = [w for w in words(src, page)
          if re.fullmatch(pat, w[4]) and abs((w[0] + w[2]) / 2 - x) < tol and ymin <= w[1] <= ymax]
    ws.sort(key=lambda w: w[1])
    out = []
    for w in ws:  # двойная печать одного и того же слова в той же строке
        if out and abs(out[-1][1] - w[1]) < 3 and out[-1][0] == w[4]:
            continue
        out.append((w[4], w[1]))
    return [c for c, _ in out]


# ---------------------------------------------------------------- ВА55-PRO
def va55():
    keys = json.load(open(os.path.join(_HERE, '..', 'audit', 'va_catalog_keys.json')))
    rows = json.load(open(SRC + 'va_12.json'))
    frame = {'203': '250AF', '204': '250AF', '603': '630AF', '604': '630AF',
             '1603': '1600AF', '1604': '1600AF'}
    names = collections.defaultdict(list)
    for r in rows:
        names[r['sku']].append((r['page'], r['name']))

    # исправление явных ошибок каталога в ключах (см. флаги ниже)
    fixed = {}
    for (icu, code, trip, mak, cur, mnt), m in keys:
        for sku, pages in m.items():
            t = trip
            if sku in ('208882', '208883', '208884', '208885') and trip == 'ЭБ':
                continue  # на стр. 28 названы «ЭБ», это ЭГ (есть отдельный ключ со стр. 73)
            if sku in ('208553', '208554', '208555'):
                t = 'ЭМ'  # стр. 48 — таблица ЭМ, названия напечатаны «ЭБ»
            if sku == '208758' and code == '603':
                continue  # на стр. 31 603ЭБМ400 = 208744, 208758 — это 4P
            if sku == '281434':
                cur = 220  # строка «220 А», в названии опечатка «ЭМР250»
            key = (icu, code, t, mak, cur, mnt)
            fixed.setdefault(key, {})[sku] = pages

    flags = {
        '205603': [('warn', 'Артикул выбивается из ряда (по соседним ожидался бы 208603). Проверьте у АКЭЛ.')],
        '208553': [('info', 'В названии в каталоге напечатано «ЭБ», хотя это таблица расцепителя ЭМ.')],
        '208554': [('info', 'В названии в каталоге напечатано «ЭБ», хотя это таблица расцепителя ЭМ.')],
        '208555': [('info', 'В названии в каталоге напечатано «ЭБ», хотя это таблица расцепителя ЭМ.')],
        '208758': [('info', 'На стр. 73 (и на стр. 31 каталога 07.2026) этот артикул напечатан ещё и у '
                            '603ЭБМ400; на стр. 31 каталога 12.2026 у 3P указан 208744.')],
        '208744': [('warn', 'В каталоге 07.2026 и на стр. 73 каталога 12.2026 у этой позиции напечатан 208758 — '
                            'это артикул 4P.')],
        '281406': [('info', 'В таблице заказа 690 В каталога 12.2026 в колонке тока напечатано 125 А, в названии — '
                            'ТМД160 (125 А уже занят артикулом 281405). Принято 160 А.')],
        '281434': [('info', 'В каталоге 12.2026 в названии напечатано «ЭМР250», в строке таблицы — 220 А. '
                            'Принято 220 А: так в каталоге 07.2026 и во всём ряду ЭМР (25…220 А).')],
    }
    for s in ('208882', '208883', '208884', '208885'):
        flags[s] = [('info', 'На стр. 28 (таблица ЭГ) этот артикул назван «ЭБ».')]

    for (icu, code, trip, mak, cur, mnt), m in sorted(fixed.items(), key=lambda kv: str(kv[0])):
        fr = frame[code]
        poles = '3P' if code.endswith('3') else '4P'
        if icu == '55':
            kA = '55 кА / 690 В'
        elif icu:
            kA = f'{icu} кА'
        else:
            kA = '—'
        for sku, pages in m.items():
            cand = []
            for pg, nm in names[sku]:
                n = norm(nm)
                if code in n and (trip in n or sku in flags):
                    cand.append((pg, nm))
            if not cand:
                cand = names[sku]
            page = cand[0][0]
            name = cand[0][1]
            out, printed = sku, None
            if sku == '281454':
                name = f'ВА55-55(690В)-604ЭБ{cur}-С-PRO'
                if int(cur) == 630:   # в каталоге 07.2026 у 630 А был свой артикул
                    out, printed = '281455', '281454'
            if sku == '281434':
                name = name.replace('ЭМР250', 'ЭМР220')
            if sku == '208744':
                printed = '208758'
            if sku in ('208882', '208883', '208884', '208885'):
                name = f'ВА55-85 203ЭГ{cur}-С-PRO'
                page = 73
            if sku == '208758':
                name, page = 'ВА55-65 604ЭБМ400-С-PRO', 31
            fl = list(flags.get(sku, []))
            if out == '281455':
                fl.append(('err', 'В каталоге 12.2026 здесь напечатан 281454 — это артикул 400 А. 281455 взят '
                                  'из каталога 07.2026 (там так обозначен 630 А) — подтвердите у АКЭЛ до заказа.'))
            elif sku == '281454':
                fl.append(('warn', 'В каталоге 12.2026 артикул 281454 напечатан и у 630 А. В каталоге 07.2026 '
                                   'у 630 А был 281455.'))
            if sku == '208504' and fr == '1600AF':
                fl.append(('err', 'Этот же артикул напечатан у 630AF 603ТМ400 — вероятная опечатка (по соседним '
                                  '1603ЭБ1250 — 208605 и ЭБ1600 — 208606 ожидался бы 208604, это моё '
                                  'предположение). Не заказывать без подтверждения АКЭЛ.'))
            if sku == '208504' and fr == '630AF':
                fl.append(('warn', 'Тот же артикул напечатан и у 1600AF 1603ЭБ1000 (65 кА).'))
            if sku == '208606' and fr == '1600AF':
                fl.append(('warn', 'Тот же артикул напечатан и у 250AF 203РМП40 (50 кА).'))
            elif sku == '208606':
                fl.append(('err', 'Этот же артикул напечатан у 1600AF 1603ЭБ1600 — вероятная опечатка (по соседним '
                                  'РМП40 208739–208741 ожидался бы 208738, это моё предположение). '
                                  'Не заказывать без подтверждения АКЭЛ.'))
            add('va55', out, name,
                {'frame': fr, 'icu': kA, 'poles': poles, 'trip': trip,
                 'mak': 'МАК' if mak else 'без МАК', 'mount': mnt, 'cur': cur},
                'va', page, fl,
                profile=f'va|{fr}|{poles}|{trip}|{int(mak)}|{cur if fr == "1600AF" else 0}', printed=printed)


# ---------------------------------------------------------------- MCB-N/H/L
def mcb_nhl():
    data = json.load(open(SRC + 'nhl_mcb.json'))
    ser = {5: ('N', '6 кА'), 6: ('N', '6 кА'), 8: ('H', '10 кА'), 9: ('H', '10 кА'),
           11: ('L', '10 кА'), 12: ('L', '10 кА'), 19: ('N-DC', '6 кА'), 21: ('H-DC', '10 кА')}
    for r in data:
        s, ka = ser[r['page']]
        cur = int(r['cur']) if float(r['cur']).is_integer() else r['cur']
        add('mcb', r['sku'], f'ВА47 MCB-{s} {r["poles"]} {r["curve"]} {cur} А ({ka})',
            {'series': f'{s} {ka}', 'poles': r['poles'], 'curve': r['curve'], 'cur': cur},
            'nhl', r['page'], profile=f'mcb|{r["poles"]}')


# ---------------------------------------------------------------- AKSOL MCB
def aksol():
    data = json.load(open(SRC + 'aksol_mcb.json'))
    ka = {'N': '10 кА', 'H': '10 кА', 'L': '15 кА'}
    label = {'N': 'N (AC) 10 кА', 'H': 'H (AC) 10 кА', 'L': 'L (AC) 15 кА',
             'DC': 'H (DC)', 'UC': 'UC'}
    model = {'N': 'MCB-N-AKSOL', 'H': 'MCB-H-AKSOL', 'L': 'MCB-L-AKSOL',
             'DC': 'MCB-H-AKSOL (DC)', 'UC': 'MCB-H-AKSOL (UC)'}
    for r in data:
        s = r['series']
        fl = []
        if s in ('DC', 'UC'):
            kk = '10 кА' if r['poles'] in ('1P', '2P') else '5 кА (10 кА — спецзаказ)'
        else:
            kk = ka[s]
        sku = r['sku']
        fix = sku == '473206' and r['poles'] == '3P' and r['curve'] == 'B'
        if fix:
            sku = '472306'
            fl.append(('err', 'В каталоге напечатано 473206 (выпадает из ряда). 472306 — по ряду, '
                              'не напечатан: проверьте у АКЭЛ перед заказом.'))
        add('aksol', sku, f'ВА47 {model[s]} {r["poles"]} {r["curve"]} {r["cur"]} А',
            {'series': label[s], 'poles': r['poles'], 'curve': r['curve'], 'cur': r['cur'],
             'ka': kk},
            'aks', r['page'], fl, profile=f'aks|{s}|{r["poles"]}', inferred=fix)


# ---------------------------------------------------------------- M125L
def m125l():
    # AC — стр. 25 (четыре пары колонок C/D), DC — стр. 26
    xs_ac = {('1P', 'C'): 721, ('1P', 'D'): 763, ('2P', 'C'): 804, ('2P', 'D'): 846,
             ('3P', 'C'): 886, ('3P', 'D'): 927, ('4P', 'C'): 968, ('4P', 'D'): 1009}
    xs_dc = {('1P', 'C'): 94, ('1P', 'D'): 135, ('2P', 'C'): 176, ('2P', 'D'): 218,
             ('3P', 'C'): 259, ('3P', 'D'): 299, ('4P', 'C'): 340, ('4P', 'D'): 381}
    curs = [63, 80, 100, 125]
    for kind, page, xs, ymin in (('AC', 25, xs_ac, 720), ('DC', 26, xs_dc, 710)):
        for (poles, curve), x in xs.items():
            col = column('aks', page, x, tol=12, pat=r'419\d{3}', ymin=ymin)
            assert len(col) == 4, (kind, poles, curve, col)
            for cur, sku in zip(curs, col):
                ka = '15 кА' if kind == 'AC' else ('15 кА' if poles == '1P' else '6 кА')
                fl = []
                if kind == 'DC' and curve == 'D':
                    fl.append(('warn', 'В тех. данных M125L (DC) указана только кривая C, а таблица '
                                       'заказа содержит и D.'))
                add('m125l', sku, f'M125L ({kind}) {poles} {curve} {cur} А',
                    {'kind': kind, 'poles': poles, 'curve': curve, 'cur': cur, 'ka': ka},
                    'aks', page, fl, profile='none|В каталоге аксессуары для M125L не указаны.')


# ---------------------------------------------------------------- M125H (MA)
def m125h():
    ys = []
    for y, l in grid_rows('nhl_12.2026.pdf', 16, pat=r'4[12]\d{5}'):
        codes = [t for _, _, t, _ in l]
        if len(codes) == 8:
            ys.append(codes)
    assert len(ys) == 3, ys
    heads = [(p, c) for p in ('1P', '2P', '3P', '4P') for c in ('C', 'D')]
    for cur, codes in zip((80, 100, 125), ys):
        for (poles, curve), sku in zip(heads, codes):
            add('m125h', sku, f'M125H(MA) {poles} {curve} {cur} А',
                {'poles': poles, 'curve': curve, 'cur': cur}, 'nhl', 16,
                [('warn', 'Таблица заказа (стр. 16) озаглавлена M125H(МА) — только электромагнитный расцепитель. '
                          'Кодов M125H с тепловым расцепителем (стр. 15) в каталоге нет — проверьте '
                          'исполнение у АКЭЛ.')], profile=f'm125h|{poles}')


# ---------------------------------------------------------------- MCB-N-MA
def nma():
    found = {}
    for y, l in grid_rows('nhl_12.2026.pdf', 14, pat=r'\d+[AА]|54\d{4}', ymin=200):
        toks = [(t, x) for x, _, t, _ in l]
        lab = [t for t, _ in toks if t[-1] in 'AА']
        if not lab:
            continue
        cur = int(lab[0][:-1])
        for t, x in toks:
            if t.startswith('54'):
                if x < 595:
                    poles = '1P' if y < 450 else '2P'
                else:
                    poles = '3P'
                found[(poles, cur)] = t
    assert len(found) == 27, len(found)
    for (poles, cur), sku in found.items():
        fl, inf = [], False
        if poles == '3P' and cur == 6 and sku == '541306':
            sku, inf = '543306', True
            fl.append(('err', 'В каталоге у 3P 6 А напечатан 541306 (это артикул 1P). 543306 — по ряду, '
                              'не напечатан: проверьте у АКЭЛ.'))
        add('nma', sku, f'ВА47 MCB-N-MA {poles} D {cur} А (6 кА)',
            {'poles': poles, 'cur': cur}, 'nhl', 14, fl, profile=f'nma|{poles}', inferred=inf)


# ---------------------------------------------------------------- АВДТ ARD
IN13 = [1, 2, 3, 4, 6, 10, 16, 20, 25, 32, 40, 50, 63]
LEAK = [30, 100, 300]


def ard():
    rows = [(i, l) for i in IN13 for l in LEAK]
    spec = {
        27: ('AC', [(158, '1P+N', 'B', 407001), (238, '1P+N', 'C', 407040), (320, '1P+N', 'D', 407079),
                    (767, '3P+N', 'B', 407118), (846, '3P+N', 'C', 407157), (930, '3P+N', 'D', 407196)]),
        28: ('A', [(294, '1P+N', 'B', 407235), (373, '1P+N', 'C', 407274), (455, '1P+N', 'D', 407313),
                   (970, '3P+N', 'B', 407352), (1051, '3P+N', 'C', 407391), (1131, '3P+N', 'D', None)]),
    }
    for page, (typ, cols) in spec.items():
        for x, poles, curve, start in cols:
            col = column('nhl', page, x, tol=9, pat=r'\d{5,7}|-', ymin=170)
            assert len(col) == 39, (page, poles, curve, len(col), col)
            for k, (code, (cur, leak)) in enumerate(zip(col, rows)):
                if code == '-':
                    continue
                sku, fl, inf = code, [], False
                if start:
                    exp = str(start + k)
                    if code != exp:
                        sku, inf = exp, True
                        fl.append(('err', f'В каталоге напечатано {code} (опечатка: выпадает из ряда). '
                                          f'{exp} — расчёт по ряду, не напечатан. Проверьте у АКЭЛ.'))
                else:
                    fl.append(('warn', 'Колонка D (3P+N, тип A) выбивается из общего ряда 407… — '
                                       'проверьте артикул у АКЭЛ.'))
                add('ard', sku, f'АВДТ ARD {poles} {curve}{cur} {leak} мА тип {typ}',
                    {'type': typ, 'poles': poles, 'curve': curve, 'cur': cur, 'leak': leak},
                    'nhl', page, fl, profile=f'ard|{poles}', inferred=inf)
    # 2P и 4P (только тип AC, C, 30 мА)
    curs = [6, 10, 16, 20, 25, 32, 40, 50, 63]
    for x, poles in ((526, '2P'), (1133, '4P')):
        col = column('nhl', 27, x, tol=9, pat=r'407\d{3}', ymin=180, ymax=330)
        assert len(col) == 9, (poles, col)
        for cur, sku in zip(curs, col):
            add('ard', sku, f'АВДТ ARD {poles} C{cur} 30 мА тип AC',
                {'type': 'AC', 'poles': poles, 'curve': 'C', 'cur': cur, 'leak': 30},
                'nhl', 27, profile=f'ard|{poles}')


# ---------------------------------------------------------------- ARD-S
def ards():
    ws = [w for w in words('nhl', 24) if re.fullmatch(r'17\d{7}', w[4])]
    assert len(ws) == 198, len(ws)
    for w in ws:
        c = w[4]
        typ = {'2': 'AC', '1': 'A'}[c[2]]
        leak = {'2': 30, '3': 100, '4': 300}[c[4]]
        curve = {'1': 'B', '2': 'C', '3': 'D'}[c[5]]
        cur = int(c[6:])
        add('ards', c, f'АВДТ ARD-S 1P+N {curve}{cur} {leak} мА тип {typ} (10 кА)',
            {'type': typ, 'curve': curve, 'cur': cur, 'leak': leak}, 'nhl', 24, profile='ards|1P+N')


# ---------------------------------------------------------------- ARD-H
def ardh():
    # 1P+N, 30 мА, стр. 29
    ins = [2, 4, 6, 10, 16, 20, 25, 32, 40]
    for x, typ, curve in ((765, 'AC', 'B'), (845, 'AC', 'C'), (1039, 'A', 'B'), (1118, 'A', 'C')):
        col = column('nhl', 29, x, tol=9, pat=r'4078\d{2}', ymin=560)
        assert len(col) == 9, (typ, curve, col)
        for cur, sku in zip(ins, col):
            add('ardh', sku, f'АВДТ ARD-H 1P+N {curve}{cur} 30 мА тип {typ} (10 кА)',
                {'type': typ, 'poles': '1P+N', 'curve': curve, 'cur': cur, 'leak': 30},
                'nhl', 29, profile='ardh|1P+N')
    # 3P+N, стр. 30: структура кода 12 | 2=AC,1=A | 4 | ток утечки | кривая | In
    seen = collections.Counter()
    for w in words('nhl', 30):
        c = w[4]
        if not re.fullmatch(r'12\d{7}', c):
            continue
        typ = {'2': 'AC', '1': 'A'}[c[2]]
        leak = {'1': 10, '2': 30, '3': 100, '4': 300, '5': 500}[c[4]]
        curve = {'1': 'B', '2': 'C'}[c[5]]
        cur = int(c[6:])
        x = w[0]
        printed_type = 'AC' if x < 600 else 'A'
        sku, fl, inf = c, [], False
        if typ != printed_type:
            # известная опечатка: в таблице типа A (10 мА, C) напечатаны коды типа AC
            assert printed_type == 'A' and leak == 10 and curve == 'C', (c, x)
            sku, inf, typ = c[:2] + '1' + c[3:], True, 'A'
            fl.append(('err', f'В таблице типа A (10 мА, C) напечатан {c} — это артикул типа AC. '
                              f'{sku} — расчёт по структуре кода, не напечатан. Проверьте у АКЭЛ.'))
        seen[(typ, leak, curve)] += 1
        add('ardh', sku, f'АВДТ ARD-H 3P+N {curve}{cur} {leak} мА тип {typ} (10 кА)',
            {'type': typ, 'poles': '3P+N', 'curve': curve, 'cur': cur, 'leak': leak},
            'nhl', 30, fl, profile='ardh|3P+N', inferred=inf)
    assert len(seen) == 20 and set(seen.values()) == {8}, seen


# ---------------------------------------------------------------- ARC
def arc():
    ins = [6, 10, 16, 20, 25, 32]
    rows = [(i, l) for i in ins for l in (10, 30)]
    for x, typ, curve in ((761, 'AC', 'B'), (802, 'AC', 'C'), (844, 'A', 'B'), (886, 'A', 'C')):
        col = column('nhl', 25, x, tol=6, pat=r'400\d{3}', ymin=560)
        assert len(col) == 12, (typ, curve, col)
        for (cur, leak), sku in zip(rows, col):
            add('arc', sku, f'АВДТ ARC 1P+N {curve}{cur} {leak} мА тип {typ} (6 кА)',
                {'type': typ, 'curve': curve, 'cur': cur, 'leak': leak}, 'nhl', 25, profile='arc|1P+N')


# ---------------------------------------------------------------- VDH (N-H-L)
def vdh():
    c2 = column('nhl', 32, 826, tol=8, pat=r'4006\d{2}')
    c4 = column('nhl', 32, 921, tol=8, pat=r'4006\d{2}')
    rows = [(6, 30), (10, 30)] + [(i, l) for i in (16, 25, 32, 40, 63, 80, 100) for l in LEAK]
    assert len(c2) == len(rows) == len(c4) == 23, (len(c2), len(c4))
    for (cur, leak), a, b in zip(rows, c2, c4):
        for poles, sku in (('2P', a), ('4P', b)):
            add('vdh', sku, f'УЗО VDH {poles} {cur} А {leak} мА тип AC',
                {'poles': poles, 'cur': cur, 'leak': leak}, 'nhl', 32, profile=f'vdh|{poles}')


# ---------------------------------------------------------------- MSD
def msd():
    ins = [16, 25, 40, 50, 63, 80, 100, 125]
    for x, poles in ((112, '1P'), (197, '2P'), (292, '3P'), (387, '4P')):
        col = column('nhl', 34, x, tol=8, pat=r'419\d{3}', ymin=550)
        assert len(col) == 8, (poles, col)
        for cur, sku in zip(ins, col):
            add('msd', sku, f'Выключатель нагрузки MSD {poles} {cur} А',
                {'poles': poles, 'cur': cur}, 'nhl', 34, profile=f'msd|{poles}')


# ---------------------------------------------------------------- УДТ / УДТМ
def udt():
    for page, kind in ((29, 'УДТ (электронный)'), (30, 'УДТМ (механический)')):
        n = 0
        for y, l in grid_rows('aksol_10.2026.pdf', page, pat=r'.+', xmin=595):
            text = ' '.join(t for _, _, t, _ in l)
            lat = text.replace('А', 'A').replace('С', 'C')
            m = re.search(r'УДТ(М?)-AKSOL-(1P\+N|2P|3P\+N|3P)\s+(\d+)\s*mA\s+Тип\s*(AC|A)\b.*?(\d{6})', lat)
            if not m:
                continue
            poles, leak, typ, sku = m.group(2), int(m.group(3)), m.group(4), m.group(5)
            mm = 'М' if m.group(1) else ''
            cable = ', с кабелем 30 см' if 'кабел' in text else ''
            fl = []
            if sku == '430100':
                fl.append(('warn', 'Напечатан 430100, по соседним ожидался бы 403100 — вероятная опечатка. '
                                   'Проверьте у АКЭЛ.'))
            add('udt', sku, f'УДТ{mm}-AKSOL-{poles} {leak} мА тип {typ}{cable}',
                {'kind': kind, 'poles': poles, 'type': typ, 'leak': leak}, 'aks', page, fl,
                profile='none|Ставится на MCB-L/H-AKSOL: УДТ 1P+N — на 1P, 2P — на 2P, 3P — на 3P, 3P+N — на 4P.')
            n += 1
        assert n == (16 if page == 29 else 32), (page, n)


# ---------------------------------------------------------------- ARC AKSOL
def arc_aksol():
    ws = sorted((w for w in words('aks', 32) if re.fullmatch(r'132\d{6}', w[4])), key=lambda w: w[1])
    assert len(ws) == 5
    for w, cur in zip(ws, (6, 10, 16, 20, 25)):
        add('arc_aksol', w[4], f'АВДТ ARC AKSOL 1P+N {cur} А 30 мА тип AC',
            {'cur': cur, 'leak': 30}, 'aks', 32,
            profile='none|В каталоге аксессуары для ARC AKSOL не указаны.')


# ---------------------------------------------------------------- VDH AKSOL
def vdh_aksol():
    ws = [w for w in words('aks', 34) if re.fullmatch(r'406\d{3}', w[4])]
    assert len(ws) == 24, len(ws)
    for w in ws:
        c = int(w[4])
        poles = '2P' if c < 406520 else '4P'
        typ = 'AC' if (c % 100) // 10 in (0, 2) else 'A'
        i = c % 10
        cur = [25, 25, 40, 40, 63, 63][i]
        leak = [30, 300][i % 2]
        add('vdh_aksol', w[4], f'УЗО VDH AKSOL {poles} {cur} А {leak} мА тип {typ}',
            {'poles': poles, 'type': typ, 'cur': cur, 'leak': leak}, 'aks', 34, profile=f'vdhaks|{poles}')


# ---------------------------------------------------------------- MC-D, MT-D
def mcd():
    rows = json.load(open(os.path.join(_HERE, 'mcd_rows.json')))
    coil_names = {'P7': '230 В AC', 'Q7': '380 В AC', 'MD': '220 В DC', 'BD': '24 В DC',
                  'KUE': '220 В AC/DC', 'BNE': '24–60 В DC'}
    flags = {
        '418735': [('err', 'Наименование MC-115D22P7, в описании «MC-130D… 220 VDC» при суффиксе P7 '
                           '(230 В AC). Напряжение катушки уточните у АКЭЛ.')],
        '418736': [('warn', 'Наименование MC-115D, в описании — MC-130D.')],
        '418740': [('err', 'Суффикс P7 (230 В AC), а в описании катушка 24–60 В DC. Уточните у АКЭЛ.')],
        '418741': [('err', 'MC-170D в названии, «MC-185D… 220 VDC» в описании при суффиксе P7. '
                           'Уточните у АКЭЛ.')],
        '418742': [('warn', 'Наименование MC-170D, в описании — MC-185D.')],
    }
    for code in ('418729', '418734'):
        flags[code] = [('warn', 'Катушка BNE: в кодах заказа (стр. 12) — 24–60 В DC, в таблице катушек '
                                '(стр. 4) — AC/DC 24–60 В. Уточните у АКЭЛ.')]
    for r in rows:
        c = int(r['code'])
        if 418701 <= c <= 418742:
            m = re.search(r'(BA47|ВА47)\s+MC-(\d+)D22([A-Z0-9]+)', r['text'])
            assert m, r
            cur, suf = int(m.group(2)), m.group(3)
            coil = coil_names[suf]
            desc = re.search(r'(\d+A/.*)$', r['text'].replace('220/VDC', '220VDC').replace('380/VAC', '380VAC')
                             .replace('24~60/VDC', '24~60VDC'))
            if r['code'] in ('418735', '418740', '418741'):
                coil = 'уточнить'
            name = f'ВА47 MC-{cur:02d}D22{suf}'
            fl = flags.get(r['code'], [])
            add('mc', r['code'], name,
                {'cur': cur, 'coil': coil}, 'mcd', 12, fl,
                profile=f'mc|{cur}|{suf if r["code"] not in ("418735", "418740", "418741") else "?"}')
        elif 418820 <= c <= 418851:
            m = re.search(r'MT-D-(40|90)/([\d.]+)A.*?3P/([\d,]+)\s*(?:…|\.\.\.)\s*([\d,]+)A/Совместимые контакторы\s+\S+\s+(?:MC|МС)-([\d~]+)D',
                          r['text'])
            assert m, r['text']
            frame, _, lo, hi, comp = m.groups()
            lo_f, hi_f = float(lo.replace(',', '.')), float(hi.replace(',', '.'))
            parts = [int(x) for x in comp.split('~')]
            rng = (parts[0], parts[-1])
            add('mt', r['code'], f'ВА47 MT-D-{frame}/{m.group(2)}A реле тепловое {lo}–{hi} А',
                {'frame': f'MT-D-{frame}', 'range': f'{lo}–{hi} А', 'lo': lo_f, 'hi': hi_f,
                 'comp': f'MC-{comp}D'}, 'mcd', r['page'],
                profile=f'none|Совместимые контакторы: ВА47 MC-{comp}D.')
            MT.append((r['code'], f'MT-D-{frame}/{m.group(2)}A {lo}–{hi} А', rng))


MT = []


def build_items():
    for f in (va55, mcb_nhl, aksol, m125l, m125h, nma, ard, ards, ardh, arc, vdh, msd,
              udt, arc_aksol, vdh_aksol, mcd):
        f()
    return ITEMS
