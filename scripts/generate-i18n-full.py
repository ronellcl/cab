#!/usr/bin/env python3
"""
Full CAB report i18n generator.
Translates ALL visible text (not just headings) to EN, FR, DE.
Usage: python3 /home/ronell/docker-infra/nginx-router/www/richardonell.cl/generate-i18n-full.py
"""

import re, os, json

SRC = '/home/ronell/docker-infra/nginx-router/www/richardonell.cl/cab-report.html'
DEST = '/home/ronell/docker-infra/nginx-router/www/richardonell.cl'

# ─── Translation map: ES → {EN, FR, DE} ───
# Read from external JSON if it exists, otherwise use built-in map
MAP_PATH = os.path.join(DEST, 'i18n_map.json')

def load_map():
    if os.path.exists(MAP_PATH):
        with open(MAP_PATH, 'r') as f:
            return json.load(f)
    return {}

def save_map(m):
    with open(MAP_PATH, 'w') as f:
        json.dump(m, f, ensure_ascii=False, indent=2)

def translate_html(html, lang):
    """Apply translations from the map to HTML."""
    map_data = load_map()
    
    for es_text, tr in map_data.items():
        if lang in tr and es_text in html:
            translated = tr[lang]
            html = html.replace(es_text, translated)
    
    # Set html lang attribute
    html = re.sub(r'<html[^>]*>', f'<html lang="{lang}">', html, count=1)
    
    return html

def extract_and_map():
    """
    Extract all text nodes from HTML, build the translation map,
    and generate EN/FR/DE files.
    """
    with open(SRC, 'r') as f:
        html = f.read()
    
    # Remove non-text content
    clean = re.sub(r'<(script|style|canvas)[^>]*>.*?</\1>', '', html, flags=re.DOTALL)
    
    # Extract all text between >...<
    nodes = re.findall(r'>([^<]{8,})<', clean)
    nodes = [n.strip() for n in nodes if n.strip()]
    
    # Deduplicate
    seen = set()
    unique = []
    for n in nodes:
        first60 = n[:80]
        if first60 not in seen and not n.startswith('<') and not n.startswith('{') and not n.startswith('/*'):
            seen.add(first60)
            unique.append(n)
    
    # Build/load map
    map_data = load_map()
    
    # Add any missing ES entries
    new_count = 0
    for text in unique:
        if text not in map_data:
            map_data[text] = {'es': text, 'en': text, 'fr': text, 'de': text}
            new_count += 1
    
    if new_count > 0:
        save_map(map_data)
    
    print(f"Map has {len(map_data)} entries ({new_count} new)")
    
    # Generate files
    for lang in ['en', 'fr', 'de']:
        result = translate_html(html, lang)
        suffix = f'.{lang}.html' if lang != 'es' else '.html'
        out_path = os.path.join(DEST, f'cab-report{suffix}')
        with open(out_path, 'w') as f:
            f.write(result)
        print(f"Generated: cab-report{suffix}")
    
    # Also update ES
    result = translate_html(html, 'es')
    with open(SRC, 'w') as f:
        f.write(result)
    print(f"Updated: cab-report.html (ES)")

    # Show untranslated entries (need manual translation)
    untranslated = [(k, v) for k, v in map_data.items() 
                    if v.get('en') == k and len(k) > 5 and not any(c in k for c in '<>{}()[]|\\`')]
    print(f"\nUntranslated entries: {len(untranslated)}")
    for t in untranslated[:20]:
        print(f"  {t[0][:80]}")

if __name__ == '__main__':
    extract_and_map()
