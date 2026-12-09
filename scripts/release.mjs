import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';

const version = process.argv[2];
if (!version || !/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$/.test(version)) {
  console.error('Masukkan versi semver, contoh: npm run release -- 0.7.2');
  process.exit(1);
}

const run = (command, args, options = {}) => execFileSync(command, args, { stdio: 'inherit', ...options });
const output = (command, args) => execFileSync(command, args, { encoding: 'utf8' }).trim();
const git = (...args) => output('git', args);
const tag = `v${version}`;

if (git('branch', '--show-current') !== 'main') {
  console.error('Release harus dijalankan dari branch main agar commit dan tag dirilis dari branch utama.');
  process.exit(1);
}
if (git('status', '--porcelain')) {
  console.error('Working tree belum bersih. Commit atau stash perubahan terlebih dahulu sebelum release.');
  process.exit(1);
}
if (git('remote', 'get-url', 'origin') === '') {
  console.error('Remote origin tidak ditemukan.');
  process.exit(1);
}
try {
  git('rev-parse', '--verify', `refs/tags/${tag}`);
  console.error(`Tag ${tag} sudah ada secara lokal.`);
  process.exit(1);
} catch (error) {
  if (error.status !== 128) throw error;
}
try {
  run('git', ['ls-remote', '--exit-code', '--tags', 'origin', `refs/tags/${tag}`]);
  console.error(`Tag ${tag} sudah ada di origin.`);
  process.exit(1);
} catch (error) {
  if (error.status !== 2) throw error;
}

const packageJson = JSON.parse(readFileSync('package.json', 'utf8'));
const packageLock = JSON.parse(readFileSync('package-lock.json', 'utf8'));
const tauriConfig = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'));
packageJson.version = version;
packageLock.version = version;
if (packageLock.packages?.['']) packageLock.packages[''].version = version;
tauriConfig.version = version;
writeFileSync('package.json', `${JSON.stringify(packageJson, null, 2)}\n`);
writeFileSync('package-lock.json', `${JSON.stringify(packageLock, null, 2)}\n`);
writeFileSync('src-tauri/tauri.conf.json', `${JSON.stringify(tauriConfig, null, 2)}\n`);

const cargoToml = readFileSync('src-tauri/Cargo.toml', 'utf8');
writeFileSync('src-tauri/Cargo.toml', cargoToml.replace(/(\[package\][\s\S]*?\nversion\s*=\s*)"[^"]+"/, `$1"${version}"`));
const cargoLock = readFileSync('src-tauri/Cargo.lock', 'utf8');
writeFileSync('src-tauri/Cargo.lock', cargoLock.replace(/(\[\[package\]\]\nname = "my-sudoku"\nversion = )"[^"]+"/, `$1"${version}"`));

run('git', ['add', 'package.json', 'package-lock.json', 'src-tauri/tauri.conf.json', 'src-tauri/Cargo.toml', 'src-tauri/Cargo.lock']);
run('git', ['commit', '-m', `chore(release): ${tag}`]);
run('git', ['push', 'origin', 'main']);
run('git', ['tag', '-a', tag, '-m', `mySudoku ${tag}`]);
run('git', ['push', 'origin', tag]);
console.log(`Release ${tag} dipush. GitHub Actions akan membangun paket semua OS dan menerbitkan GitHub Release.`);
