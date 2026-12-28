// Makes the npm packages from what has been built, in artifacts/npm: one per
// platform found in native/, plus the main one that depends on them. Publishes
// nothing.
import { execFileSync } from 'node:child_process';
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const root = join(import.meta.dirname, '..');
const source = join(root, 'packages/hello-rust');
const out = join(root, 'artifacts/npm');
const readJson = (file) => JSON.parse(readFileSync(file, 'utf8'));
const pack = (dir) =>
  execFileSync('npm', ['pack', '--silent', '--pack-destination', out], {
    cwd: dir,
    stdio: ['ignore', 'inherit', 'inherit'],
  });

const manifest = readJson(join(source, 'package.json'));
const { binaryName } = manifest.napi;
if (!existsSync(join(source, 'dist/index.js')))
  throw new Error('Run `pnpm build` first.');

rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });

// napi-rs writes one package.json per target, with its os, cpu and libc.
rmSync(join(source, 'npm'), { recursive: true, force: true });
execFileSync('pnpm', ['exec', 'napi', 'create-npm-dirs'], {
  cwd: source,
  stdio: 'inherit',
});

const optionalDependencies = {};
let packed = 0;
for (const target of readdirSync(join(source, 'npm'))) {
  const dir = join(source, 'npm', target);
  const { name } = readJson(join(dir, 'package.json'));
  optionalDependencies[name] = manifest.version;
  const addon = `${binaryName}.${target}.node`;
  if (!existsSync(join(source, 'native', addon))) continue;
  cpSync(join(source, 'native', addon), join(dir, addon));
  pack(dir);
  packed += 1;
}
if (packed === 0) throw new Error('No add-on was built.');

const stage = mkdtempSync(join(tmpdir(), 'pack-'));
try {
  const { devDependencies, napi, scripts, ...published } = manifest;
  writeFileSync(
    join(stage, 'package.json'),
    JSON.stringify({ ...published, optionalDependencies }, null, 2),
  );
  for (const file of manifest.files)
    cpSync(join(source, file), join(stage, file), { recursive: true });
  pack(stage);
} finally {
  rmSync(stage, { recursive: true, force: true });
}
