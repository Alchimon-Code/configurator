# -*- coding: utf-8 -*-
"""Загрузка официального прайс-листа Промрукав (b2b.promrukav.ru/get-full-pricelist/).

Результат: sources/brands/promrukav/promrukav_catalog.json.gz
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
OUT = os.path.join(HERE, 'promrukav_catalog.json.gz')
PRICE_URL = 'https://b2b.promrukav.ru/get-full-pricelist/'
SITEMAP_URL = 'https://www.promrukav.ru/sitemap-iblock-2.xml'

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


def fetch(url, timeout=30):
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout, context=CTX) as r:
        return r.read()


def norm_slug(s):
    s = ''.join(CYR_LAT.get(ch, ch) for ch in s.lower())
    return re.sub(r'[^a-z0-9]+', '', s)


def load_sitemap_map():
    try:
        xml_txt = fetch(SITEMAP_URL, timeout=25).decode('utf-8', 'ignore')
        locs = re.findall(r'<loc>(.*?)</loc>', xml_txt)
        m = {}
        for u in locs:
            if u.rstrip('/').count('/') < 5:
                continue
            slug = u.rstrip('/').rsplit('/', 1)[-1]
            m[norm_slug(slug)] = u
        return m
    except Exception as e:
        print('sitemap warning:', e)
        return {}


def classify(group, name):
    hay = (group + ' ' + name).lower()
    if re.search(r'(?:лоток|лотки|лотков|консоль|подвес\s+для\s+лот|крышка\s+лотк|перегородка\s+лотк|соединител\w*\s+лотк|поворот\w*\s+лотк|ответвител\w*\s+лотк|лестничн\w*\s+лотк)', hay):
        return 'u_tray'
    if re.search(r'(?:кабель-канал|кабельный\s+канал|короб\s+пвх|мини-канал|плинтус\s+эл|лючок|колонна\s+эл|розеточн\w*\s+блок\s+в\s+канал|заглушк\w*\s+для\s+каб\w*\s*кан|угол\s+(?:внешн|внутр|плоск))', hay):
        return 'u_chan'
    if re.search(r'(?:гофрир|гофра|металлорукав|труба\s+(?:пвх|пнд|пп|гладк|двустен|стальн|гибк|жестк|жёстк|армир|полиамид)|муфта\s+для\s+труб|держател\w*\s+для\s+труб|клипса\s+для\s+труб)', hay):
        return 'u_pipe'
    return 'u_box'


def extract_attrs(group, name):
    attrs = {}
    if group:
        attrs['group'] = group[:70]
    nl = name.lower()
    for pat, label in [
        (r'нерж|aisi', 'Нерж. сталь'),
        (r'оцинк|цинк', 'Сталь оцинк.'),
        (r'стальн|металл', 'Сталь'),
        (r'полиамид|\bpa\b', 'Полиамид'),
        (r'пвх|pvc', 'ПВХ'),
        (r'пнд|hdpe', 'ПНД'),
        (r'пвд|ldpe', 'ПВД'),
        (r'\bпп\b|полипропил', 'ПП'),
        (r'алюмин', 'Алюминий'),
        (r'латун', 'Латунь'),
    ]:
        if re.search(pat, nl):
            attrs['material'] = label
            break
    for pat, label in [
        (r'бел(?:ый|ая|ое|ые)?', 'Белый'),
        (r'сер(?:ый|ая|ое|ые)?', 'Серый'),
        (r'ч[её]рн(?:ый|ая|ое|ые)?', 'Чёрный'),
        (r'оранж', 'Оранжевый'),
        (r'красн', 'Красный'),
        (r'син(?:ий|яя|ее)', 'Синий'),
        (r'зел[её]н', 'Зелёный'),
        (r'ж[её]лт', 'Жёлтый'),
        (r'сосна|дуб|бук', 'Под дерево'),
    ]:
        if re.search(pat, nl):
            attrs['color'] = label
            break
    mip = re.search(r'IP\s?(\d{2})', name, re.I)
    if mip:
        attrs['ip'] = 'IP' + mip.group(1)
    md = re.search(r'(?:d|D|Ø|диам\.?\s*)\s*(\d{2,3})\s*мм', name)
    if md:
        attrs['d'] = int(md.group(1))
    mwh = re.search(r'(\d{2,4})\s*[xх×]\s*(\d{2,4})\s*мм', name, re.I)
    if mwh:
        attrs['w'] = int(mwh.group(1))
        attrs['h'] = int(mwh.group(2))
    return attrs


def main():
    print('Скачиваю прайс Промрукав:', PRICE_URL)
    data = fetch(PRICE_URL, timeout=45)
    sm_map = load_sitemap_map()
    print(f'XLSX: {len(data):,} байт, sitemap прямых URL: {len(sm_map)}')

    zf = zipfile.ZipFile(io.BytesIO(data))
    sst = []
    if 'xl/sharedStrings.xml' in zf.namelist():
        root = ET.fromstring(zf.read('xl/sharedStrings.xml'))
        for si in root:
            if si.tag.endswith('}si'):
                sst.append(''.join(t.text or '' for t in si.iter() if t.tag.endswith('}t')))

    items = []
    seen = set()
    direct_hits = 0
    for sh in ('xl/worksheets/sheet1.xml', 'xl/worksheets/sheet2.xml'):
        if sh not in zf.namelist():
            continue
        root = ET.fromstring(zf.read(sh))
        cur_group = ''
        for row in root.iter():
            if not row.tag.endswith('}row'):
                continue
            cols = {}
            for c in row:
                if not c.tag.endswith('}c'):
                    continue
                ref = ''.join(ch for ch in c.attrib.get('r', '') if ch.isalpha())
                t = c.attrib.get('t', '')
                v = ''
                for ch in c:
                    if ch.tag.endswith('}v') and ch.text:
                        v = sst[int(ch.text)] if t == 's' else ch.text
                    elif ch.tag.endswith('}is'):
                        v = ''.join(x.text or '' for x in ch.iter() if x.tag.endswith('}t'))
                if v.strip():
                    cols[ref] = v.strip()
            if not cols:
                continue
            b_val = cols.get('B', '')
            sku = cols.get('C', '')
            name = cols.get('G', '')
            if b_val and not sku and not name:
                if 'Прайс' not in b_val and '№' != b_val:
                    cur_group = b_val
                continue
            if not sku or not name or sku == 'Артикул':
                continue
            if sku in seen:
                continue
            seen.add(sku)
            price = None
            raw_p = cols.get('L', '')
            if raw_p:
                try:
                    pv = float(raw_p.replace(' ', '').replace(',', '.'))
                    if pv > 0:
                        price = round(pv, 2) if not pv.is_integer() else int(pv)
                except ValueError:
                    price = None
            st_raw = cols.get('H', '')
            st = 'Заказная' if 'Заказн' in st_raw else None
            cat = classify(cur_group, name)
            attrs = extract_attrs(cur_group, name)
            # URL: try exact transliterated name match in sitemap, else official search
            nk = norm_slug(re.sub(r'\s*\([^)]*\)', '', name).replace('Промрукав', ''))
            url = sm_map.get(nk)
            if url:
                direct_hits += 1
            else:
                url = 'https://www.promrukav.ru/search/?q=' + urllib.parse.quote(sku)
            rec = {
                'c': cat,
                's': sku,
                'n': name if 'промрукав' in name.lower() else f'{name} Промрукав',
                'a': attrs,
                'u': url,
            }
            if price is not None:
                rec['p'] = price
            if st:
                rec['st'] = st
            items.append(rec)

    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'source': PRICE_URL, 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    priced = sum(1 for x in items if x.get('p') is not None)
    print(f'Сохранено {OUT}: {len(items)} поз., с ценой: {priced}, прямых URL: {direct_hits}')


if __name__ == '__main__':
    main()
