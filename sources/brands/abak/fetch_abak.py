# -*- coding: utf-8 -*-
"""Загрузка официальной номенклатуры АБАК ПЛК (K2, K3, K3 ПАЗ, ATB, PC.OP) с https://incomsystem.ru."""
import concurrent.futures
import json
import os
import re
import ssl
import time
import urllib.request
from html import unescape

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'modules.json')
CTX = ssl.create_default_context()
UA = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/125.0'}
SITEMAP = 'https://incomsystem.ru/abak_product-sitemap.xml'

CYR_TO_LAT = str.maketrans('АВЕКМНОРСТУХ', 'ABEKMHOPCTYX')
SKIP_SLUGS = {'abak-os', 'abak-rts-2', 'abak-ide', 'abak-fc', '__trashed-2'}


def fetch(url):
    req = urllib.request.Request(url, headers=UA)
    with urllib.request.urlopen(req, timeout=15, context=CTX) as r:
        return r.read().decode('utf-8', 'replace')


def clean(s):
    return re.sub(r'\s+', ' ', unescape(re.sub(r'<[^>]+>', ' ', s))).strip()


def norm_sku(raw):
    # Переводим кириллические двойники (О, А, Т, М, К, С, Р, Е) внутри кода в латиницу
    s = raw.strip()
    m = re.match(r'^((?:[A-ZА-ЯЁa-zа-яё0-9]+\.)+[A-ZА-ЯЁa-zа-яё0-9]+(?:\s+LE)?)(.*)$', s)
    if m:
        code = m.group(1).translate(CYR_TO_LAT).upper()
        rest = m.group(2).strip()
        return code, rest
    return s, ''


def parse_page(url):
    slug = url.rstrip('/').split('/')[-1]
    if slug in SKIP_SLUGS or slug.startswith('__trashed'):
        return None
    time.sleep(0.08)
    html = fetch(url)
    h1m = re.search(r'<h1[^>]*>(.*?)</h1>', html, re.S | re.I)
    h1 = clean(h1m.group(1)) if h1m else ''
    if not h1:
        return None

    # ИВК АБАК+ исполнения K1..K9
    if slug.startswith('ivk-abak-'):
        return {
            's': h1.replace('ИВК АБАК+, исполнение ', 'IVK-ABAK-').strip(),
            'c': 'b_plc',
            'n': f'{h1} (измерительно-вычислительный комплекс, НИЦ «ИНКОМСИСТЕМ»)',
            'u': url,
            'a': {'series': 'ИВК АБАК+', 'group': 'ИВК АБАК+', 'env': 'Abak.IDE / Abak.OS'},
        }

    # Панели оператора PC.OP
    if 'PC.OP.' in h1:
        ms = re.search(r'(PC\.OP\.\d{2}\.\d{2}\.\d{2})', h1.translate(CYR_TO_LAT))
        sku = ms.group(1) if ms else h1
        return {
            's': sku,
            'c': 'b_plc',
            'n': f'Панель оператора {h1} (НИЦ «ИНКОМСИСТЕМ»)',
            'u': url,
            'a': {'series': 'АБАК PC.OP', 'group': 'Панели оператора', 'bus': 'Ethernet / RS-485'},
        }

    # Кросс-платы ATB
    if 'ATB.' in h1.translate(CYR_TO_LAT):
        code_m = re.search(r'(ATB\.[A-Z]{2}\.\d{2}\.\d{2}\.\d{2})', h1.translate(CYR_TO_LAT))
        if not code_m:
            return None
        sku = code_m.group(1)
        is_bar = 'барьер' in h1.lower() or 's-barerami' in slug
        is_rel = 'релейн' in h1.lower()
        kind = sku.split('.')[1]
        ch = int(sku.split('.')[2])
        a = {'series': 'АБАК ATB', 'group': f'Кросс-плата {kind}', 'ch': ch}
        if kind == 'DI':
            a['di'] = ch
        elif kind == 'DO':
            a['do'] = ch
            if is_rel:
                a['out_t'] = 'Реле'
        elif kind == 'AI':
            a['ai'] = ch
        elif kind == 'AO':
            a['ao'] = ch
        suffix = 'с барьерами искрозащиты' if is_bar else ('релейная' if is_rel else 'кроссовая')
        return {
            's': sku,
            'c': 'b_io',
            'n': f'Терминальная плата АБАК {sku} ({suffix}, {ch} кан.)',
            'u': url,
            'a': a,
        }

    # Модули K2.* и K3.*
    code, rest = norm_sku(h1)
    if not re.match(r'^K[23]\.[A-Z]{2,3}\.\d{2}\.', code):
        return None
    is_paz = ('ПАЗ' in rest.upper()) or slug.endswith('-paz')
    is_le = code.endswith(' LE')
    sku = f'{code} (ПАЗ)' if is_paz else code

    # Описание после H1
    after = html[h1m.end():] if h1m else html
    after = re.sub(r'<script[^>]*>.*?</script>|<style[^>]*>.*?</style>', ' ', after, flags=re.S | re.I)
    txt = clean(after)
    head = txt[:240]
    hl = head.lower()

    parts = code.replace(' LE', '').split('.')
    fam, kind = parts[0], parts[1]
    ch = int(parts[3]) if len(parts) >= 4 and parts[3].isdigit() else 0

    series = f'АБАК {fam}' + (' ПАЗ' if is_paz else '')
    cat = 'b_plc' if kind in ('CPU', 'TM', 'IM', 'PM') else 'b_io'
    a = {'series': series}

    if kind == 'CPU':
        a.update(group='ЦПУ (ПАЗ)' if is_paz else 'ЦПУ', env='CODESYS V3.5 / Abak.IDE', bus='Ethernet / RS-485 / CAN', pwr='=24 В')
        desc = f'Модуль центрального процессора АБАК ПЛК {sku}'
    elif kind == 'TM':
        a.update(group='Кросс / питание TBUS', pwr='=24 В')
        desc = f'Модуль терминально-соединительный (питание шины TBUS) АБАК ПЛК {sku}'
    elif kind == 'IM':
        a.update(group='Связь', bus='RS-485 / Ethernet / PROFIBUS')
        desc = f'Интерфейсный модуль АБАК ПЛК {sku}'
    elif kind == 'DI':
        a.update(group='DI (ПАЗ)' if is_paz else 'DI', io_type='DI', ch=ch, di=ch, pwr='=24 В')
        desc = f'Модуль дискретного ввода АБАК ПЛК {sku} ({ch} DI' + (', ПАЗ SIL' if is_paz else '') + (', облегчённый LE' if is_le else '') + ')'
    elif kind == 'DO':
        a.update(group='DO (ПАЗ)' if is_paz else 'DO', io_type='DO', ch=ch, do=ch, out_t='Транзистор')
        desc = f'Модуль дискретного вывода АБАК ПЛК {sku} ({ch} DO, транзистор' + (', ПАЗ SIL' if is_paz else '') + (', облегчённый LE' if is_le else '') + ')'
    elif kind == 'AI':
        is_rtd = 'термосопротивлен' in hl
        is_tc = 'термопар' in hl
        io_t = 'AI (ТС/ТП)' if (is_rtd or is_tc) else 'AI'
        grp = 'AI (ПАЗ)' if is_paz else ('AI (ТС)' if is_rtd else ('AI (ТП)' if is_tc else 'AI'))
        a.update(group=grp, io_type=io_t, ch=ch, ai=ch)
        extra = 'термосопротивления ТС' if is_rtd else ('термопары ТП' if is_tc else 'ток/напряжение')
        desc = f'Модуль аналогового ввода АБАК ПЛК {sku} ({ch} AI, {extra}' + (', ПАЗ SIL' if is_paz else '') + (', LE' if is_le else '') + ')'
    elif kind == 'AO':
        a.update(group='AO (ПАЗ)' if is_paz else 'AO', io_type='AO', ch=ch, ao=ch)
        desc = f'Модуль аналогового вывода АБАК ПЛК {sku} ({ch} AO, 4–20 мА' + (', ПАЗ SIL' if is_paz else '') + (', LE' if is_le else '') + ')'
    elif kind == 'FM':
        a.update(group='FDI / счётчики', io_type='FDI', ch=ch, di=ch)
        desc = f'Модуль частотно-импульсного ввода АБАК ПЛК {sku} ({ch} FDI)'
    else:
        a.update(group=kind)
        desc = f'Модуль АБАК ПЛК {sku}'

    return {'s': sku, 'c': cat, 'n': desc, 'u': url, 'a': a}


def main():
    sm = fetch(SITEMAP)
    urls = [u for u in re.findall(r'<loc>(.*?)</loc>', sm) if '__trashed' not in u]
    print(f'Incomsystem sitemap URLs: {len(urls)}')
    items = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=5) as ex:
        for res in ex.map(parse_page, urls):
            if not res:
                continue
            key = res['s']
            # Не перезаписываем более чистым URL существующий дубль (например k2-ao-00-08-00 vs -2)
            if key not in items:
                items[key] = res
            elif res['u'].endswith('-2/') and not items[key]['u'].endswith('-2/'):
                continue
    modules = sorted(items.values(), key=lambda x: (x['a'].get('series', ''), x['s']))
    with open(OUT, 'w', encoding='utf-8') as f:
        json.dump({'date': '25.12.2026', 'source': 'https://incomsystem.ru', 'modules': modules}, f, ensure_ascii=False, indent=2)
    by_ser = {}
    for m in modules:
        sr = m['a'].get('series', '?')
        by_ser[sr] = by_ser.get(sr, 0) + 1
    print(f'Saved {len(modules)} ABAK modules -> {OUT}')
    print('  By series:', by_ser)


if __name__ == '__main__':
    main()
