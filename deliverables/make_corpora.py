#!/usr/bin/env python3
"""Prepare two reproducible corpora for the NDJSON benchmark."""

import json
from pathlib import Path


root = Path(__file__).resolve().parents[1]
output = root / 'results'
output.mkdir(exist_ok=True)
sample = root / 'simdjson/jsonexamples/twitter.json'
statuses = json.loads(sample.read_text(encoding='utf-8'))['statuses']
with (output / 'twitter.ndjson').open('w', encoding='utf-8') as file:
    for status in statuses * 30:
        file.write(json.dumps(status, ensure_ascii=False, separators=(',', ':')) + '\n')
with (output / 'telemetry.ndjson').open('w', encoding='utf-8') as file:
    for i in range(16_000):
        data = {'id': i, 'retweet_count': i % 23, 'temperature': 18.625 + (i % 40) / 8,
                'online': i % 11 != 0, 'location': 'North warehouse', 'note': f'sensor {i % 200}'}
        file.write(json.dumps(data, separators=(',', ':')) + '\n')
