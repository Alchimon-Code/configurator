# -*- coding: utf-8 -*-
"""Сбор официального каталога ИЦ «Энергосервис» (enip2.ru): ЭНИП-2, ЭНМВ-1, ЭНМИ, ЭНКС-3, ЭНКМ-3, шкафы ЭНТМ."""
import concurrent.futures
import gzip
import html as hmod
import json
import os
import re
import ssl
import urllib.request

BASE = 'https://enip2.ru'
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'energoservis_catalog.json.gz')
CTX = ssl.create_default_context()
CTX.check_hostname = False
CTX.verify_mode = ssl.CERT_NONE
HDR = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0 Safari/537.36'}


def fetch(url, timeout=12):
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout, context=CTX) as r:
        return r.read().decode('utf-8', 'replace')


def clean_txt(s):
    s = hmod.unescape(re.sub(r'<[^>]+>', ' ', s or ''))
    s = s.replace('\u00a0', ' ')
    return re.sub(r'\s+', ' ', s).strip()


def detect_group(title, path):
    t = (title + ' ' + path).lower()
    if 'энтм' in t or 'cabinet' in t or 'шкаф' in t:
        return 'Шкафы телемеханики ЭНТМ'
    if 'энкс' in t or 'энкм' in t or 'успд' in t or 'контроллер' in t:
        return 'Контроллеры и УСПД ЭНКС/ЭНКМ'
    if 'энмв' in t or 'модуль' in t or 'тс/ту' in t:
        return 'Модули ТС/ТУ ЭНМВ'
    if 'энми' in t or 'индикатор' in t or 'панель' in t:
        return 'Индикаторы ЭНМИ'
    if 'энип' in t or 'преобразовател' in t or 'измер' in t:
        return 'Измерительные преобразователи ЭНИП'
    if 'эцит' in t or 'цит' in t:
        return 'ЦИТ и ретрансляторы'
    return 'Телемеханика Энергосервис'


def detect_series(title):
    for pat, ser in [
        (r'ЭНИП-?2', 'ЭНИП-2'), (r'ЭНИП', 'ЭНИП'),
        (r'ЭНМВ-?1', 'ЭНМВ-1'), (r'ЭНМВ', 'ЭНМВ'),
        (r'ЭНКС', 'ЭНКС'), (r'ЭНКМ', 'ЭНКМ'),
        (r'ЭНМИ', 'ЭНМИ'), (r'ЭНТМ', 'ЭНТМ'),
        (r'ЭЦИТ', 'ЭЦИТ'),
    ]:
        if re.search(pat, title, re.I):
            return ser
    return 'Энергосервис'


def extract_model(title, slug):
    m = re.search(r'\b(ЭН[А-ЯЁ]{1,3}[\-\s]?[0-9]+(?:\.[0-9]+)?[A-Za-zА-Яа-яЁё0-9\-]*|ЭЦИТ[\-\s]?[0-9]+[A-Za-zА-Яа-яЁё0-9\-]*|ENIP[\-0-9A-Za-z.]*|ENMV[\-0-9A-Za-z.]*)\b', title)
    if m:
        return re.sub(r'\s+', '-', m.group(1).strip()).upper()[:24]
    return slug.upper()[:24]


def parse_page(path):
    url = BASE + path
    try:
        h = fetch(url)
    except Exception:
        return None
    hm = re.search(r'<h1[^>]*>(.*?)</h1>', h, re.S)
    title = clean_txt(hm.group(1)) if hm else ''
    if not title or 'не найдена' in title.lower() or len(title) < 3:
        return None
    md = re.search(r'name="description"\s+content="([^"]+)"', h, re.I)
    desc = clean_txt(md.group(1)) if md else ''
    # Avoid plain section index names like "Измерения" if no model inside
    slug = path.rstrip('/').split('/')[-1]
    if path.count('/') <= 2 and slug == 'production':
        return None
    protos = []
    txt_all = (title + ' ' + desc).lower()
    if '60870-5-104' in txt_all or '104' in txt_all:
        protos.append('МЭК 104')
    if '61850' in txt_all:
        protos.append('МЭК 61850')
    if 'modbus' in txt_all:
        protos.append('Modbus')
    sku = extract_model(title + ' ' + desc, slug)
    disp_name = title
    if desc and len(title) < 18 and desc.lower() != title.lower():
        disp_name = f'{title} — {desc[:95]}'
    if 'энергосервис' not in disp_name.lower():
        disp_name = f'{disp_name} (Энергосервис)'
    a = {'group': detect_group(title + ' ' + desc, path), 'series': detect_series(title + ' ' + desc)}
    if protos:
        a['bus'] = ', '.join(protos)
    return {'s': sku, 'c': 'es_tm', 'n': disp_name, 'p': None, 'u': url, 'a': a}


def main():
    h0 = fetch(BASE + '/production/')
    paths = set(re.findall(r'href="(/production/[^"#?]+/)"', h0))
    # Crawl 1 level deeper to find all product pages
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as ex:
        def get_sub(p):
            try:
                hp = fetch(BASE + p)
                return set(re.findall(r'href="(/production/[^"#?]+/)"', hp))
            except Exception:
                return set()
        for subs in ex.map(get_sub, list(paths)):
            paths.update(subs)
    paths = sorted(p for p in paths if p != '/production/')
    print(f'Energoservis /production/ URLs: {len(paths)}')

    by_sku = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as ex:
        for rec in ex.map(parse_page, paths):
            if not rec:
                continue
            s = rec['s']
            if s in by_sku:
                slug = rec['u'].rstrip('/').split('/')[-1].upper()[:8]
                alt = f'{s}-{slug}'
                if alt not in by_sku:
                    rec['s'] = alt
                    by_sku[alt] = rec
            else:
                by_sku[s] = rec
    items = sorted(by_sku.values(), key=lambda x: x['s'])
    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'brand': 'Энергосервис', 'site': BASE, 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    print(f'Saved {OUT}: total={len(items)}')


if __name__ == '__main__':
    main()
