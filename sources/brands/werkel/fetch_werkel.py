# -*- coding: utf-8 -*-
"""Сбор официального каталога Werkel (werkel.ru): модульная автоматика, рамки, механизмы, умный дом, Gallant IP44."""
import concurrent.futures
import gzip
import html as hmod
import json
import os
import re
import ssl
import urllib.request

BASE = 'https://werkel.ru'
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'werkel_catalog.json.gz')
CTX = ssl.create_default_context()
CTX.check_hostname = False
CTX.verify_mode = ssl.CERT_NONE
HDR = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0 Safari/537.36'}


def fetch(url, timeout=14):
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout, context=CTX) as r:
        return r.read().decode('utf-8', 'replace')


def clean_txt(s):
    s = hmod.unescape(re.sub(r'<[^>]+>', ' ', s or ''))
    s = s.replace('\u00a0', ' ')
    return re.sub(r'\s+', ' ', s).strip()


def parse_price(s):
    if not s:
        return None
    t = clean_txt(s)
    m = re.search(r'(\d[\d\s]{0,8}(?:[.,]\d{1,2})?)\s*(?:₽|руб)', t)
    if not m:
        return None
    raw = m.group(1).replace(' ', '').replace(',', '.')
    try:
        v = float(raw)
        return round(v, 2) if 0 < v < 1e7 else None
    except ValueError:
        return None


def detect_color(text):
    t = text.lower()
    for kw, lbl in [
        ('белый матовый', 'Белый матовый'),
        ('белая матовая', 'Белый матовый'),
        ('белый хром', 'Белый / хром'),
        ('белый', 'Белый'), ('белая', 'Белый'), ('белое', 'Белый'),
        ('черный матовый', 'Черный матовый'), ('чёрный матовый', 'Черный матовый'),
        ('черный хром', 'Черный / хром'), ('черный с серебром', 'Черный / серебро'),
        ('черный', 'Черный'), ('чёрный', 'Черный'), ('черная', 'Черный'),
        ('шампань', 'Шампань'),
        ('серебр', 'Серебро'), ('silver', 'Серебро'),
        ('графит', 'Графит'),
        ('айвори', 'Айвори'), ('ivory', 'Айвори'), ('слоновая кость', 'Айвори'),
        ('золотой', 'Золото'), ('золото', 'Золото'),
        ('бронз', 'Бронза'),
        ('хром', 'Хром'),
        ('никeль', 'Никель'), ('никель', 'Никель'),
        ('венге', 'Венге'), ('бук', 'Бук'), ('дуб', 'Дуб'),
        ('серый', 'Серый'), ('коричнев', 'Коричневый'),
    ]:
        if kw in t:
            return lbl
    return None


def detect_mech_group(name, path):
    t = (name + ' ' + path).lower()
    if 'umnyy-dom' in t or 'умн' in t or 'wi-fi' in t or 'zigbee' in t:
        return 'Умный дом'
    if 'gallant' in t:
        return 'Накладные IP44 (Gallant)'
    if 'vintage' in t or '/retro' in t:
        return 'Vintage / Retro'
    if 'lyuchki' in t or 'лючок' in t or 'rozetochnyi-blok' in t or 'розеточный блок' in t:
        return 'Лючки и блоки'
    if 'korobki-dlya-nakladnogo' in t or 'коробка' in t or 'суппорт' in t:
        return 'Коробки и аксессуары'
    if 'терморегулятор' in t:
        return 'Терморегуляторы'
    if 'диммер' in t or 'светорегулятор' in t:
        return 'Диммеры'
    if 'led' in t or 'подсветк' in t:
        return 'LED-подсветка'
    if 'розетк' in t:
        return 'Розетки'
    if 'выключател' in t or 'переключател' in t or 'кнопк' in t:
        return 'Выключатели'
    return 'Механизмы и аксессуары'


def detect_mod_group(name, path):
    t = (name + ' ' + path).lower()
    if 'smart-' in t or 'умн' in t:
        return 'Умные автоматы'
    if 'differencial' in t or 'авдт' in t or 'дифференц' in t:
        return 'АВДТ (дифавтоматы)'
    if '/uzo' in t or 'узо' in t:
        return 'УЗО'
    if 'contactor' in t or 'контактор' in t:
        return 'Контакторы'
    return 'Автоматические выключатели'


def detect_frame_series(name, path):
    for slug, label in [
        ('acrylic', 'Acrylic'), ('alumax', 'Alumax'), ('aluminium', 'Aluminium'),
        ('baguette', 'Baguette'), ('diamant', 'Diamant'), ('elite', 'Elite'),
        ('favorit-runda', 'Favorit Runda'), ('favorit', 'Favorit'), ('fiore', 'Fiore'),
        ('hammer', 'Hammer'), ('legend', 'Legend'), ('platinum', 'Platinum'),
        ('senso', 'Senso'), ('slab', 'Slab'), ('snabb-basic', 'Snabb Basic'),
        ('snabb', 'Snabb'), ('split', 'Split'), ('stark', 'Stark'), ('stream', 'Stream'),
    ]:
        if f'/{slug}' in path.lower() or slug.replace('-', ' ') in name.lower():
            return label
    return 'Werkel'


def extract_sku_from_url(href):
    # e.g. ...-w901p166-a062457
    m = re.search(r'-((?:w|wl)[a-z0-9]{4,14})-a\d{5,7}$', href, re.I)
    if m:
        return m.group(1).upper()
    m2 = re.search(r'-(a\d{5,7})$', href, re.I)
    return m2.group(1).upper() if m2 else None


def clean_name(raw, sku):
    n = clean_txt(raw)
    if sku:
        n = re.sub(rf'^{re.escape(sku)}\s*[/\-:]?\s*', '', n, flags=re.I)
        n = re.sub(rf'^{re.escape(sku)}\s+', '', n, flags=re.I)
    n = re.sub(r'^W[A-Z0-9]{4,12}\s+W[A-Z0-9]{4,12}\s*[/\-:]?\s*', '', n, flags=re.I)
    return n.strip(' /:-')


def parse_modular_page(path):
    url = BASE + path
    h = fetch(url)
    m = h[h.find('<main'):h.find('</main>')] if '<main' in h else h
    out = []
    for tr in re.findall(r'<tr[^>]*product-row[^>]*>.*?</tr>', m, re.S):
        hm = re.search(r'href="(/catalog/[^"]+-a\d{5,7})"', tr)
        if not hm:
            continue
        href = hm.group(1)
        am = re.search(r'alt="([^"]+)"', tr)
        sku = extract_sku_from_url(href)
        if not sku:
            continue
        # Extract SKU cell text too
        tds = [clean_txt(x) for x in re.findall(r'<td[^>]*>(.*?)</td>', tr, re.S)]
        if len(tds) >= 2 and re.match(r'^W[A-Z0-9-]{4,16}$', tds[1], re.I):
            sku = tds[1].upper()
        name = clean_name(am.group(1) if am else ' '.join(tds[1:6]), sku)
        if 'werkel' not in name.lower():
            name = f'{name} Werkel'
        price = parse_price(tr)
        attrs = {'group': detect_mod_group(name, path), 'series': 'Modular Werkel'}
        dp = re.search(r'data-poles="([^"]+)"', tr)
        da = re.search(r'data-amper="([^"]+)"', tr)
        du = re.search(r'data-unplug="([^"]+)"', tr)
        if dp:
            attrs['poles'] = dp.group(1)
        if da:
            try:
                v = float(da.group(1).replace(',', '.'))
                attrs['cur'] = int(v) if v.is_integer() else v
            except ValueError:
                pass
        if du and du.group(1):
            attrs['icu'] = f"{du.group(1).replace('.', ',')} кА"
        cm = re.search(r'\b([BCD])\b', name)
        if cm and attrs['group'] in ('Автоматические выключатели', 'АВДТ (дифавтоматы)'):
            attrs['curve'] = cm.group(1)
        lm = re.search(r'(\d+)\s*мА', name, re.I)
        if lm:
            attrs['leak'] = int(lm.group(1))
        out.append({'s': sku, 'c': 'wk_mod', 'n': name, 'p': price, 'u': BASE + href, 'a': attrs})
    return out


def parse_catalog_cards(path, cat):
    url = BASE + path
    h = fetch(url)
    m = h[h.find('<main'):h.find('</main>')] if '<main' in h else h
    out = []
    # 1. Explicit product item blocks (usually frames & priced leaf pages)
    m_clean = re.sub(r'<script[^>]*>.*?</script>', '', m, flags=re.S | re.I)
    blocks = re.findall(r'<div[^>]+data-product-item-id="[^"]+"[^>]*>.*?(?=<div[^>]+data-product-item-id="|<footer|</main|$)', m_clean, re.S)
    seen_hrefs = set()
    for blk in blocks:
        hm = re.search(r'href="(/catalog/[^"]+-a\d{5,7})"', blk)
        if not hm:
            continue
        href = hm.group(1)
        if href in seen_hrefs:
            continue
        seen_hrefs.add(href)
        sku = extract_sku_from_url(href)
        am = re.search(r'alt="([^"]+)"', blk)
        raw_name = am.group(1) if am else ''
        if not raw_name:
            pm = re.search(r'<p[^>]*>(.*?)</p>', blk, re.S)
            raw_name = pm.group(1) if pm else sku or ''
        if not sku:
            continue
        name = clean_name(raw_name, sku)
        if len(name) < 5:
            continue
        if 'werkel' not in name.lower():
            name = f'{name} Werkel'
        price = parse_price(blk)
        attrs = {}
        if cat == 'wk_frame':
            attrs['series'] = detect_frame_series(name, href)
            pm = re.search(r'на\s*(\d)\s*пост', name, re.I)
            attrs['group'] = f'Рамка {pm.group(1)} пост' if pm else 'Рамка'
        else:
            attrs['group'] = detect_mech_group(name, href)
            if 'gallant' in (name + href).lower():
                attrs['series'] = 'Gallant IP44'
                attrs['ip'] = 'IP44'
            elif 'vintage' in (name + href).lower():
                attrs['series'] = 'Vintage'
            elif '/retro' in href.lower():
                attrs['series'] = 'Retro'
            elif 'umnyy-dom' in href.lower() or 'умн' in name.lower():
                attrs['series'] = 'Smart Home'
            else:
                attrs['series'] = 'Werkel'
        col = detect_color(name + ' ' + href)
        if col:
            attrs['color'] = col
        ipm = re.search(r'IP\s*(\d{2})', name, re.I)
        if ipm:
            attrs['ip'] = f'IP{ipm.group(1)}'
        out.append({'s': sku, 'c': cat, 'n': name, 'p': price, 'u': BASE + href, 'a': attrs})

    # 2. Fallback: any product links not captured inside data-product-item-id
    for hm in re.finditer(r'<a[^>]+href="(/catalog/[^"]+-a\d{5,7})"[^>]*>(.*?)</a>', m_clean, re.S):
        href, inner = hm.group(1), hm.group(2)
        if href in seen_hrefs:
            continue
        seen_hrefs.add(href)
        sku = extract_sku_from_url(href)
        if not sku:
            continue
        am = re.search(r'alt="([^"]+)"', inner)
        raw_name = am.group(1) if am else clean_txt(inner)
        if not raw_name or clean_name(raw_name, sku) == '':
            seg = m_clean[max(0, hm.start() - 100):min(len(m_clean), hm.end() + 450)]
            pm = re.search(r'<p[^>]*class="[^"]*mb-1[^"]*"[^>]*>(.*?)</p>', seg, re.S)
            if pm:
                raw_name = clean_txt(pm.group(1))
            else:
                am2 = re.search(r'alt="([^"]+)"', seg)
                raw_name = am2.group(1) if am2 else ''
        name = clean_name(raw_name, sku)
        if len(name) < 5:
            continue
        if 'werkel' not in name.lower():
            name = f'{name} Werkel'
        seg_p = m_clean[hm.start():min(len(m_clean), hm.end() + 600)]
        price = parse_price(seg_p)
        attrs = {}
        if cat == 'wk_frame':
            attrs['series'] = detect_frame_series(name, href)
            pm = re.search(r'на\s*(\d)\s*пост', name, re.I)
            attrs['group'] = f'Рамка {pm.group(1)} пост' if pm else 'Рамка'
        else:
            attrs['group'] = detect_mech_group(name, href)
            if 'gallant' in (name + href).lower():
                attrs['series'] = 'Gallant IP44'
                attrs['ip'] = 'IP44'
            elif 'vintage' in (name + href).lower():
                attrs['series'] = 'Vintage'
            elif '/retro' in href.lower():
                attrs['series'] = 'Retro'
            elif 'umnyy-dom' in href.lower() or 'умн' in name.lower():
                attrs['series'] = 'Smart Home'
            else:
                attrs['series'] = 'Werkel'
        col = detect_color(name + ' ' + href)
        if col:
            attrs['color'] = col
        ipm = re.search(r'IP\s*(\d{2})', name, re.I)
        if ipm:
            attrs['ip'] = f'IP{ipm.group(1)}'
        out.append({'s': sku, 'c': cat, 'n': name, 'p': price, 'u': BASE + href, 'a': attrs})
    return out


def discover_subcats(parent_path):
    h = fetch(BASE + parent_path)
    m = h[h.find('<main'):h.find('</main>')] if '<main' in h else h
    links = sorted(set(re.findall(r'href="(/catalog/[^"#?]+)"', m)))
    return [u.rstrip('/') for u in links if u.startswith(parent_path) and u.rstrip('/') != parent_path and not re.search(r'-a\d{5,7}$', u)]


def main():
    mod_pages = [
        '/catalog/modulnoe-oborudovanie/avtomaticheskie-vykljuchateli',
        '/catalog/modulnoe-oborudovanie/uzo',
        '/catalog/modulnoe-oborudovanie/differencialnye-avtomaty',
        '/catalog/modulnoe-oborudovanie/contactors',
        '/catalog/modulnoe-oborudovanie/smart-avtomaticheskie-vyklyuchateli',
    ]
    frame_roots = discover_subcats('/catalog/built-in/frames') + ['/catalog/retro/ramki/favorit-runda', '/catalog/retro/ramki/legend']
    mech_pages = [
        '/catalog/umnyy-dom/rozetki',
        '/catalog/umnyy-dom/dimmery',
        '/catalog/umnyy-dom/sensornye-vyklyuchateli',
        '/catalog/umnyy-dom/termoregulyatory',
        '/catalog/vintage',
        '/catalog/retro/aksessuary',
        '/catalog/lyuchki',
        '/catalog/rozetochnyi-blok',
        '/catalog/built-in/korobki-dlya-nakladnogo-montazha',
        '/catalog/built-in/accessories',
    ]
    mech_pages += discover_subcats('/catalog/built-in/mechanisms')
    mech_pages += discover_subcats('/catalog/nakladnye-rozetki-i-vyklyuchateli-gallant')
    mech_pages = sorted(set(mech_pages))

    # Expand frame sub-color leaf pages (discover from product URL parent folders too!)
    def discover_frame_leaves(root_path):
        h = fetch(BASE + root_path)
        m = h[h.find('<main'):h.find('</main>')] if '<main' in h else h
        subs = set()
        for u in re.findall(r'href="(/catalog/[^"#?]+-a\d{5,7})"', m):
            subs.add(u.rsplit('/', 1)[0])
        if not subs:
            for u in re.findall(r'href="(/catalog/[^"#?]+)"', m):
                u = u.rstrip('/')
                if u.startswith(root_path) and u != root_path:
                    subs.add(u)
        return sorted(subs) if subs else [root_path]

    frame_pages = list(frame_roots)
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as ex:
        for leaves in ex.map(discover_frame_leaves, frame_roots):
            frame_pages.extend(leaves)
    frame_pages = sorted(set(frame_pages))

    print(f'Werkel pages: mod={len(mod_pages)}, frames={len(frame_pages)}, mech={len(mech_pages)}')
    items_by_sku = {}

    def merge(recs):
        for r in recs:
            s = r['s']
            cur = items_by_sku.get(s)
            if cur is None:
                items_by_sku[s] = r
            else:
                if cur.get('p') is None and r.get('p') is not None:
                    cur['p'] = r['p']
                if len(r.get('n', '')) > len(cur.get('n', '')):
                    cur['n'] = r['n']

    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as ex:
        futs = []
        for p in mod_pages:
            futs.append(ex.submit(parse_modular_page, p))
        for p in frame_pages:
            futs.append(ex.submit(parse_catalog_cards, p, 'wk_frame'))
        for p in mech_pages:
            futs.append(ex.submit(parse_catalog_cards, p, 'wk_mech'))
        for f in concurrent.futures.as_completed(futs):
            try:
                merge(f.result())
            except Exception as e:
                print('WARN:', e)

    items = sorted(items_by_sku.values(), key=lambda x: (x['c'], x['s']))
    priced = sum(1 for x in items if x.get('p') is not None)
    by_cat = {}
    for x in items:
        by_cat[x['c']] = by_cat.get(x['c'], 0) + 1
    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'brand': 'Werkel', 'site': BASE, 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    print(f'Saved {OUT}: total={len(items)}, priced={priced}, cats={by_cat}')


if __name__ == '__main__':
    main()
