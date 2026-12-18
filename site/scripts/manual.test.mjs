import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { build } from './manual.mjs';

const site = resolve(dirname(fileURLToPath(import.meta.url)), '..');

test('the committed manual pages are the ones docs/manual generates', { skip: !existsSync(join(site, '..', 'docs', 'manual')) }, () => {
  for (const [file, text] of build()) {
    assert.equal(readFileSync(join(site, file), 'utf8'), text, `${file} is stale: run pnpm manual`);
  }
});
