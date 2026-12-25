# -*- coding: utf-8 -*-
"""Сбор официального каталога Moxa (moxa.ru.com): EDS/PT/IKS/SFP, NPort, MGate, ioLogik, TCC."""
import concurrent.futures
import gzip
import html as hmod
import json
import os
import re
import ssl
import time
import urllib.request

BASE = 'https://moxa.ru.com'
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'moxa_catalog.json.gz')
CTX = ssl.create_default_context()
CTX.check_hostname = False
CTX.verify_mode = ssl.CERT_NONE
HDR = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0 Safari/537.36'}


def fetch(url, timeout=10):
    time.sleep(0.06)
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout, context=CTX) as r:
        return r.read().decode('utf-8', 'replace')


def clean_txt(s):
    s = hmod.unescape(re.sub(r'<[^>]+>', ' ', s or ''))
    s = s.replace('\u00a0', ' ')
    return re.sub(r'\s+', ' ', s).strip()


def pick_urls(all_urls):
    prods = sorted(set(u for u in all_urls if '/product/' in u))
    buckets = {
        'eds_un': (r'/product/eds-(?:20|30|31|g20|g30)', 70),
        'eds_mg': (r'/product/(?:eds-(?:40|50|51|52|g50|g51)|pt-|iks-)', 80),
        'sfp': (r'/product/sfp-', 25),
        'nport': (r'/product/nport-', 75),
        'mgate': (r'/product/mgate-', 50),
        'iologik': (r'/product/iologik-', 40),
        'conv': (r'/product/(?:tcc-|imc-|uport-)', 30),
    }
    picked = []
    for k, (pat, cap) in buckets.items():
        lst = [u for u in prods if re.search(pat, u, re.I)]
        if len(lst) > cap:
            step = len(lst) / cap
            lst = [lst[int(i * step)] for i in range(cap)]
        picked.extend(lst)
    return sorted(set(picked))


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
    name = desc[:155] if sku.lower() in desc.lower() else f'{sku}: {desc[:125]}'
    if 'moxa' not in name.lower():
        name = f'{name} Moxa'
    price = None
    pm = re.search(r'itemprop="price"[^>]*content="([\d.,]+)"', h)
    if pm:
        try:
            v = float(pm.group(1).replace(',', '.'))
            if v >= 500:
                price = round(v, 2)
        except ValueError:
            pass
    nl = (sku + ' ' + name).lower()
    if any(k in nl for k in ['nport', 'mgate', 'iologik', 'tcc-', 'imc-', 'uport-']):
        cat = 'mx_com'
        if 'nport' in nl:
            grp, ser = 'Серверы NPort (COM→Ethernet)', 'NPort'
        elif 'mgate' in nl:
            grp, ser = 'Шлюзы MGate (Modbus)', 'MGate'
        elif 'iologik' in nl:
            grp, ser = 'Модули ввода/вывода ioLogik', 'ioLogik'
        else:
            grp, ser = 'Конвертеры интерфейсов', 'TCC/IMC'
    else:
        cat = 'mx_eth'
        if 'sfp-' in nl or 'sfp модуль' in nl:
            grp, ser = 'SFP-модули', 'SFP'
        elif 'poe' in nl:
            grp, ser = 'Коммутаторы PoE', 'EDS-PoE'
        elif 'управл' in nl or 'managed' in nl or re.match(r'(?:EDS-[4567]|PT-|IKS-)', sku, re.I):
            grp, ser = 'Управляемые коммутаторы', sku.split('-')[0].upper()
        else:
            grp, ser = 'Неуправляемые коммутаторы', sku.split('-')[0].upper()
    a = {'group': grp, 'series': ser}
    if 'rs-485' in nl or 'rs485' in nl or 'modbus' in nl:
        a['bus'] = 'RS-485 / Modbus'
    return {'s': sku, 'c': cat, 'n': name, 'p': price, 'u': url, 'a': a}


def main():
    sm = fetch(BASE + '/sitemap.xml', timeout=15)
    all_urls = re.findall(r'<loc>(https://moxa\.ru\.com/[^<]+)</loc>', sm)
    urls = pick_urls(all_urls)
    print(f'Moxa sitemap URLs: {len(all_urls)}, selected={len(urls)}', flush=True)
    by_sku = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as ex:
        futs = [ex.submit(parse_product, u) for u in urls]
        done = 0
        for f in concurrent.futures.as_completed(futs):
            done += 1
            if done % 80 == 0:
                print(f'  Moxa progress {done}/{len(urls)} (valid={len(by_sku)})', flush=True)
            rec = f.result()
            if not rec:
                continue
            s = rec['s']
            if s not in by_sku:
                by_sku[s] = rec
    items = sorted(by_sku.values(), key=lambda x: (x['c'], x['s']))
    priced = sum(1 for x in items if x.get('p') is not None)
    by_cat = {}
    for x in items:
        by_cat[x['c']] = by_cat.get(x['c'], 0) + 1
    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'brand': 'Moxa', 'site': BASE, 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    print(f'Saved {OUT}: total={len(items)}, priced={priced}, cats={by_cat}')


if __name__ == '__main__':
    main()
