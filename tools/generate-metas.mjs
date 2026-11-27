import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';

const assetsRoot = path.resolve('Assets/DRIVEKE');
const overrides = new Map([
  ['Scripts/UI/BootScreenController.cs', 'a1b2c3d4e5f60718293a4b5c6d7e8f90'],
  ['Scenes/01_Boot.unity', 'bd0f1e2d3c4b5a69788796a5b4c3d2e1'],
]);

function guidFor(relativePath) {
  if (overrides.has(relativePath)) return overrides.get(relativePath);
  return crypto.createHash('sha256').update('DRIVEKE:' + relativePath).digest('hex').slice(0, 32);
}

function writeMonoMeta(file, guid) {
  const content = `fileFormatVersion: 2
guid: ${guid}
MonoImporter:
  externalObjects: {}
  serializedVersion: 2
  defaultReferences: []
  executionOrder: 0
  icon: {instanceID: 0}
  userData:
  assetBundleName:
  assetBundleVariant:
`;
  fs.writeFileSync(file + '.meta', content);
}

function writeDefaultMeta(file, guid) {
  const content = `fileFormatVersion: 2
guid: ${guid}
DefaultImporter:
  externalObjects: {}
  userData:
  assetBundleName:
  assetBundleVariant:
`;
  fs.writeFileSync(file + '.meta', content);
}

function walk(directory) {
  for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
    const full = path.join(directory, entry.name);
    if (entry.isDirectory()) {
      walk(full);
    } else if (entry.name.endsWith('.cs')) {
      const relative = path.relative(assetsRoot, full).split(path.sep).join('/');
      writeMonoMeta(full, guidFor(relative));
    }
  }
}

walk(assetsRoot);
writeDefaultMeta(path.join(assetsRoot, 'Scenes/01_Boot.unity'), guidFor('Scenes/01_Boot.unity'));
console.log('DRIVE KE .meta files generated.');
