import { readFile, readdir } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const androidAbis = {
  'arm64-v8a': { elfClass: 2, machine: 183 },
  'armeabi-v7a': { elfClass: 1, machine: 40 },
  x86_64: { elfClass: 2, machine: 62 },
  x86: { elfClass: 1, machine: 3 },
};

// This validates identity, not libmpv symbols, codecs, API level or runtime compatibility.
export function validateElf(bytes, abi) {
  const expected = androidAbis[abi];
  if (!expected) throw new Error('Unsupported Android ABI: ' + abi);
  const minSize = expected.elfClass === 2 ? 64 : 52;
  if (bytes.length < minSize || !bytes.subarray(0, 4).equals(Buffer.from([0x7f, 69, 76, 70]))) {
    throw new Error('Expected an ELF shared library, not a desktop binary');
  }
  if (bytes[4] !== expected.elfClass || bytes[5] !== 1 || bytes[6] !== 1 ||
      bytes.readUInt16LE(16) !== 3 || bytes.readUInt16LE(18) !== expected.machine) {
    throw new Error('ELF identity does not match Android ABI ' + abi);
  }
}

export async function validateNativeDirectory(root, abi) {
  if (!androidAbis[abi]) throw new Error('Unsupported Android ABI: ' + abi);
  const directory = path.join(root, abi);
  const entries = await readdir(directory);
  for (const required of ['libmpv.so', 'libavcodec.so']) {
    if (!entries.includes(required)) throw new Error('Missing ' + path.join(directory, required));
  }
  const libraries = entries.filter(name => name.endsWith('.so'));
  for (const name of libraries) {
    try { validateElf(await readFile(path.join(directory, name)), abi); }
    catch (error) { throw new Error(name + ': ' + error.message); }
  }
  return libraries;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const root = process.env.YNOTV_ANDROID_JNI_LIBS ||
    fileURLToPath(new URL('../plugins/tauri-plugin-android-tv/android/src/main/jniLibs', import.meta.url));
  const abi = process.argv[2] || 'arm64-v8a';
  try {
    const libraries = await validateNativeDirectory(root, abi);
    console.log(abi + ': ELF identity verified for ' + libraries.join(', '));
    console.log('Playback, exported symbols and transitive dependencies remain unverified.');
  } catch (error) {
    console.error('Android native preflight failed: ' + error.message);
    process.exitCode = 1;
  }
}
