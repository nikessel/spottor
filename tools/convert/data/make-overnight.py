"""Write overnight.json: who ruled each decision written on the night of 2026-11-25.

Reads the driver's data (items.py: the source of each decision) and its state file (the id each
decision and its interim assumption got). Run once; the converter reads only the JSON.
Usage: python3 -I make-overnight.py /root/spottor-build > overnight.json
"""
import json
import sys
import importlib.util

build = sys.argv[1]
spec = importlib.util.spec_from_file_location('items', f'{build}/items.py')
items = importlib.util.module_from_spec(spec)
spec.loader.exec_module(items)
state = json.load(open(f'{build}/state.json'))

out = {}
for d in items.D:
    key = f"dec:{d['area']}:{d['ref']}"
    did = state[key]
    if d['src'] == 'N':
        out[did] = {'ruled_by': 'human'}
    else:
        out[did] = {'ruled_by': 'agent',
                    'confidence': d['src'][1].replace('-', '_'),
                    'assumption': state[f'asm:{key}']}
json.dump({'decisions': dict(sorted(out.items()))}, sys.stdout, indent=2)
print()
