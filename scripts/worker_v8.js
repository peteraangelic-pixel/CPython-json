// Minimal V8/Node glue driven by the Rust benchmark controller.
'use strict';
const fs = require('fs');

function measure(fn, input) {
  const expected = fn(input);
  fn(input); // Warm up inline caches and TurboFan before timing.
  const start = process.hrtime.bigint();
  let iterations = 0;
  let elapsed = 0;
  while (elapsed < 0.075) {
    for (let i = 0; i < 24; i++) {
      fn(input);
    }
    iterations += 24;
    elapsed = Number(process.hrtime.bigint() - start) / 1e9;
  }
  const check = fn(input);
  if (typeof check === 'string' && check !== expected) {
    throw new Error('inconsistent serialization');
  }
  return elapsed / iterations;
}

const mode = process.argv[2];
if (mode === 'info') {
  process.stdout.write(JSON.stringify({
    node: process.version,
    v8: process.versions.v8,
    arch: process.arch,
    platform: process.platform,
  }));
} else if (mode === 'parse') {
  const doc = fs.readFileSync(0, 'utf8');
  console.log(measure(JSON.parse, doc));
} else if (mode === 'stringify') {
  const doc = fs.readFileSync(0, 'utf8');
  const obj = JSON.parse(doc);
  console.log(measure(JSON.stringify, obj));
} else {
  throw new Error(`unknown mode: ${mode}`);
}
