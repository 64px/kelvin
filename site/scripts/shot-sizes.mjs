import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const SHOT_WIDTHS = [800, 1280, 1920];

const shots = JSON.parse(readFileSync('public/shots/index.json', 'utf8'));
for (const { name, width, height } of shots) {
  for (const w of SHOT_WIDTHS.filter((w) => w < width)) {
    const h = Math.round((height * w) / width);
    execFileSync('cwebp', ['-quiet', '-q', '85', '-m', '6', '-sharp_yuv', '-resize', `${w}`, `${h}`, `public/shots/${name}.webp`, '-o', `public/shots/${name}-${w}.webp`]);
  }
}
