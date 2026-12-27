// SPDX-License-Identifier: BSD-3-Clause
import {execFileSync} from 'node:child_process';
execFileSync(process.platform==='win32'?'python':'python3',
  ['scripts/import_release.py',...process.argv.slice(2)],{stdio:'inherit'});
