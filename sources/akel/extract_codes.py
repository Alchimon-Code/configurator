"""Извлекает пары (артикул, наименование) из текстов каталогов АКЭЛ (new/*.txt).
Артикул — 6 цифр, стоящая отдельной строкой. Наименование — следующие текстовые строки
до следующего артикула или числовой строки (ток / кА / номер страницы)."""
import re, glob, json, os, sys

D = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'new') + os.sep
CODE = re.compile(r'^\s*(\d{6})\s*$')
NUMLIKE = re.compile(r'^\s*[\d\s.,/]+\s*$')
SKIP = re.compile(r'Артикул|Наи?ен|Коды заказа|полюсн|^ln$|кА$|=== PAGE|^\s*$|Номинальный|Ток|ВА\d{2}\s*$', re.I)
PREF = re.compile(r'^(ВА|BA|ВН|МС|MC|HBSOL|BА|КАС|КСС|КСУ|МПЗ|МП|РМП|НР|ЭДМ|ЭМ|ДК|AX|AL|AXL|Расцепитель|Контакт|Контактор|Моторный|Аксессуар|Блок|Тепловое|Реле|Выключатель|Шина|Модуль)', re.I)


def pairs(text, src):
    lines = text.split('\n')
    out = []
    page = 0
    i = 0
    while i < len(lines):
        m = re.match(r'=== PAGE (\d+) ===', lines[i])
        if m:
            page = int(m.group(1)); i += 1; continue
        c = CODE.match(lines[i])
        if c:
            buf = []
            j = i + 1
            while j < len(lines):
                t = lines[j].strip()
                if CODE.match(lines[j]) or NUMLIKE.match(lines[j]) or re.match(r'=== PAGE', lines[j]):
                    break
                if t and not SKIP.search(t):
                    buf.append(t)
                j += 1
            name = ' '.join(buf).strip()
            if name and PREF.match(name):
                out.append({'sku': c.group(1), 'name': name, 'page': page, 'src': src})
            i = j
            continue
        i += 1
    return out


if __name__ == '__main__':
    res = []
    for f in sorted(glob.glob(D + '*.txt')):
        t = open(f, encoding='utf-8', errors='replace').read()
        res += pairs(t, os.path.basename(f)[:-4])
    json.dump(res, open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'new_pairs.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=0)
    from collections import Counter
    print(len(res), Counter(r['src'] for r in res).most_common())
