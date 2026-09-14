import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync, rmSync, writeFileSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { compile } from '@vue/compiler-dom';

const root = resolve(import.meta.dirname, '..');
const sourcePath = join(root, 'web/index.source.html');
const outputPaths = {
  html: join(root, 'public/index.html'),
  css: join(root, 'public/assets/app.css'),
  render: join(root, 'public/assets/render.js'),
  app: join(root, 'public/assets/app.js'),
};
const checkOnly = process.argv.includes('--check');
const packageDocument = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
for (const [dependency, expectedVersion] of Object.entries({
  '@playwright/test': '1.62.1',
  '@vue/compiler-dom': '3.5.21',
  codemirror: '5.65.16',
  tailwindcss: '3.4.17',
  vue: '3.5.21',
})) {
  if (packageDocument.devDependencies?.[dependency] !== expectedVersion) {
    throw new Error(`${dependency} must remain exactly pinned to ${expectedVersion}`);
  }
}
for (const [relativePath, expectedHash] of Object.entries({
  'public/vendor/vue-3.5.21/vue.global.prod.js': '4a715c2f7bdc8a3309c2f82bc3291f33f8f4d8e7ab02a7d4b6588b5f7650f772',
  'public/vendor/codemirror-5.65.16/codemirror.min.js': 'f102bb61fb2ac45c3a611847edd9948faad0ab22a83a2dfa9974be5031079b15',
  'public/vendor/codemirror-5.65.16/javascript.min.js': '99b46f351b4b1ce8a14cdf04fe4235ecb429b5b7b986867034a7dc195a710a58',
  'public/vendor/codemirror-5.65.16/codemirror.min.css': '11077112ab6955d29fe41085c62365c7d4a2f00a570c7475e2aec2a8cbc85fc4',
  'public/vendor/codemirror-5.65.16/dracula.min.css': 'ba8d009adc9d54938ea88252c099a2b773ed3a4f5515ae9c2f937a8a4cb399df',
})) {
  const actualHash = createHash('sha256')
    .update(readFileSync(join(root, relativePath)))
    .digest('hex');
  if (actualHash !== expectedHash) throw new Error(`Vendored asset checksum mismatch: ${relativePath}`);
}
let source = readFileSync(sourcePath, 'utf8');
const templateNames = [
  'auth',
  'subscriptions',
  'converter',
  'rules',
  'clients',
  'logs',
  'settings',
];
for (const templateName of templateNames) {
  const marker = `<!-- @include:${templateName} -->`;
  if (!source.includes(marker)) throw new Error(`Missing template include: ${templateName}`);
  source = source.replace(
    marker,
    readFileSync(join(root, 'web/templates', `${templateName}.html`), 'utf8'),
  );
}
if (source.includes('<!-- @include:')) throw new Error('Unknown template include remains');

const requiredIndex = (text, marker, from = 0) => {
  const index = text.indexOf(marker, from);
  if (index === -1) throw new Error(`Missing build marker: ${marker}`);
  return index;
};

const appStart = requiredIndex(source, '<div id="app"');
const appOpenEnd = requiredIndex(source, '>', appStart);
const mainScriptStart = source.lastIndexOf('\n  <script>');
if (mainScriptStart === -1) throw new Error('Missing application script');
const appClose = source.lastIndexOf('\n  </div>', mainScriptStart);
if (appClose === -1) throw new Error('Missing #app closing tag');
const template = source.slice(appOpenEnd + 1, appClose);

const mainScriptOpenEnd = requiredIndex(source, '>', mainScriptStart);
const mainScriptEnd = requiredIndex(source, '</script>', mainScriptOpenEnd);
let appSource = source.slice(mainScriptOpenEnd + 1, mainScriptEnd).trimStart();
const componentTemplateMarker = 'template: `';
const componentTemplateStart = requiredIndex(appSource, componentTemplateMarker)
  + componentTemplateMarker.length;
const componentTemplateEnd = requiredIndex(
  appSource,
  '`,\n      setup',
  componentTemplateStart,
);
const componentTemplate = appSource.slice(componentTemplateStart, componentTemplateEnd);
appSource = appSource.slice(0, componentTemplateStart - componentTemplateMarker.length)
  + 'render: window.SubHubRuleSectionRender'
  + appSource.slice(componentTemplateEnd + 1);
const createAppMarker = 'const app = createApp({';
if (!appSource.includes(createAppMarker)) throw new Error('Missing createApp marker');
appSource = appSource.replace(
  createAppMarker,
  `${createAppMarker}\n      render: window.SubHubRender,`,
);
appSource = `${appSource.trimEnd()}\n`;

const compileRender = (name, sourceTemplate) => {
  const compiled = compile(sourceTemplate, {
    mode: 'function',
    hoistStatic: true,
    onError(error) {
      throw error;
    },
  });
  return `window.${name} = (function (Vue) {\n${compiled.code}\n})(Vue);\n`;
};
const renderSource = compileRender('SubHubRuleSectionRender', componentTemplate)
  + compileRender('SubHubRender', template);

let html = source.slice(0, mainScriptStart)
  + '\n  <script src="/assets/render.js"></script>'
  + '\n  <script src="/assets/app.js"></script>\n'
  + source.slice(mainScriptEnd + '</script>'.length);

const tempDirectory = mkdtempSync(join(tmpdir(), 'subhub-web-'));
const generatedCss = join(tempDirectory, 'app.css');
const tailwind = join(root, 'node_modules/.bin/tailwindcss');
const result = spawnSync(
  tailwind,
  [
    '-c', join(root, 'tailwind.config.cjs'),
    '-i', join(root, 'web/app.css'),
    '-o', generatedCss,
    '--minify',
  ],
  { cwd: root, encoding: 'utf8' },
);
if (result.status !== 0) {
  rmSync(tempDirectory, { recursive: true, force: true });
  throw new Error(result.stderr || result.stdout || 'Tailwind build failed');
}
const css = readFileSync(generatedCss, 'utf8');
rmSync(tempDirectory, { recursive: true, force: true });

const outputs = new Map([
  [outputPaths.html, html],
  [outputPaths.css, css],
  [outputPaths.render, renderSource],
  [outputPaths.app, appSource],
]);

if (checkOnly) {
  const stale = [...outputs].filter(([path, contents]) => {
    try {
      return readFileSync(path, 'utf8') !== contents;
    } catch {
      return true;
    }
  });
  if (stale.length > 0) {
    throw new Error(`Web assets are stale: ${stale.map(([path]) => path).join(', ')}`);
  }
} else {
  for (const [path, contents] of outputs) writeFileSync(path, contents);
}
