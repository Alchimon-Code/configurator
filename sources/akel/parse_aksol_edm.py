"""ВА57-AKSOL ЭДМ/РМП/ТМ (каталог 07.2026): коды заказа и аксессуары.
Позиция: строка с 6-значным артикулом → обозначение (ВА57-AKSOL-…) → полное наименование (In, Icu, исполнение).
Аксессуар: артикул → короткое наименование → описание (строки до следующего артикула)."""
import re, os, json

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, 'new', 'ВА57_ЭДМ_РМП_ТМ_07.2026.txt')
DESIG = re.compile(r'ВА57-AKSOL(690V)?-(\d{2,3})-(\d{3,4})(ЭДМ|РМП|ТММ|ТМД|ТМР|ТМ|ЭМ|ЭБ)(\d+)-(СТ|ЦВИ|ВБ)')
MOUNT = {'СТ': 'стационарный', 'ЦВИ': 'втычный', 'ВБ': 'выкатной'}
ACC_PREFIX = re.compile(r'^(КСС|КАС|ККС|НР|РМН|КВН|КВВ|МП\d|РПВ|РСУ|МБ|ПР|ВЗП|ЦВИ|ВБ\d|ВБ/|МБИ|МПД|БП|МИТ|ЭВ)')


def parse(path=SRC):
    L = open(path, encoding='utf-8', errors='replace').read().split('\n')
    codes = [i for i, l in enumerate(L) if re.fullmatch(r'\d{6}', l.strip())]
    page_at, page = {}, 0
    for i, l in enumerate(L):
        m = re.match(r'=== PAGE (\d+) ===', l)
        if m:
            page = int(m.group(1))
        page_at[i] = page
    items, accs, bad = [], [], []
    for k, i in enumerate(codes):
        art = L[i].strip()
        end = codes[k + 1] if k + 1 < len(codes) else len(L)
        nxt = next((x.strip() for x in L[i + 1:end] if x.strip() and not x.startswith('=== PAGE')), '')
        if nxt.startswith('ВА57'):
            d = DESIG.search(nxt)
            if not d:
                bad.append(('обозначение не разобрано', art, nxt)); continue
            volt, icu, typ, trip, cur_code, mt = d.groups()
            body = ' '.join(x.strip() for x in L[i + 2:end] if x.strip() and not x.startswith('=== PAGE'))
            # полное наименование: In и Icu (в строке может быть перенос)
            mi = re.search(r'In\s*=\s*(\d+)\s*A', body)
            mic = re.search(r'Icu\s*=\s*(\d+)', body)
            maf = re.search(r'(\d{3,4})AF', body)
            if not (mi and mic and maf):
                bad.append(('нет In/Icu/AF', art, body[:120])); continue
            cur, icu_f, frame = int(mi.group(1)), int(mic.group(1)), int(maf.group(1))
            if icu_f != int(icu):
                bad.append(('Icu не совпал', art, icu, icu_f)); continue
            poles = '4P' if d.group(3).endswith('04') else '3P'  # 103/203/403/603/1603 — 3P, 104/…/1604 — 4P
            items.append(dict(s=art, desig=nxt, icu=int(icu), trip=trip, cur=cur, frame=frame, poles=poles,
                              mount=MOUNT[mt], volt='690V' if volt else None, pg=page_at.get(i, 0),
                              src='ВА57_ЭДМ_РМП_ТМ_07.2026'))
        elif ACC_PREFIX.match(nxt):
            desc = ' '.join(x.strip() for x in L[i + 2:end] if x.strip() and not x.startswith('=== PAGE'))
            if page_at.get(i, 0) < 32:
                continue  # таблицы характеристик до раздела «КОДЫ ЗАКАЗА» (стр. 32+): не аксессуары заказа
            accs.append(dict(s=art, n=nxt, desc=desc[:300], pg=page_at.get(i, 0), src='ВА57_ЭДМ_РМП_ТМ_07.2026'))
    return items, accs, bad


if __name__ == '__main__':
    items, accs, bad = parse()
    print('items', len(items), 'dup', len(items) - len({i['s'] for i in items}))
    print('accs', len(accs), 'dup', len(accs) - len({a['s'] for a in accs}))
    print('bad', len(bad))
    for b in bad[:10]: print(b)
    json.dump({'items': items, 'acc': accs}, open(os.path.join(HERE, 'aksol_edm_items.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=0)
