import { spawn } from 'node:child_process';
import { existsSync, rmSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const port = process.env.SUBHUB_TEST_PORT;
if (!port || !/^\d+$/.test(port)) {
  throw new Error('SUBHUB_TEST_PORT must be set to an integer');
}

const binary = resolve(process.env.SUBHUB_TEST_BINARY || 'target/debug/subhub');
if (!existsSync(binary)) {
  throw new Error(`SubHub test binary does not exist: ${binary}`);
}

const dataDir = mkdtempSync(join(tmpdir(), `subhub-browser-${port}-`));
const child = spawn(
  binary,
  ['--host', '127.0.0.1', '--port', port, '--config-dir', dataDir],
  {
    env: {
      ...process.env,
      SUBHUB_ALLOW_REGISTRATION: process.env.SUBHUB_TEST_ALLOW_REGISTRATION || 'false',
    },
    stdio: 'inherit',
  },
);

let shuttingDown = false;

function removeTestData() {
  rmSync(dataDir, { recursive: true, force: true });
}

function shutdown(signal) {
  if (shuttingDown) return;
  shuttingDown = true;
  child.kill(signal);
  setTimeout(() => child.kill('SIGKILL'), 5_000).unref();
}

process.on('SIGTERM', () => shutdown('SIGTERM'));
process.on('SIGINT', () => shutdown('SIGINT'));

child.on('error', (error) => {
  removeTestData();
  throw error;
});

child.on('exit', (code, signal) => {
  removeTestData();
  if (shuttingDown) process.exit(0);
  console.error(`SubHub test server exited unexpectedly: code=${code} signal=${signal}`);
  process.exit(code || 1);
});
