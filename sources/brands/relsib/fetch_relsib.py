# -*- coding: utf-8 -*-
"""Сбор официального каталога НПК «РЭЛСИБ» (relsib.com): датчики, терморегуляторы, регистраторы EClerk."""
import concurrent.futures
import gzip
import html as hmod
import json
import os
import re
import ssl
import urllib.request

BASE = 'https://relsib.com'
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'relsib_catalog.json.gz')
CTX = ssl.create_default_context()
CTX.check_hostname = False
CTX.verify_mode = ssl.CERT_NONE
HDR = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0 Safari/537.36'}


def fetch(url, timeout=10):
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout, context=CTX) as r:
        return r.read().decode('utf-8', 'replace')


def clean_txt(s):
    s = hmod.unescape(re.sub(r'<[^>]+>', ' ', s or ''))
    s = s.replace('\u00a0', ' ')
    return re.sub(r'\s+', ' ', s).strip()


def extract_model(title, slug):
    # Try model codes like УПТ-01, ИТ-8, EClerk-M-T, ИВИТ-М, РМТ-39, ДТ-10
    m = re.search(r'\b((?:EClerk|IVIT|Relsib)[A-Za-z0-9.\-]*|[А-ЯA-ZЁ]{2,6}(?:-[А-ЯA-ZЁ0-9.]+)+)\b', title)
    if m and len(m.group(1)) <= 24:
        return m.group(1)
    return slug.upper()[:24]


def detect_series(title):
    for pat, ser in [
        (r'EClerk', 'EClerk'),
        (r'ИВИТ|IVIT', 'ИВИТ'),
        (r'РМТ', 'РМТ'),
        (r'ИТ-', 'ИТ'),
        (r'УПТ|УПР', 'УПТ/УПР'),
        (r'ДТС|ДТП|ДТ-|ТСП|ТХА', 'Датчики Т°'),
        (r'БП', 'БП РЭЛСИБ'),
    ]:
        if re.search(pat, title, re.I):
            return ser
    return 'РЭЛСИБ'


def parse_product(url):
    h = fetch(url)
    hm = re.search(r'<h1[^>]*>(.*?)</h1>', h, re.S)
    if not hm:
        return None
    title = clean_txt(hm.group(1))
    if not title or len(title) < 4:
        return None
    slug = url.rstrip('/').split('/')[-1]
    bc = [clean_txt(x) for x in re.findall(r'itemprop="name"[^>]*>(.*?)<', h)]
    group = 'КИПиА'
    for part in bc[2:-1]:
        if part and part.lower() not in ('главная', 'каталог товаров'):
            group = part
            break
    price = None
    pm = re.search(r'itemprop="price"[^>]*content="([\d.,]+)"', h)
    if pm:
        try:
            v = float(pm.group(1).replace(',', '.'))
            if v > 0:
                price = round(v, 2)
        except ValueError:
            pass
    sku = extract_model(title, slug)
    name = title if 'рэлсиб' in title.lower() else f'{title} РЭЛСИБ'
    return {
        's': sku,
        'c': 'rs_kip',
        'n': name,
        'p': price,
        'u': url,
        'a': {'group': group, 'series': detect_series(title)},
    }


def main():
    sm = fetch(BASE + '/sitemap-iblock-13.xml', timeout=15)
    urls = sorted(set(re.findall(r'<loc>(https://relsib\.com/product/[^<]+)</loc>', sm)))
    print(f'Relsib sitemap URLs: {len(urls)}')
    by_sku = {}
    ok = 0
    with concurrent.futures.ThreadPoolExecutor(max_workers=10) as ex:
        futs = {ex.submit(parse_product, u): u for u in urls}
        for f in concurrent.futures.as_completed(futs):
            try:
                rec = f.result()
                if not rec:
                    continue
                ok += 1
                s = rec['s']
                if s in by_sku:
                    # Keep unique slug-suffixed SKU to avoid losing distinct models
                    slug = rec['u'].rstrip('/').split('/')[-1][:10].upper()
                    alt = f'{s}-{slug}'
                    if alt not in by_sku:
                        rec['s'] = alt
                        by_sku[alt] = rec
                else:
                    by_sku[s] = rec
            except Exception:
                pass
    items = sorted(by_sku.values(), key=lambda x: x['s'])
    priced = sum(1 for x in items if x.get('p') is not None)
    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'brand': 'РЭЛСИБ', 'site': BASE, 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    print(f'Saved {OUT}: total={len(items)} (fetched_ok={ok}), priced={priced}')


if __name__ == '__main__':
    main()
