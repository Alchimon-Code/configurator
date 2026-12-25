# -*- coding: utf-8 -*-
"""Загрузка официального прайс-листа НВП «Болид» (bolid.ru/sale/price/).

Результат: sources/brands/bolid/bolid_catalog.json.gz
"""
import gzip
import io
import json
import os
import re
import ssl
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'bolid_catalog.json.gz')
PRICE_URL = 'https://bolid.ru/sale/price/'
SITEMAP_URL = 'https://bolid.ru/sitemap.xml'

CTX = ssl.create_default_context()
CTX.check_hostname = False
CTX.verify_mode = ssl.CERT_NONE
HDR = {'User-Agent': 'Mozilla/5.0 (compatible; configurator-bot/1.0)'}

CYR_LAT = {
    'а': 'a', 'б': 'b', 'в': 'v', 'г': 'g', 'д': 'd', 'е': 'e', 'ё': 'e',
    'ж': 'zh', 'з': 'z', 'и': 'i', 'й': 'y', 'к': 'k', 'л': 'l', 'м': 'm',
    'н': 'n', 'о': 'o', 'п': 'p', 'р': 'r', 'с': 's', 'т': 't', 'у': 'u',
    'ф': 'f', 'х': 'h', 'ц': 'ts', 'ч': 'ch', 'ш': 'sh', 'щ': 'sch', 'ъ': '',
    'ы': 'y', 'ь': '', 'э': 'e', 'ю': 'yu', 'я': 'ya',
}


def fetch(url, timeout=25):
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout, context=CTX) as r:
        return r.read()


def norm_key(s):
    s = ''.join(CYR_LAT.get(ch, ch) for ch in s.lower())
    return re.sub(r'[^a-z0-9]+', '', s)


def load_sitemap_idx():
    try:
        xml_txt = fetch(SITEMAP_URL, timeout=20).decode('utf-8', 'ignore')
        locs = re.findall(r'<loc>(.*?)</loc>', xml_txt)
        idx = []
        for u in locs:
            if '/production/' not in u or not u.endswith('.html') or '/archive/' in u:
                continue
            slug = u.rsplit('/', 1)[-1][:-5]
            nk = norm_key(slug)
            if len(nk) >= 4:
                idx.append((nk, u))
        idx.sort(key=lambda kv: -len(kv[0]))
        return idx
    except Exception as e:
        print('sitemap warning:', e)
        return []


def classify(name):
    nl = name.lower()
    if re.search(r'(?:рип-|мип-|аккумулятор|батаре|шпс-|шр-|дип-|ип\s*212|ип\s*101|извещател|смк|фотон|с2000-вт|с2000-ик|с2000-смк|с2000-ст|с2000-ш|бп-|источник\s+питан|резервирован)', nl):
        return 'bl_rip'
    return 'bl_orion'


def detect_group(name):
    nl = name.lower()
    if re.search(r'(?:рип-|мип-|источник\s+питан|резервирован)', nl):
        return 'Источники питания (РИП)'
    if re.search(r'(?:по\s+|орион\s+про|драйвер|модуль\s+интеграц|скуд\s+и\s+урв)', nl):
        return 'ПО Орион и лицензии'
    if re.search(r'(?:шпс|шкаф|корпус|бокс)', nl):
        return 'Шкафы ШПС и корпуса'
    if re.search(r'(?:дип|ип\s|извещател|датчик|смк|фотон|с2000-ик|с2000-вт|с2000-ст)', nl):
        return 'Извещатели и датчики'
    if re.search(r'(?:м3000|плк|контроллер|модуль\s+ввод|с2000-пп|с2000-кдл|с2000м|сигнал-)', nl):
        return 'Контроллеры С2000 / М3000'
    if re.search(r'(?:считывател|замок|контроллер\s+доступ|скуд)', nl):
        return 'СКУД и считыватели'
    if re.search(r'(?:оповещ|табло|сирен|колонка)', nl):
        return 'Оповещатели'
    return 'Оборудование ИСО Орион'


def extract_model_prefix(name):
    m = re.search(r'["«]?((?:С2000М?|РИП|МИП|М3000|ДИП|Сигнал|ШПС|ИП|С2000-[А-ЯЁA-Z0-9]+|РГИ|ВСЛ|ИСО)(?:-[А-ЯЁA-Z0-9]+)?)', name)
    if m:
        return m.group(1)[:16]
    first = name.strip(' "«').split()[0] if name.strip() else 'Болид'
    return re.sub(r'[^А-ЯЁа-яёA-Za-z0-9\-]+', '', first)[:16] or 'Болид'


def find_url(name, row_ref_url, sm_idx):
    if row_ref_url and row_ref_url.startswith('https://bolid.ru/'):
        return row_ref_url
    m = re.search(r'((?:С2000|РИП|МИП|М3000|ДИП|Сигнал|ШПС)[-\s]?\w{1,12})', name, re.I)
    tok = m.group(1) if m else name.strip(' "«').split()[0]
    nk = norm_key(tok)
    if len(nk) >= 4:
        for sk, u in sm_idx:
            if nk == sk or (len(nk) >= 5 and nk in sk):
                return u
    return 'https://bolid.ru/search/?q=' + urllib.parse.quote(tok[:40])


def main():
    print('Скачиваю прайс Болид:', PRICE_URL)
    data = fetch(PRICE_URL, timeout=30)
    sm_idx = load_sitemap_idx()
    zf = zipfile.ZipFile(io.BytesIO(data))
    names = zf.namelist()
    sst = []
    if 'xl/sharedStrings.xml' in names:
        root = ET.fromstring(zf.read('xl/sharedStrings.xml'))
        for si in root:
            if si.tag.endswith('}si'):
                sst.append(''.join(t.text or '' for t in si.iter() if t.tag.endswith('}t')))

    # Parse hyperlinks from sheet1
    rels = {}
    if 'xl/worksheets/_rels/sheet1.xml.rels' in names:
        rr = ET.fromstring(zf.read('xl/worksheets/_rels/sheet1.xml.rels'))
        for rel in rr:
            rid = rel.attrib.get('Id', '')
            tgt = rel.attrib.get('Target', '')
            if rid and tgt:
                rels[rid] = tgt.replace('http://bolid.ru/', 'https://bolid.ru/')

    sh_xml = ET.fromstring(zf.read('xl/worksheets/sheet1.xml'))
    cell_urls = {}
    for hl in sh_xml.iter():
        if hl.tag.endswith('}hyperlink'):
            ref = hl.attrib.get('ref', '')
            rid = hl.attrib.get('{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id', '')
            if ref and rid in rels:
                cell_urls[ref] = rels[rid]

    print(f'Гиперссылок в xlsx: {len(cell_urls)}, страниц в sitemap: {len(sm_idx)}')

    items = []
    seen = set()
    direct_urls = 0
    for row in sh_xml.iter():
        if not row.tag.endswith('}row'):
            continue
        cols = {}
        refs = {}
        for c in row:
            if not c.tag.endswith('}c'):
                continue
            r_addr = c.attrib.get('r', '')
            col = ''.join(ch for ch in r_addr if ch.isalpha())
            t = c.attrib.get('t', '')
            v = ''
            for ch in c:
                if ch.tag.endswith('}v') and ch.text:
                    v = sst[int(ch.text)] if t == 's' else ch.text
                elif ch.tag.endswith('}is'):
                    v = ''.join(x.text or '' for x in ch.iter() if x.tag.endswith('}t'))
            if v.strip():
                cols[col] = v.strip()
                if r_addr in cell_urls:
                    refs[col] = cell_urls[r_addr]
        sku = cols.get('B', '').strip()
        name = re.sub(r'\s+', ' ', cols.get('C', '')).strip()
        raw_p = cols.get('F', '').strip()
        if not sku or not name or sku == 'Артикул':
            continue
        if sku in seen:
            continue
        price = None
        if raw_p:
            try:
                pv = float(raw_p.replace(' ', '').replace(',', '.'))
                if pv > 0:
                    price = round(pv, 2) if not pv.is_integer() else int(pv)
            except ValueError:
                price = None
        if price is None and not re.search(r'\d', sku):
            continue
        seen.add(sku)
        row_url = refs.get('C') or refs.get('B') or ''
        url = find_url(name, row_url, sm_idx)
        if '/search/' not in url:
            direct_urls += 1
        attrs = {'series': extract_model_prefix(name), 'group': detect_group(name)}
        mp = re.search(r'(?:^|[^\d])(12|24|48|220|230)\s*[ВV](?:[^\wА-Яа-яЁё]|$)', name)
        if mp:
            attrs['pwr'] = mp.group(1) + ' В'
        rec = {
            'c': classify(name),
            's': sku,
            'n': name if 'болид' in name.lower() else f'{name} Болид',
            'a': attrs,
            'u': url,
        }
        if price is not None:
            rec['p'] = price
        items.append(rec)

    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'source': PRICE_URL, 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    priced = sum(1 for x in items if x.get('p') is not None)
    print(f'Сохранено {OUT}: {len(items)} поз., с ценой: {priced}, прямых URL: {direct_urls}')


if __name__ == '__main__':
    main()
