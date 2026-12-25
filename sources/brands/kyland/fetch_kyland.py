# -*- coding: utf-8 -*-
"""Сбор официального каталога Kyland (kyland.com.ru): пром. Ethernet SICOM, Opal, KIEN, KPS, IGSFP, Aquam."""
import concurrent.futures
import gzip
import html as hmod
import json
import os
import re
import ssl
import urllib.request

BASE = 'https://kyland.com.ru'
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'kyland_catalog.json.gz')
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


def pick_urls(all_urls):
    prods = sorted(set(u for u in all_urls if '/product/' in u))
    core_kw = ('opal', 'sicom', 'kien', 'kps', 'igsfp', 'sfp', 'aquam', 'pts', 'drp', 'kwp', 'kpc', 'kom')
    core = [u for u in prods if any(k in u.lower() for k in core_kw)]
    if len(core) > 450:
        step = len(core) / 450
        core = [core[int(i * step)] for i in range(450)]
    return core


def parse_product(url):
    try:
        h = fetch(url)
    except Exception:
        return None
    hm = re.search(r'<h1[^>]*>(.*?)</h1>', h, re.S)
    md = re.search(r'name="description"\s+content="([^"]+)"', h, re.I)
    ti = re.search(r'<title[^>]*>(.*?)</title>', h, re.S)
    sku = clean_txt(hm.group(1)) if hm else ''
    if not sku or len(sku) < 3:
        return None
    sku = sku[:32]
    desc = clean_txt(md.group(1)) if md else clean_txt(ti.group(1) if ti else '')
    desc = re.sub(r'\s*-\s*купить.*$', '', desc, flags=re.I).strip()
    if sku.lower() in desc.lower():
        name = desc[:150]
    else:
        name = f'{sku}: {desc[:120]}' if desc else f'{sku} Kyland'
    if 'kyland' not in name.lower():
        name = f'{name} Kyland'
    # Strict price extraction (> 500 ₽) from explicit price blocks only
    price = None
    for pat in [
        r'itemprop="price"[^>]*content="([\d.,]+)"',
        r'class="[^"]*(?:product-price|price__val|card-price|price-new)[^"]*"[^>]*>[^0-9]{0,20}([\d\s]{3,10}(?:[.,]\d{1,2})?)',
    ]:
        pm = re.search(pat, h, re.I)
        if pm:
            try:
                v = float(pm.group(1).replace(' ', '').replace('\u00a0', '').replace(',', '.'))
                if 500 <= v <= 1e7:
                    price = round(v, 2)
                    break
            except ValueError:
                pass
    nl = (sku + ' ' + name).lower()
    if 'sfp' in nl:
        grp, ser = 'SFP-модули', 'IGSFP'
    elif 'opal' in nl:
        grp, ser = 'Неуправляемые коммутаторы Opal', 'Opal'
    elif 'sicom' in nl:
        grp, ser = 'Управляемые коммутаторы SICOM', 'SICOM'
    elif 'kien' in nl:
        grp, ser = 'Управляемые коммутаторы KIEN', 'KIEN'
    elif 'kps' in nl:
        grp, ser = 'Серверы COM/Ethernet KPS', 'KPS'
    elif 'pts' in nl:
        grp, ser = 'Синхронизация времени PTP', 'PTS'
    else:
        grp, ser = 'Пром. сеть Kyland', 'Kyland'
    a = {'group': grp, 'series': ser}
    if '61850' in nl:
        a['bus'] = 'МЭК 61850'
    return {'s': sku, 'c': 'ky_eth', 'n': name, 'p': price, 'u': url, 'a': a}


def main():
    sm = fetch(BASE + '/sitemap.xml', timeout=15)
    all_urls = re.findall(r'<loc>(https://kyland\.com\.ru/[^<]+)</loc>', sm)
    urls = pick_urls(all_urls)
    print(f'Kyland sitemap URLs: {len(all_urls)}, selected={len(urls)}')
    by_sku = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=12) as ex:
        for rec in ex.map(parse_product, urls):
            if not rec:
                continue
            s = rec['s']
            cur = by_sku.get(s)
            if cur is None or (cur.get('p') is None and rec.get('p') is not None):
                by_sku[s] = rec
    items = sorted(by_sku.values(), key=lambda x: x['s'])
    priced = sum(1 for x in items if x.get('p') is not None)
    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'brand': 'Kyland', 'site': BASE, 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    print(f'Saved {OUT}: total={len(items)}, priced={priced}')


if __name__ == '__main__':
    main()
