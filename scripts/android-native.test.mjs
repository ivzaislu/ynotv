import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, mkdir, writeFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { androidAbis, validateElf, validateNativeDirectory } from './android-native.mjs';

function fixture(abi) {
  const identity = androidAbis[abi];
  const bytes = Buffer.alloc(64);
  bytes.set([0x7f, 69, 76, 70, identity.elfClass, 1, 1]);
  bytes.writeUInt16LE(3, 16);
  bytes.writeUInt16LE(identity.machine, 18);
  return bytes;
}

test('accepts each Android ABI and rejects cross-architecture libraries', () => {
  for (const abi of Object.keys(androidAbis)) {
    assert.doesNotThrow(() => validateElf(fixture(abi), abi));
    for (const other of Object.keys(androidAbis).filter(other => other !== abi)) {
      assert.throws(() => validateElf(fixture(other), abi), /ABI/);
    }
  }
});

test('rejects DLLs, truncated files, big endian ELF and executables', () => {
  assert.throws(() => validateElf(Buffer.from('MZ'), 'arm64-v8a'), /ELF/);
  for (const [offset, value] of [[5, 2], [6, 0], [16, 2]]) {
    const bytes = fixture('arm64-v8a');
    bytes[offset] = value;
    assert.throws(() => validateElf(bytes, 'arm64-v8a'), /ABI/);
  }
  assert.throws(() => validateElf(fixture('arm64-v8a'), '../invalid'), /Unsupported/);
});

test('requires libmpv and checks every packaged shared dependency', async () => {
  const root = await mkdtemp(path.join(tmpdir(), 'ynotv-native-'));
  try {
    const directory = path.join(root, 'arm64-v8a');
    await mkdir(directory);
    await assert.rejects(validateNativeDirectory(root, 'arm64-v8a'), /Missing/);
    await writeFile(path.join(directory, 'libmpv.so'), fixture('arm64-v8a'));
    await assert.rejects(validateNativeDirectory(root, 'arm64-v8a'), /libavcodec.so/);
    await writeFile(path.join(directory, 'libavcodec.so'), fixture('arm64-v8a'));
    assert.deepEqual((await validateNativeDirectory(root, 'arm64-v8a')).sort(), ['libavcodec.so', 'libmpv.so']);
    await writeFile(path.join(directory, 'libavcodec.so'), fixture('x86_64'));
    await assert.rejects(validateNativeDirectory(root, 'arm64-v8a'), /libavcodec.so/);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
