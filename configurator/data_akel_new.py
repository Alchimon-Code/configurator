"""Позиции АКЭЛ, которых не было в конфигураторе: разобраны из каталогов 2026 г. (sources/akel/new).
Берутся только надёжные пары «артикул → наименование» (одно наименование на артикул, без служебного
мусора таблиц). Группы, которые пока не сверены вручную, сюда не входят — они в отчёте конфликтов."""
import json, re

import os as _os
SRC = _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..', 'sources', 'akel') + _os.sep
URLS = {  # файлы каталогов, как на ak-el.ru
    'BA57_04.2026-с': 'https://ak-el.ru/upload/pdf/BA57_04.2026-с.pdf',
    'BA47-MC_11.2026': 'https://ak-el.ru/upload/pdf/BA47-MC_11.2026.pdf',
    'BA47-MC-F_07.2026': 'https://ak-el.ru/upload/pdf/BA47-MC-F_07.2026.pdf',
    'ВА47_MC-E_07.2026': 'https://ak-el.ru/upload/pdf/ВА47_MC-E_07.2026.pdf',
    'BA47-MCB-S': 'https://ak-el.ru/upload/pdf/BA47-MCB-S.pdf',
    'ВА57_ЭДМ_РМП_ТМ_07.2026': 'https://ak-el.ru/upload/pdf/ВА57_ЭДМ_РМП_ТМ_07.2026.pdf',
    'ВА47-BH': 'https://ak-el.ru/upload/pdf/ВА47-BH.pdf',
}
LAT = str.maketrans({'A': 'А', 'B': 'В', 'C': 'С', 'E': 'Е', 'H': 'Н', 'M': 'М', 'O': 'О', 'P': 'Р', 'T': 'Т', 'X': 'Х'})


def _fix_latin(n):
    # латиница внутри кириллических обозначений (ТC, CT, MP) → кириллица
    return ' '.join(
        (w.translate(LAT) if re.search(r'[А-Яа-я]', w) and re.search(r'[A-Za-z]', w) else w)
        for w in n.split(' '))


def _load():
    C = json.load(open(SRC + 'clean_pairs.json', encoding='utf-8'))
    out = []
    for x in C['hi']:
        if x['src'].startswith('va57_aksol_2021'):
            continue  # старый каталог 2021 г., заменён 2026
        if len(re.findall(r'\b(?:ВА|BA)\d{2}', x['name'])) > 2:
            continue  # два разных обозначения в одном наименовании — сверка вручную
        out.append(x)
    return out


def build_new():
    """Возвращает (items, accessories). items — dict(s,n,cat,pg,src,p,f). accessories — dict(code, n, pg, src)."""
    items, accs = [], []
    nr = json.load(open(SRC + 'aksol_nr_items.json', encoding='utf-8'))  # sources/akel/parse_aksol_nr.py
    for x in nr['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c='aksol_nr', n=x['n'], a=x))
    for x in nr['acc']:
        accs.append(dict(s=x['s'], pg=x['pg'], src=x['src'], n=x['n']))
    ed = json.load(open(SRC + 'aksol_edm_items.json', encoding='utf-8'))  # sources/akel/parse_aksol_edm.py
    for x in ed['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c='aksol_edm', n=x['desig'], a=x))
    v55 = json.load(open(SRC + 'va55_nrtr_items.json', encoding='utf-8'))  # sources/akel/parse_va55_nrtr.py
    for x in v55['items']:
        items.append(dict(s=x['s'], pg=0, src=x['src'], c='va55_nrtr', n=x['n'], a=x))
    b57 = json.load(open(SRC + 'ba57_04_items.json', encoding='utf-8'))  # sources/akel/parse_ba57_04.py
    for x in b57['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c='ba57_04', n=x['n'], a=x))
    for x in b57['acc']:
        accs.append(dict(s=x['s'], pg=x['pg'], src=x['src'], n=f"{x['n']} {x['desc']}".strip()))
    msl = json.load(open(SRC + 'mcb_sl_items.json', encoding='utf-8'))  # sources/akel/parse_mcb_sl.py
    for x in msl['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c='mcb_sl', n=x['s'], a=x))
    for x in msl['acc']:
        accs.append(dict(s=x['s'], pg=x['pg'], src=x['src'], n=x['n']))
    hb = json.load(open(SRC + 'hbsol_m_items.json', encoding='utf-8'))  # sources/akel/parse_hbsol_m.py
    for x in hb['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c='hbsol_m', n=x['s'], a=x))
    for x in hb['acc']:
        accs.append(dict(s=x['s'], pg=x['pg'], src=x['src'], n=x['n']))
    v30 = json.load(open(SRC + 'va55_30_hp_items.json', encoding='utf-8'))  # sources/akel/parse_va55_30_hp.py
    for x in v30['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c='va55_30hp', n=x['n'], a=x))
    for x in v30['acc']:
        accs.append(dict(s=x['s'], pg=x['pg'], src=x['src'], n=x['n']))
    mf = json.load(open(SRC + 'mc_f_items.json', encoding='utf-8'))  # sources/akel/parse_mc_f.py
    for x in mf['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c='mc_f', n=x['model'], a=x))
    m11 = json.load(open(SRC + 'mc11_items.json', encoding='utf-8'))  # sources/akel/parse_mc11.py
    for x in m11['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c='mc11', n=x['n'], a=x))
    for x in m11['acc']:
        accs.append(dict(s=x['s'], pg=x['pg'], src=x['src'], n=x['n']))
    ak = json.load(open(SRC + 'aksol_acc_items.json', encoding='utf-8'))  # sources/akel/parse_aksol_acc.py
    for x in ak['acc']:
        accs.append(dict(s=x['s'], pg=x['pg'], src=x['src'], n=x['n']))
    mfa = json.load(open(SRC + 'mc_f_acc.json', encoding='utf-8'))  # sources/akel/parse_mc_f_acc.py
    for x in mfa['acc']:
        accs.append(dict(s=x['s'], pg=x['pg'], src='BA47-MC-F_07.2026', n=x['n']))
    for x in mfa['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c='mt_f', n=x['n'], a=x))
    vn = json.load(open(SRC + 'va55_nreb_items.json', encoding='utf-8'))  # sources/akel/parse_va55_nreb.py
    for x in vn['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c='va55_nreb', n=x['n'], a=x))
    for x in vn['acc']:
        accs.append(dict(s=x['s'], pg=x['pg'], src=x['src'], n=x['n']))
    me = json.load(open(SRC + 'mc_e_items.json', encoding='utf-8'))  # sources/akel/parse_mc_e.py
    for x in me['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c='mc_e', n=x['model'], a=x))
    for x in me['acc']:
        accs.append(dict(s=x['s'], pg=x['pg'], src=x['src'], n=x['n']))
    v8 = json.load(open(SRC + 'va55_800_items.json', encoding='utf-8'))  # sources/akel/parse_va55_800.py
    for x in v8['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c='va55_800', n=x['n'], a=x))
    for x in v8['acc']:
        accs.append(dict(s=x['s'], pg=x['pg'], src=x['src'], n=x['n']))
    mbs = json.load(open(SRC + 'mcbs_pages_items.json', encoding='utf-8'))  # sources/akel/parse_mcb_s_pages.py
    for x in mbs['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src='BA47-MCB-S', c=x['c'], n=x['s'], a=x))
    eb = json.load(open(SRC + 'edm_bh_items.json', encoding='utf-8'))  # sources/akel/parse_extra_edm_bh.py
    for x in eb['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c=x['c'], n=x['name'], a=x))
    v55a = json.load(open(SRC + 'va55_nrtr_acc_extra.json', encoding='utf-8'))  # sources/akel/parse_va55_nrtr_acc.py
    for x in v55a['acc']:
        accs.append(dict(s=x['s'], pg=x['pg'], src=x['src'], n=x['n']))
    av = json.load(open(SRC + 'acc_verified.json', encoding='utf-8'))  # sources/akel/parse_acc_verified.py
    for x in av['acc']:
        accs.append(dict(s=x['s'], pg=x['pg'], src=x['src'], n=x['n']))
    hu = json.load(open(SRC + 'hbsol_udt_items.json', encoding='utf-8'))  # sources/akel/parse_hbsol_udt.py
    for x in hu['items']:
        items.append(dict(s=x['s'], pg=x['pg'], src=x['src'], c=x['c'], n=x['s'], a=x))
    for x in ed['acc']:
        desc = re.sub(r'\s+(?:66\s+67\s+ВА57|Артикул\s+Наименование|\+7\s*\(495\)).*', '', x.get('desc') or '').strip()
        accs.append(dict(s=x['s'], pg=x['pg'], src=x['src'], n=f"{desc} ({x['n']})" if desc else x['n']))
    for x in _load():
        n = _fix_latin(x['name'])
        s = x['sku']
        base = dict(s=s, pg=x['page'], src=x['src'])
        m = re.match(r'^(?:ВА57|BA57)\s*(ТС|ТД)(\d{2,4})-(\d{2,3})(МР|ТМ|ЭМ|НР|ЭБ|ВН|МП|ТМД|ЭМР)(\d{1,4})\s*(\d)?\s*(СТ|С)?', n)
        if m:
            kind, frame, icu, trip, cur, pole, _ = m.groups()
            poles = {'1': '1P', '3': '3P', '4': '4P'}.get(pole or '', None)
            items.append(dict(base, c='va57', n=n, a=dict(
                kind=kind, frame=int(frame), icu=int(icu), trip=trip, cur=int(cur), poles=poles)))
            continue
        if re.match(r'^(?:ВА47|BA47)\s*-?\s*(?:МС|MC)[- ]?', n) and not re.search(r'РТ', n):
            n = re.sub(r'^(.{5,40}?) \1 ', r'\1 ', n)  # «ВА47-МС-115F MD ВА47-МС-115F MD» → один раз
            coils = set(re.findall(r'\b(MD|KUE|BNE|M7|FM7|AC\d{3}\S*|AC/DC|AC|DC)\b', n))
            if len(set(c for c in coils if c in ('MD', 'KUE', 'BNE', 'M7', 'FM7'))) > 1:
                continue  # в наименовании два типа катушки — сверка вручную
            cur = re.search(r'(\d{2,3})\s*[FfАaAa]\b', n)
            items.append(dict(base, c='mc_new', n=n, a=dict(cur=int(cur.group(1)) if cur else None)))
            continue
        if re.match(r'^(?:ВА47|BA47)-?РТ', n):
            cur = re.search(r'/?(\d+(?:\.\d+)?)\s*A', n)
            items.append(dict(base, c='mt_new', n=n, a=dict(cur=cur.group(1) if cur else None)))
            continue
        if re.match(r'^(МП\d?|КАС|КСС|КСУ|НР|ДК|AX|AL|AXL)\b', n):
            accs.append(dict(base, n=n))
            continue
    # старые извлечённые пары ВА47 MC-E ошибочно давали аксессуары (418950–418967) как контакторы — убираем
    acc_s = {a['s'] for a in accs}
    items = [i for i in items if not (i['c'] == 'mc_new' and i['s'] in acc_s and i.get('src') == 'ВА47_MC-E_07.2026')]
    return items, accs


def url_for(src):
    import urllib.parse
    if src.endswith('.txt'):          # имя исходника .txt → ссылка на PDF с тем же именем без .txt
        src = src[:-4]
    if not src.endswith('.pdf'):
        src = src + '.pdf'
    return 'https://ak-el.ru/upload/pdf/' + urllib.parse.quote(src)


if __name__ == '__main__':
    it, ac = build_new()
    from collections import Counter
    print(len(it), Counter(i['c'] for i in it), len(ac))
    for i in it[:3] + [x for x in it if x['s'] == '107188']: print(i)
    for a in ac[:3]: print(a)


# ---------------------------------------------------------------- параметры для фильтров и полные наименования
def _poles(n):
    m = re.search(r'\b([1-4])\s*[PpРр]\b|\b([1-4])\s*СТ\b|\b([1-4])\s*CT\b|\b([1-4])P\+N\b', n)
    if not m:
        return None
    d = next(g for g in m.groups() if g)
    return {'1': '1P', '2': '2P', '3': '3P', '4': '4P'}[d]


def _coil(n):
    n = n.replace('DС', 'DC').replace('AС', 'AC')
    found = []
    for lo, hi, kind in re.findall(r'(\d{2,3})(?:\s*[-~–]\s*(\d{2,3}))?\s*V?\s*(AC|DC)\b', n):
        v = f'{lo}–{hi}' if hi else lo
        found.append(f'{v} В {kind}')
    if not found:
        return 'уточнить'
    return ', '.join(dict.fromkeys(found))


def to_item(x):
    """→ (cat, full_name, a_params, flags) для одной позиции из build_new()."""
    flags = [('info', 'Позиция добавлена из каталога АКЭЛ 2026 г. (разбор таблиц заказа). '
                      'Аксессуары для неё пока не подобраны — уточните по каталогу.')]
    if x['c'] == 'va57':
        a = x['a']
        d = re.match(r'^(ВА57(?:ТС|ТД)\d{2,4}-\d{2,3}(?:МР|ТМ|ЭМ|НР|ЭБ|ВН|МП|ТМД|ЭМР)\d{1,4})', x['n'])
        desig = d.group(1) if d else x['n']
        parts = [f'Выключатель автоматический в литом корпусе {desig}']
        if a['poles']:
            parts.append(a['poles'])
        parts += [f"{a['cur']} А", f"{a['icu']} кА", f"расцепитель {a['trip']}", 'АКЭЛ']
        p = {'series': f"ВА57 {a['kind']} (АКЭЛ)", 'frame': f"{a['frame']}AF", 'poles': a['poles'],
             'cur': a['cur'], 'icu': f"{a['icu']} кА", 'trip': a['trip']}
        return 'mccb', ', '.join(parts), {k: v for k, v in p.items() if v is not None}, flags
    if x['c'] == 'mc_new':
        n = x['n']
        d = re.match(r'^(ВА47[\s-]*(?:МС|MC)[-\s]?\S+)', n)
        desig = (d.group(1) if d else n).replace('ВА47-МС', 'ВА47 MC').replace('ВА47 МС', 'ВА47 MC')
        desig = re.sub(r'\s+', ' ', desig)
        poles, coil, cur = _poles(n), _coil(n), x['a']['cur']
        parts = [f'Контактор {desig}'] + ([poles] if poles else []) + ([f'{cur} А'] if cur else [])
        parts += [f'катушка {coil}' if coil != 'уточнить' else 'катушку уточнить', 'АКЭЛ']
        a = {'series': 'MC (АКЭЛ)', 'coil': coil}
        if poles: a['poles'] = poles
        if cur: a['cur'] = cur
        return 'km', ', '.join(parts), a, flags
    if x['c'] == 'aksol_nr':
        a = x['a']
        pol = str(a['poles'])
        if not pol.endswith('P'):
            pol += 'P'
        n = (f"Выключатель автоматический в литом корпусе {a['n']}, {pol}, {a['cur']} А, "
             f"{a['icu']} кА, расцепитель НР, стационарный, АКЭЛ")
        p = {'series': 'ВА57-AKSOL НР (АКЭЛ)', 'frame': f"{a['frame']}AF", 'poles': pol,
             'cur': a['cur'], 'icu': f"{a['icu']} кА", 'trip': 'НР', 'mount': 'С'}
        return 'mccb', n, p, flags
    if x['c'] == 'va55_nrtr':
        a = x['a']
        n = (f"Выключатель автоматический в литом корпусе {a['n']}, {a['poles']}P, {a['cur']} А, "
             f"{a['icu']} кА, расцепитель {a['trip']}, стационарный, АКЭЛ")
        p = {'series': 'ВА55 НР/ТР (АКЭЛ)', 'poles': a['poles'], 'cur': a['cur'],
             'icu': f"{a['icu']} кА", 'trip': a['trip'], 'mount': 'С'}
        return 'mccb', n, p, flags
    if x['c'] == 'aksol_edm':
        a = x['a']
        n = (f"Выключатель автоматический в литом корпусе {a['desig']}, {a['poles']}, {a['cur']} А, "
             f"{a['icu']} кА{', 690 В' if a['volt'] else ''}, расцепитель {a['trip']}, {a['mount']}, АКЭЛ")
        p = {'series': 'ВА57-AKSOL ЭДМ/РМП/ТМ (АКЭЛ)', 'frame': f"{a['frame']}AF", 'poles': a['poles'],
             'cur': a['cur'], 'icu': f"{a['icu']} кА", 'trip': a['trip'], 'mount': 'С'}
        return 'mccb', n, p, flags
    if x['c'] == 'va55_30hp':
        a = x['a']
        icu = 5 if a['poles'] == 1 else 30
        n = (f"Выключатель автоматический в литом корпусе {a['n']}, {a['poles']}P, {a['cur']} А, "
             f"{icu} кА, расцепитель НР, стационарный, АКЭЛ")
        p = {'series': 'ВА55-30 НР 100AF (АКЭЛ)', 'frame': '100AF', 'poles': a['poles'], 'cur': a['cur'],
             'icu': f'{icu} кА', 'trip': 'НР', 'mount': 'С'}
        return 'mccb', n, p, flags
    if x['c'] == 'mc11':
        a = x['a']
        n = f"{x['n']}, АКЭЛ"
        p = {'series': 'BA47 MC (АКЭЛ)', 'poles': f"{a['poles']}P", 'cur': a['cur'], 'coil': a['coil']}
        return 'km', n, p, flags
    if x['c'] == 'va55_nreb':
        a = x['a']
        icu = f", {a['icu']} кА" if a['icu'] else ''
        n = (f"Выключатель автоматический в литом корпусе {a['n'].replace(' (EZC)', '')}, {a['poles']}P, "
             f"{a['cur']} А{icu}, расцепитель {a['trip']}, стационарный, АКЭЛ")
        p = {'series': f"ВА55 {a['trip']} {a['frame']}AF (АКЭЛ)", 'frame': f"{a['frame']}AF", 'poles': f"{a['poles']}P",
             'cur': a['cur'], 'trip': a['trip'], 'mount': 'С'}
        if a['icu']: p['icu'] = f"{a['icu']} кА"
        return 'mccb', n, p, flags
    if x['c'] == 'va55_800':
        a = x['a']
        n = (f"Выключатель автоматический в литом корпусе {a['n']}, 3P, {a['cur']} А, {a['icu']} кА, "
             f"800 VAC, расцепитель {a['trip']}, стационарный, АКЭЛ")
        p = {'series': f"ВА55-800VAC {a['frame']}AF (АКЭЛ)", 'frame': f"{a['frame']}AF", 'poles': '3P',
             'cur': a['cur'], 'icu': f"{a['icu']} кА", 'trip': a['trip'], 'mount': 'С'}
        return 'mccb', n, p, flags
    if x['c'] == 'mc_e':
        a = x['a']
        n = (f"Контактор {x['n']}, 3P, 1НО+1НЗ, {a['cur']} А, катушка 220VAC, АКЭЛ")
        return 'km', n, {'series': 'MC-E (АКЭЛ)', 'poles': '3P', 'cur': a['cur'], 'coil': '220VAC'}, flags
    if x['c'] == 'mt_f':
        a = x['a']
        n = f"Реле тепловое {a['n']}, уставка {a['range']}, версия контакторов F AD, АКЭЛ"
        return 'relay', n, {'series': 'MT-330 F (АКЭЛ)', 'range': a['range']}, flags
    if x['c'] == 'mc_f':
        a = x['a']
        fix = ' с электромагнитной фиксацией' if a['fix'] else ''
        n = (f"Контактор {a['model']}, 3P, {a['cur']} А, катушка {a['coil']}{fix}, "
             f"винтовые клеммы, АКЭЛ")
        p = {'series': 'MC-F (АКЭЛ)', 'poles': '3P', 'cur': a['cur'], 'coil': a['coil']}
        return 'km', n, p, flags
    if x['c'] == 'hbsol_m':
        a = x['a']
        n = (f"Выключатель автоматический модульный HBSOL-M {a['poles']}P {a['cur']} А "
             f"({a['curve']}) {a['icu']} кА АКЭЛ")
        p = {'series': 'HBSOL-M AC (АКЭЛ)', 'poles': a['poles'], 'curve': a['curve'], 'cur': a['cur'],
             'icu': f"{a['icu']} кА"}
        return 'mcb', n, p, flags
    if x['c'] == 'mcbs_m120h':
        a = x['a']
        n = (f"Выключатель автоматический модульный MCB-M120H {a['poles']}P {a['cur']} А "
             f"({a['curve']}) 10 кА АКЭЛ")
        p = {'series': 'MCB-M120H (АКЭЛ)', 'poles': f"{a['poles']}P", 'curve': a['curve'], 'cur': a['cur'], 'icu': '10 кА'}
        return 'mcb', n, p, flags
    if x['c'] == 'mcbs_mcd':
        a = x['a']
        n = f"Выключатель нагрузки MCD {a['poles']}P {a['cur']} А, стационарный, АКЭЛ"
        p = {'series': 'MCD (АКЭЛ)', 'poles': f"{a['poles']}P", 'cur': a['cur']}
        return 'vn', n, p, flags
    if x['c'] == 'mcbs_arp':
        a = x['a']
        n = f"АВДТ ARP-RCBO 1P+N {a['cur']} А ({a['curve']}) {a['leak']} мА тип AC, 4.5 кА, АКЭЛ"
        p = {'series': 'ARP-RCBO (АКЭЛ)', 'poles': '1P+N', 'curve': a['curve'], 'cur': a['cur'],
             'leak': a['leak'], 'type': 'AC', 'icu': '4.5 кА'}
        return 'avdt', n, p, flags
    if x['c'] == 'mcbs_vdn':
        a = x['a']
        n = f"УЗО VDN-RCCB {a['poles']}P {a['cur']} А {a['leak']} мА тип AC, 6 кА, АКЭЛ"
        p = {'series': 'VDN-RCCB (АКЭЛ)', 'poles': f"{a['poles']}P", 'cur': a['cur'], 'leak': a['leak'],
             'type': 'AC', 'icu': '6 кА'}
        return 'uzo', n, p, flags
    if x['c'] == 'ba57_edm_x':
        a = x['a']
        n = (f"Выключатель автоматический в литом корпусе {a['name']}, 3P, {a['cur']} А, {a['icu']} кА, "
             f"расцепитель {a['trip']}, {a['frame']}AF, стационарный, АКЭЛ")
        p = {'series': f"ВА57 AKSOL {a['trip']} {a['frame']}AF (АКЭЛ)", 'frame': f"{a['frame']}AF", 'poles': '3P',
             'cur': a['cur'], 'trip': a['trip'], 'icu': f"{a['icu']} кА", 'mount': 'С'}
        return 'mccb', n, p, flags
    if x['c'] == 'ba47_bh':
        a = x['a']
        n = f"Выключатель нагрузки {a['name']}, {a['poles']}P, {a['cur']} А, стационарный, АКЭЛ"
        p = {'series': 'ВА47 ВН/ВНР (АКЭЛ)', 'poles': f"{a['poles']}P", 'cur': a['cur']}
        return 'vn', n, p, flags
    if x['c'] == 'hbsol_udt':
        a = x['a']
        kind = 'УДТ' if a['type'] == 'AC' else 'УДТМ'
        n = (f"Устройство дифференциального тока {kind} HBSOL-M {a['poles']} {a['cur']} А, {a['leak']} мА, "
             f"тип {a['type']}, {a['modules']} мод., АКЭЛ")
        p = {'series': f"HBSOL-M {kind} (АКЭЛ)", 'poles': a['poles'], 'cur': a['cur'], 'leak': a['leak'], 'type': a['type']}
        return 'uzo', n, p, flags
    if x['c'] == 'mcb_sl':
        a = x['a']
        n = (f"Выключатель автоматический модульный ВА47 MCB-SL {a['poles']}P {a['cur']} А "
             f"({a['curve']}) 6 кА АКЭЛ")
        p = {'series': 'MCB-SL (АКЭЛ)', 'poles': a['poles'], 'curve': a['curve'], 'cur': a['cur'], 'icu': '6 кА'}
        return 'mcb', n, p, flags
    if x['c'] == 'ba57_04':
        a = x['a']
        cur_s = str(a['cur']).replace('.', ',')
        desig = f"ВА57{a['kind']}{a['frame']}-" + (f"{a['icu']}" if a['icu'] else '') + f"{a['trip']}{cur_s}"
        if a['trip'] == 'ВН':
            n = (f"Выключатель нагрузки в литом корпусе {desig}, {a['poles']}, {cur_s} А, "
                 f"стационарный, АКЭЛ")
            p = {'series': f"ВА57 {a['kind']} (АКЭЛ)", 'frame': f"{a['frame']}AF",
                 'poles': a['poles'], 'cur': a['cur']}
            return 'vn', n, p, flags
        n = (f"Выключатель автоматический в литом корпусе {desig}, {a['poles']}, {cur_s} А, "
             f"{a['icu']} кА, расцепитель {a['trip']}, стационарный, АКЭЛ")
        p = {'series': f"ВА57 {a['kind']} (АКЭЛ)", 'frame': f"{a['frame']}AF", 'poles': a['poles'],
             'cur': a['cur'], 'icu': f"{a['icu']} кА", 'trip': a['trip'], 'mount': 'С'}
        if a['s'] == '109637':
            flags = flags + [('warn', 'В каталоге BA57_04.2026 артикул 109637 указан дважды: '
                                       'стр. 54 — ВА57ТС800-100НР800 3СТ, стр. 56 — ВА57ТС160-50ЭМ160 3СТ. '
                                       'Здесь — вариант стр. 56 (блок 109635–109638). Уточните у поставщика.')]
        return 'mccb', n, p, flags
    if x['c'] == 'mt_new':
        n = x['n']
        d = re.match(r'^(ВА47-?РТ-\S+)', n)
        desig = d.group(1) if d else n
        r = re.search(r'(\d+(?:\.\d+)?)\s*(?:\.{2,3}|…)\s*(\d+(?:\.\d+)?)\s*A', n)
        rng = f'{r.group(1)}–{r.group(2)} А'.replace('.', ',') if r else None
        name = f'Реле тепловое {desig}' + (f', уставка {rng}' if rng else '') + ', АКЭЛ'
        a = {'series': 'РТ (АКЭЛ)'}
        if rng: a['range'] = rng
        return 'relay', name, a, flags
    raise KeyError(x['c'])
