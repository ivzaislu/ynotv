// Source generation only. Never invoke android build/dev, Gradle or an APK task here.
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const cargo = spawnSync('cargo', ['--version'], { encoding: 'utf8' });
if (cargo.error || cargo.status !== 0) {
  console.error('Android source generation requires Cargo. Install the Rust toolchain first.');
  process.exit(1);
}
for (const variable of ['JAVA_HOME', 'ANDROID_HOME', 'NDK_HOME']) {
  if (!process.env[variable] || !existsSync(process.env[variable])) {
    console.error('Set ' + variable + ' to an installed Android development prerequisite.');
    process.exit(1);
  }
}
const result = spawnSync(process.execPath, [
  fileURLToPath(new URL('../node_modules/@tauri-apps/cli/tauri.js', import.meta.url)),
  'android', 'init', '--ci', '--skip-targets-install',
], { cwd: fileURLToPath(new URL('../packages/app', import.meta.url)), stdio: 'inherit' });
if (result.error) console.error(result.error.message);
process.exitCode = result.status ?? 1;
