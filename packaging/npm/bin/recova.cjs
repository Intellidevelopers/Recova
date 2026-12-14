#!/usr/bin/env node
'use strict';
const { spawnSync } = require('node:child_process');
const { join } = require('node:path');
const platforms = {
  'linux-x64': 'linux-x64/recova',
  'darwin-arm64': 'darwin-arm64/recova',
  'win32-x64': 'win32-x64/recova.exe'
};
const executable = platforms[process.platform + '-' + process.arch];
if (!executable) {
  console.error('RECOVA supports Linux x64 (glibc), Windows x64 and macOS Apple Silicon. Other platforms require a source build.');
  process.exit(1);
}
const child = spawnSync(join(__dirname, '..', 'native', executable), process.argv.slice(2), { stdio: 'inherit' });
if (child.error) {
  console.error('Unable to start the bundled RECOVA executable. Check platform compatibility and file permissions.');
}
process.exitCode = child.status ?? (child.signal === 'SIGINT' ? 130 : 1);
