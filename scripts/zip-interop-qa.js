'use strict';
const assert = require('node:assert/strict');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { readZip } = require('../src/zip-lite');

const generated = spawnSync('python', [path.join(__dirname, 'zip-interop-fixtures.py')], {
  encoding: 'utf8', maxBuffer: 1024 * 1024, timeout: 30000,
});
assert.ifError(generated.error);
assert.equal(generated.status, 0, generated.stderr);
const archives = JSON.parse(generated.stdout);
assert.equal(archives.length, 24);
let entries = 0, rejected = 0;
for (const row of archives) {
  const bytes = Buffer.from(row.archive, 'base64');
  const zip = readZip(bytes);
  assert.equal(row.entries.length, 6);
  assert.deepEqual(zip.names, row.entries.map(([name]) => name));
  for (const [name, encoded] of row.entries) {
    const expected = Buffer.from(encoded, 'base64');
    assert.deepEqual(zip.get(name), expected);
    assert.strictEqual(zip.get(name), zip.get(name), 'valid reads retain existing cache semantics');
    assert.equal(zip.meta(name).method, row.method);
    assert.equal(Boolean(zip.meta(name).flags & 8), row.stream);
    entries++;
  }
  // Damage only the first central CRC in the independently generated ZIP.
  // No content is reconstructed; another valid entry must remain readable.
  const corrupt = Buffer.from(bytes);
  const end = corrupt.length - row.comment_bytes - 22;
  assert.equal(corrupt.readUInt32LE(end), 0x06054b50);
  const central = corrupt.readUInt32LE(end + 16);
  assert.equal(corrupt.readUInt32LE(central), 0x02014b50);
  corrupt.writeUInt32LE((corrupt.readUInt32LE(central + 16) ^ 1) >>> 0, central + 16);
  const damaged = readZip(corrupt);
  assert.throws(() => damaged.get(row.entries[0][0]), /checksum mismatch/);
  assert.deepEqual(damaged.get(row.entries[1][0]), Buffer.from(row.entries[1][1], 'base64'));
  rejected++;
}
assert.equal(entries, 144);
assert.equal(rejected, 24);
console.log(`${archives.length} Python-produced ZIPs / ${entries} exact entries / ${rejected} corrupted CRCs rejected`);
