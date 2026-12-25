"""Загружает официальные каталожные таблицы КВТ (https://kvt.su/prod/)
— наконечники ТМЛ/ТМЛс/ТМ/ТА/ТАМ/НКИ/НВИ/НШВИ/НШВИ(2), гильзы ГМЛ/ГА/ГАМ.

Сохраняет sources/brands/kvt/kvt_catalog.json.gz (только stdlib).
"""
import gzip
import html
import json
import os
import re
import time
import urllib.request

DIR = os.path.dirname(os.path.abspath(__file__))
OUT_PATH = os.path.join(DIR, 'kvt_catalog.json.gz')
UA = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36'

PAGES = [
    ('https://kvt.su/prod/cable-lugs/cu/tml/', 'ТМЛ', 'Медь лужёная', 'Наконечник медный лужёный ТМЛ'),
    ('https://kvt.su/prod/cable-lugs/cu/tmls/', 'ТМЛс', 'Медь лужёная', 'Наконечник медный лужёный ТМЛс'),
    ('https://kvt.su/prod/cable-lugs/cu/tm/', 'ТМ', 'Медь', 'Наконечник медный ТМ'),
    ('https://kvt.su/prod/cable-lugs/cu/tmldin/', 'ТМЛ (DIN)', 'Медь лужёная', 'Наконечник медный лужёный ТМЛ (DIN)'),
    ('https://kvt.su/prod/cable-lugs/al/ta/', 'ТА', 'Алюминий', 'Наконечник алюминиевый ТА'),
    ('https://kvt.su/prod/cable-lugs/al/tam/', 'ТАМ', 'Медь-Алюминий', 'Наконечник алюмомедный ТАМ'),
    ('https://kvt.su/prod/cable-lugs/cu/gml/', 'ГМЛ', 'Медь лужёная', 'Гильза медная лужёная ГМЛ'),
    ('https://kvt.su/prod/cable-lugs/al/ga/', 'ГА', 'Алюминий', 'Гильза алюминиевая ГА'),
    ('https://kvt.su/prod/cable-lugs/al/gam/', 'ГАМ', 'Медь-Алюминий', 'Гильза алюмомедная ГАМ'),
    ('https://kvt.su/prod/insulated-terminals/ilugs/nki/', 'НКИ', 'Медь лужёная', 'Наконечник кольцевой изолированный НКИ'),
    ('https://kvt.su/prod/insulated-terminals/ilugs/nvi/', 'НВИ', 'Медь лужёная', 'Наконечник вилочный изолированный НВИ'),
    ('https://kvt.su/prod/end-sleeves/nshvi/', 'НШВИ', 'Медь лужёная', 'Наконечник штыревой втулочный НШВИ'),
    ('https://kvt.su/prod/end-sleeves/nshvi2/', 'НШВИ(2)', 'Медь лужёная', 'Наконечник втулочный двойной НШВИ(2)'),
]


def _clean(s):
    s = re.sub(r'<[^>]+>', ' ', s)
    return re.sub(r'\s+', ' ', html.unescape(s)).strip()


def _parse_cs_bolt(name):
    cs = None
    bolt = None
    # e.g. "ТМЛ 16-8-6", "ТА 35-10", "НШВИ 2.5-8", "ГМЛ 16"
    m = re.search(r'(?:ТМЛс?|ТМ|ТАМ?|ГМЛ|ГАМ?|НКИ|НВИ|НШВИ(?:\(2\))?)\s*(\d+(?:[.,]\d+)?)(?:\s*[-/]\s*(\d+(?:[.,]\d+)?))?', name, re.I)
    if m:
        v = float(m.group(1).replace(',', '.'))
        if 0.25 <= v <= 630:
            cs = int(v) if v.is_integer() else v
        if m.group(2) and re.search(r'^(?:ТМ|ТА|НКИ|НВИ)', name, re.I):
            b = m.group(2).replace(',', '.')
            if b in ('3', '4', '5', '6', '8', '10', '12', '14', '16', '20'):
                bolt = f'М{b}'
    return cs, bolt


def _fetch(url):
    req = urllib.request.Request(url, headers={'User-Agent': UA})
    with urllib.request.urlopen(req, timeout=20) as r:
        return r.read().decode('utf-8', errors='replace')


def _parse_page(page_html, url, series, material, desc_pref):
    rows = []
    seen = set()
    # Ищем строки <tr> в таблицах каталога КВТ
    for tr in re.findall(r'<tr[^>]*>(.*?)</tr>', page_html, re.S | re.I):
        cells = [_clean(td) for td in re.findall(r'<td[^>]*>(.*?)</td>', tr, re.S | re.I)]
        if len(cells) < 2:
            continue
        # Ищем 5-6-значный артикул КВТ и название с маркой
        sku = None
        name = None
        for c in cells[:5]:
            if not sku and re.fullmatch(r'\d{5,6}', c):
                sku = c
            elif not name and re.search(r'(?:ТМЛ|ТМ\b|ТАМ|ТА\b|ГМЛ|ГАМ|ГА\b|НКИ|НВИ|НШВИ)', c, re.I) and len(c) <= 80:
                name = c
        if not sku or not name:
            # Fallback: если в ячейке есть название серии
            for c in cells:
                m_sku = re.search(r'\b(\d{5,6})\b', c)
                if not sku and m_sku and len(c) <= 12:
                    sku = m_sku.group(1)
                if not name and series.split()[0] in c and len(c) <= 80:
                    name = c
        if not sku or not name or sku in seen:
            continue
        seen.add(sku)
        cs, bolt = _parse_cs_bolt(name)
        full_name = name if name.lower().startswith(('наконечник', 'гильза')) else f'{desc_pref}: {name}'
        a = {'series': series, 'material': material}
        if cs is not None:
            a['cs'] = cs
        if bolt:
            a['bolt'] = bolt
        rows.append({'s': sku, 'n': f'{full_name} КВТ', 'u': url, 'a': a})
    return rows


def main():
    all_items = []
    seen_all = set()
    for url, series, material, desc_pref in PAGES:
        try:
            body = _fetch(url)
            rows = _parse_page(body, url, series, material, desc_pref)
            added = 0
            for r in rows:
                if r['s'] in seen_all:
                    continue
                seen_all.add(r['s'])
                all_items.append(r)
                added += 1
            print(f'  OK {series:10s}: +{added:3d} поз. ({url})')
        except Exception as e:
            print(f'  ERR {series:10s}: {e} ({url})')
        time.sleep(0.25)

    with gzip.open(OUT_PATH, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'source': 'kvt.su', 'items': all_items}, f, ensure_ascii=False, separators=(',', ':'))
    print(f'Сохранено {OUT_PATH}: {os.path.getsize(OUT_PATH):,} байт ({len(all_items)} поз.)')


if __name__ == '__main__':
    main()
