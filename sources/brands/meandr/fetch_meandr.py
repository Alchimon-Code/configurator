# -*- coding: utf-8 -*-
"""Загрузка официального прайс-листа Меандр (meandr.ru/prices) и карты сайта sitemap.xml.

Результат: sources/brands/meandr/meandr_catalog.json.gz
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
OUT = os.path.join(HERE, 'meandr_catalog.json.gz')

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


def translit(s):
    return ''.join(CYR_LAT.get(ch, ch) for ch in s.lower())


def slug_norm(s):
    return re.sub(r'[^a-z0-9]+', '', translit(s))


def classify(group, name):
    hay = (group + ' ' + name).lower()
    if re.search(r'(?:узм|уздп|ркн|ркф|рнпп|авр|мавр|рвф|азу|фаз|перенапряж|напряжен|дуг|искрен|защиты от|выбор[аы]? фаз)', hay):
        return 'z_prot'
    return 'z_relay'


def parse_xlsx_sheet(data):
    zf = zipfile.ZipFile(io.BytesIO(data))
    names = zf.namelist()
    sst = []
    if 'xl/sharedStrings.xml' in names:
        root = ET.fromstring(zf.read('xl/sharedStrings.xml'))
        for si in root:
            if si.tag.endswith('}si'):
                sst.append(''.join(t.text or '' for t in si.iter() if t.tag.endswith('}t')))
    sh = sorted(n for n in names if 'worksheets/sheet' in n)[0]
    root = ET.fromstring(zf.read(sh))
    rows = []
    for row in root.iter():
        if not row.tag.endswith('}row'):
            continue
        cols = {}
        for c in row:
            if not c.tag.endswith('}c'):
                continue
            ref = ''.join(ch for ch in c.attrib.get('r', '') if ch.isalpha())
            t = c.attrib.get('t', '')
            val = ''
            for ch in c:
                if ch.tag.endswith('}v') and ch.text:
                    val = sst[int(ch.text)] if t == 's' else ch.text
                elif ch.tag.endswith('}is'):
                    val = ''.join(x.text or '' for x in ch.iter() if x.tag.endswith('}t'))
            if val.strip():
                cols[ref] = val.strip()
        if cols:
            rows.append(cols)
    return rows


def build_sitemap_index():
    xml_txt = fetch('https://meandr.ru/sitemap.xml').decode('utf-8', 'ignore')
    locs = re.findall(r'<loc>(.*?)</loc>', xml_txt)
    # skip non-product utility pages
    skip = {'/', '/about', '/contact', '/prices', '/price', '/products', '/index', '/publication', '/news'}
    idx = []
    for u in locs:
        u = u.replace('http://', 'https://', 1).strip()
        path = urllib.parse.urlparse(u).path.rstrip('/')
        if not path or path in skip or '/files/' in path or '/node/' in path:
            continue
        slug = path.rsplit('/', 1)[-1]
        sn = slug_norm(slug)
        if len(sn) >= 3:
            idx.append((sn, u))
    # longer slugs first for more exact match
    idx.sort(key=lambda kv: -len(kv[0]))
    return idx


def find_url(model, sm_idx):
    # extract primary model code, e.g. "УЗМ-51М", "РКН-3-17-15", "ВЛ-64М"
    first_tok = model.split()[0].strip(' ,;()')
    m_norm = slug_norm(first_tok)
    if len(m_norm) >= 4:
        for sn, u in sm_idx:
            if m_norm == sn or m_norm in sn:
                return u
    # try prefix before second dash (e.g., rkn317, rkf03)
    parts = [p for p in re.split(r'[\s\-_/]+', first_tok) if p]
    if len(parts) >= 2:
        p2 = slug_norm(parts[0] + parts[1])
        if len(p2) >= 4:
            for sn, u in sm_idx:
                if p2 in sn:
                    return u
    if parts:
        p1 = slug_norm(parts[0])
        if len(p1) >= 3:
            for sn, u in sm_idx:
                if p1 in sn:
                    return u
    return 'https://meandr.ru/search/node/' + urllib.parse.quote(first_tok)


def main():
    prices_html = fetch('https://meandr.ru/prices').decode('utf-8', 'ignore')
    xls_links = re.findall(r'href="([^"]+\.xlsx)"', prices_html, re.I)
    if not xls_links:
        raise RuntimeError('Не найдена ссылка на .xlsx прайс на meandr.ru/prices')
    cur_links = [u for u in xls_links if 'current' in u.lower()]
    xls_url = urllib.parse.urljoin('https://meandr.ru', cur_links[-1] if cur_links else xls_links[0])
    print('Скачиваю прайс Меандр:', xls_url)
    xlsx_data = fetch(xls_url, timeout=30)
    rows = parse_xlsx_sheet(xlsx_data)
    sm_idx = build_sitemap_index()
    print(f'Строк в прайсе: {len(rows)}, страниц в sitemap: {len(sm_idx)}')

    items = []
    seen = set()
    cur_group = ''
    started = False
    direct_urls = 0
    for r in rows:
        a = r.get('A', '').strip()
        b = r.get('B', '').strip()
        c = r.get('C', '').strip()
        d = r.get('D', '').strip()
        if not started:
            if 'Артикул' in a and 'Номенклатура' in b:
                started = True
            continue
        # group header row
        if a and not b and not d:
            cur_group = a[:80]
            continue
        if not b:
            continue
        # price
        price = None
        if d:
            try:
                pv = float(d.replace(' ', '').replace(',', '.'))
                if pv > 0:
                    price = round(pv, 2) if not pv.is_integer() else int(pv)
            except ValueError:
                price = None
        if price is None and not re.match(r'^\d{8,14}$', a):
            # sub-header row
            cur_group = (a or b)[:80]
            continue
        sku = a if a else re.sub(r'\s+', '-', b)[:40]
        if sku in seen:
            continue
        seen.add(sku)

        cat = classify(cur_group, b)
        first_tok = b.split()[0].strip(' ,;()')
        series = re.split(r'[\s\-_/]+', first_tok)[0][:20]
        attrs = {'series': series}
        if cur_group:
            attrs['group'] = cur_group
        mc = re.search(r'(?:^|[^\d.,])(\d+(?:[.,]\d+)?)\s*[AА](?:[^\wА-Яа-яЁё]|$)', b)
        if mc:
            try:
                cv = float(mc.group(1).replace(',', '.'))
                if 0.1 <= cv <= 1600:
                    attrs['cur'] = int(cv) if cv.is_integer() else cv
            except ValueError:
                pass
        mv = re.search(r'((?:AC/DC|AC|DC)?\s*\d{2,3}(?:/\d{2,3})?\s*[ВV])', b, re.I)
        if mv:
            attrs['pwr'] = re.sub(r'\s+', '', mv.group(1).upper()).replace('V', 'В')
        st = 'Заказная' if c.lower() == 'нет' else None
        url = find_url(b, sm_idx)
        if '/search/' not in url:
            direct_urls += 1
        rec = {
            'c': cat,
            's': sku,
            'n': b if 'меандр' in b.lower() else f'{b} МЕАНДР',
            'a': attrs,
            'u': url,
        }
        if price is not None:
            rec['p'] = price
        if st:
            rec['st'] = st
        items.append(rec)

    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'source': xls_url, 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    priced = sum(1 for x in items if x.get('p') is not None)
    print(f'Сохранено {OUT}: {len(items)} поз., с ценой: {priced}, прямых URL: {direct_urls}')


if __name__ == '__main__':
    main()
