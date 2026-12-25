# -*- coding: utf-8 -*-
"""Загрузка официального прайс-листа ONI (oni-system.com / IEK Group) -> oni_catalog.json.gz + oni_plc_db.json.

Использует только стандартную библиотеку Python (urllib, zipfile, xml.etree.ElementTree, gzip, json).
"""
import collections
import gzip
import io
import json
import os
import re
import urllib.request
import xml.etree.ElementTree as ET
import zipfile

OUT_DIR = os.path.dirname(os.path.abspath(__file__))
URL_PRICE = 'https://oni-system.com/produktsiya/price/files/price.xlsx'
UA = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/131.0'}

NS_M = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main'
NS_R = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'


def col_idx(ref):
    n = 0
    for ch in ref:
        if ch.isalpha():
            n = n * 26 + (ord(ch.upper()) - 64)
        else:
            break
    return n - 1


def parse_price(s):
    if s is None or s == '':
        return None
    s = str(s).strip().replace('\xa0', '').replace(' ', '').replace(',', '.')
    try:
        v = float(s)
    except ValueError:
        return None
    if v <= 0:
        return None
    return int(v) if v.is_integer() else round(v, 2)


def parse_kw(text):
    m = re.search(r'(\d+(?:[.,]\d+)?)\s*(?:квт|kw)\b', text, re.I)
    if m:
        return float(m.group(1).replace(',', '.'))
    return None


def parse_cur(text):
    m = re.search(r'(?<![\d.,])(\d+(?:[.,]\d+)?)\s*(?:[aа])\b', text, re.I)
    if m:
        v = float(m.group(1).replace(',', '.'))
        if 0.1 <= v <= 2000:
            return v
    return None


def parse_phs(text):
    t = text.lower()
    if re.search(r'660\s*в|690\s*в', t):
        return '3Ф 660В'
    if re.search(r'1\s*ф\b|1x220|1х220|220\s*в\s*ac\s*1ф', t):
        return '1Ф 220В'
    if re.search(r'3\s*ф\b|380\s*в|400\s*в|3x380|3х380', t):
        return '3Ф 380В'
    return None


def parse_rpm(text):
    m = re.search(r'(750|1000|1500|3000)\s*об/мин', text, re.I)
    return int(m.group(1)) if m else None


def parse_io_from_name(name):
    di = do = ai = ao = 0
    for m in re.finditer(r'(\d+)\s*DI\b', name, re.I):
        di += int(m.group(1))
    for m in re.finditer(r'(\d+)\s*(?:UI|AI)\b', name, re.I):
        ai += int(m.group(1))
    for m in re.finditer(r'(\d+)\s*(?:RO|TO|DO)\b', name, re.I):
        do += int(m.group(1))
    for m in re.finditer(r'(\d+)\s*AO\b', name, re.I):
        ao += int(m.group(1))
    has_r = bool(re.search(r'\d+\s*RO\b|\(\s*R\s*\)', name, re.I))
    has_t = bool(re.search(r'\d+\s*TO\b|\(\s*T\s*\)', name, re.I))
    out_t = 'Реле+Транз.' if (has_r and has_t) else ('Реле' if has_r else ('Транзистор' if has_t else ''))
    pwr = '=24 В' if re.search(r'24\s*В', name, re.I) else ('~230 В' if re.search(r'220\s*В|230\s*В', name, re.I) else '')
    scr = 'ЖК' if re.search(r'с экр', name, re.I) else ''
    return dict(di=di, do=do, ai=ai, ao=ao, out_t=out_t, pwr=pwr, scr=scr)


def classify(sku, name):
    su = sku.upper()
    nl = name.lower()
    if su.startswith(('PLC-', 'PLR-')) or 'плк ' in nl or 'модуль цпу' in nl:
        return 'm_plc'
    if su.startswith(('ETG-', 'ICW-')) or 'панель оператора' in nl or 'пк комп-й' in nl or 'промышленный пк' in nl:
        return 'm_hmi'
    if su.startswith(('DRV', 'AIS')) or 'эл.двиг' in nl or 'электродвигатель' in nl:
        return 'm_motor'
    if su.startswith(('FC-', 'K750', 'K751', 'A650', 'SFB-', 'SFC-', 'CNT-')) or 'преобразователь частоты' in nl or 'пч ' in nl or 'упп ' in nl or 'плавного пуска' in nl:
        return 'm_drive'
    return 'm_kip'


def main():
    print('[step 1] Скачиваем прайс ONI (price.xlsx)...')
    raw = urllib.request.urlopen(urllib.request.Request(URL_PRICE, headers=UA), timeout=30).read()
    print(f'  price.xlsx: {len(raw):,} байт')
    zf = zipfile.ZipFile(io.BytesIO(raw))

    # Shared strings
    shared = []
    if 'xl/sharedStrings.xml' in zf.namelist():
        for _, el in ET.iterparse(zf.open('xl/sharedStrings.xml'), events=('end',)):
            if el.tag.endswith('}si'):
                shared.append(''.join(t.text or '' for t in el.iter() if t.tag.endswith('}t')))
                el.clear()

    # Hyperlinks map: cell_ref -> url
    rels = {}
    if 'xl/worksheets/_rels/sheet1.xml.rels' in zf.namelist():
        for r in ET.fromstring(zf.read('xl/worksheets/_rels/sheet1.xml.rels')):
            rels[r.attrib['Id']] = r.attrib.get('Target', '')

    sheet_root = ET.fromstring(zf.read('xl/worksheets/sheet1.xml'))
    hl_map = {}
    for hl in sheet_root.findall(f'.//{{{NS_M}}}hyperlink'):
        ref = hl.attrib.get('ref', '')
        rid = hl.attrib.get(f'{{{NS_R}}}id', '')
        if ref and rid in rels:
            # map row number -> url
            rn = ''.join(ch for ch in ref if ch.isdigit())
            hl_map[rn] = rels[rid]

    rows = []
    seen = set()
    cats = collections.Counter()
    for row in sheet_root.findall(f'.//{{{NS_M}}}sheetData/{{{NS_M}}}row'):
        rn = row.attrib.get('r', '0')
        if int(rn) < 8:
            continue
        vals = {}
        for c in row:
            ci = col_idx(c.attrib.get('r', 'A1'))
            t = c.attrib.get('t')
            v = c.find(f'{{{NS_M}}}v')
            if v is not None and v.text is not None:
                vals[ci] = shared[int(v.text)] if t == 's' else v.text
        sku = (vals.get(0) or '').strip()
        name = (vals.get(1) or '').strip()
        if not sku or not name or sku in seen:
            continue
        seen.add(sku)
        p_base = parse_price(vals.get(3))
        p_rrc = parse_price(vals.get(6))
        price = p_base if p_base is not None else p_rrc
        st_raw = (vals.get(11) or '').strip().lower()
        st = 'Z' if 'заказ' in st_raw else 'S'
        url = hl_map.get(rn, '')
        cat = classify(sku, name)
        cats[cat] += 1

        extra = {}
        if cat in ('m_drive', 'm_motor'):
            kw = parse_kw(name)
            cur = parse_cur(name)
            phs = parse_phs(name)
            if kw is not None:
                extra['kw'] = kw
            if cur is not None:
                extra['cur'] = cur
            if phs:
                extra['phs'] = phs
            if cat == 'm_motor':
                rpm = parse_rpm(name)
                if rpm:
                    extra['rpm'] = rpm
        elif cat == 'm_plc':
            io_d = parse_io_from_name(name)
            for k, v in io_d.items():
                if v:
                    extra[k] = v

        rows.append([sku, name, price, st, cat, url, extra])

    os.makedirs(OUT_DIR, exist_ok=True)
    out_cat = os.path.join(OUT_DIR, 'oni_catalog.json.gz')
    with gzip.open(out_cat, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'date': '25.12.2026', 'rows': rows}, f, ensure_ascii=False, separators=(',', ':'))

    # Build verified ONI PLC DB for Signal Configurator
    plc_rows = [r for r in rows if r[4] == 'm_plc']
    print(f'  ONI категорий: {dict(cats)}')
    print(f'  ONI PLC/IO всего строк: {len(plc_rows)}')
    for r in plc_rows:
        if any(k in r[0].upper() for k in ('PLC-430-CPU', 'PLR-430-CPU', 'EMM-', 'EMD-', 'EMA-')):
            if r[2]:
                pass
    # Select canonical priced SKUs for PLC-430/PLR-430 Signal Configurator
    def pick_first(pred):
        cand = [r for r in plc_rows if pred(r) and r[2] is not None]
        cand.sort(key=lambda r: r[2])
        return cand[0] if cand else None

    def to_entry(r, role, **ovr):
        if not r:
            return None
        ex = dict(r[6])
        ex.update(ovr)
        return dict(s=r[0], n=r[1], p=r[2], role=role,
                    di=ex.get('di', 0), do=ex.get('do', 0),
                    ai=ex.get('ai', 0), ao=ex.get('ao', 0),
                    out_t=ex.get('out_t', ''), pwr=ex.get('pwr', '=24 В'))

    cpu_24 = pick_first(lambda r: r[0].startswith('PLC-430-CPU-') and '1DC' in r[0])
    cpu_compact = pick_first(lambda r: r[0].startswith('PLR-430-CPU-') and '0DC' in r[0])
    # Expansion modules (print all EMD/EMA/EMM to pick exact verified ones)
    exp_list = []
    for r in sorted(plc_rows, key=lambda x: x[0]):
        su = r[0].upper()
        if any(tag in su for tag in ('EMD-', 'EMA-', 'EMM-', 'EMX-')) and r[2] is not None:
            exp_list.append(r)

    oni_db = {
        'cpu': to_entry(cpu_24, 'ЦПУ PLC-430 (=24 В)'),
        'cpu_compact': to_entry(cpu_compact, 'Компактный ЦПУ PLR-430 (=24 В)'),
        'io': [],
    }
    for r in exp_list:
        ex = r[6]
        if (ex.get('di') or ex.get('do') or ex.get('ai') or ex.get('ao')):
            oni_db['io'].append(to_entry(r, 'Модуль расширения ONI'))

    # Print summary of expansion SKUs so we can double-check
    print('  ONI CPU:', oni_db['cpu'])
    print('  ONI IO candidates:', len(oni_db['io']))
    for m in oni_db['io'][:20]:
        print(f"    {m['s']:<28} DI={m['di']:>2} DO={m['do']:>2}({m['out_t']:<10}) AI={m['ai']:>2} AO={m['ao']:>2} p={m['p']}")

    out_db = os.path.join(OUT_DIR, 'oni_plc_db.json')
    with open(out_db, 'w', encoding='utf-8') as f:
        json.dump(oni_db, f, ensure_ascii=False, indent=2)
    print(f'[done] ONI: {len(rows):,} поз. -> {out_cat} ({os.path.getsize(out_cat)/1e3:.1f} КБ), {out_db}')


if __name__ == '__main__':
    main()
