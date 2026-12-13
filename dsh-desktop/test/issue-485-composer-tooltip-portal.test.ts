import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const __dirname = resolve(fileURLToPath(new URL('.', import.meta.url)));
const REPO_ROOT = resolve(__dirname, '../..');

const {
  COMPOSER_TOOLTIP_PORTAL_MARKER,
  patchComposerTooltipPortalSource,
  applyComposerTooltipPortalToNodeModules,
  assertComposerTooltipPortalApplied,
} = require('../lib/desktop/runtime-patches.js') as {
  COMPOSER_TOOLTIP_PORTAL_MARKER: string;
  patchComposerTooltipPortalSource: (src: string) => string | undefined;
  applyComposerTooltipPortalToNodeModules: (nmRoot: string, log?: (msg: string) => void) => number;
  assertComposerTooltipPortalApplied: (nmRoot: string) => void;
};

// 对齐 @deepseek-ai/dsh-client-ui-conversation/lib/client.js InputBar 3 处 Tooltip 调用
const INPUT_BAR_FIXTURE = [
  'function renderInputBar(react_jsx_runtime, _deepseek_ai_dsh_client_ui_primitives, t, stopKeys, stop, primaryStops, primaryLabel, primaryDisabled) {',
  '\treturn [',
  '\t\t(0, react_jsx_runtime.jsx)(_deepseek_ai_dsh_client_ui_primitives.Tooltip, {',
  '\t\t\tlabel: t("input.commands"),',
  '\t\t\tside: "top",',
  '\t\t\tdelayMs: 500,',
  '\t\t\tchildren: (0, react_jsx_runtime.jsx)("button", { type: "button" })',
  '\t\t}),',
  '\t\t(0, react_jsx_runtime.jsx)(_deepseek_ai_dsh_client_ui_primitives.Tooltip, {',
  '\t\t\tlabel: t("input.stop"),',
  '\t\t\tshortcutKeys: stopKeys,',
  '\t\t\tside: "top",',
  '\t\t\tdelayMs: 500,',
  '\t\t\tdisabled: stop === void 0,',
  '\t\t\tchildren: (0, react_jsx_runtime.jsx)("button", { type: "button" })',
  '\t\t}),',
  '\t\t(0, react_jsx_runtime.jsx)(_deepseek_ai_dsh_client_ui_primitives.Tooltip, {',
  '\t\t\tlabel: primaryStops ? t("input.stop") : primaryLabel,',
  '\t\t\tshortcutKeys: primaryStops ? stopKeys : void 0,',
  '\t\t\tside: "top",',
  '\t\t\tdelayMs: 500,',
  '\t\t\tdisabled: primaryDisabled,',
  '\t\t\tchildren: (0, react_jsx_runtime.jsx)("button", { type: "button" })',
  '\t\t}),',
  '\t];',
  '}',
].join('\n');

test('issue #485: patchComposerTooltipPortalSource 为 InputBar 全部 3 处 Tooltip 注入 portal: true 且幂等', () => {
  const patched = patchComposerTooltipPortalSource(INPUT_BAR_FIXTURE);
  assert.ok(patched, '3 处锚点齐全时必须成功打补丁');
  assert.equal(patched.split(COMPOSER_TOOLTIP_PORTAL_MARKER).length - 1, 3, '必须恰好注入 3 处 marker');

  // 语法合法且运行时确实传入 portal: true
  const script = new vm.Script(`${patched}\nrenderInputBar;`);
  const renderInputBar = script.runInNewContext() as (...args: unknown[]) => Array<{ props: Record<string, unknown> }>;
  const elements = renderInputBar(
    { jsx: (type: unknown, props: Record<string, unknown>) => ({ type, props }) },
    { Tooltip: 'Tooltip' },
    (k: string) => k,
    ['Esc'],
    () => {},
    false,
    '发送消息',
    false,
  );
  assert.equal(elements.length, 3);
  for (const el of elements) {
    assert.equal(el.props.portal, true, '每个 InputBar Tooltip 必须启用 portal: true');
  }

  // 二次应用必须严格幂等
  assert.equal(patchComposerTooltipPortalSource(patched), patched);
});

test('issue #485: 缺失任一锚点时原子返回 undefined，避免半生效补丁', () => {
  const missingPrimary = INPUT_BAR_FIXTURE.replace('primaryStops ? t("input.stop") : primaryLabel', 'unknownLabel');
  assert.equal(patchComposerTooltipPortalSource(missingPrimary), undefined);
});

test('issue #485: applyComposerTooltipPortalToNodeModules 与 assertComposerTooltipPortalApplied 落盘校验及三端接线', () => {
  const tmp = mkdtempSync(join(tmpdir(), 'dsh-485-tooltip-portal-'));
  try {
    // 无目标包时安全放行
    assert.equal(applyComposerTooltipPortalToNodeModules(tmp), 0);
    assert.doesNotThrow(() => assertComposerTooltipPortalApplied(tmp));

    const pkgDir = join(tmp, '@deepseek-ai', 'dsh-client-ui-conversation', 'lib');
    mkdirSync(pkgDir, { recursive: true });
    const clientJs = join(pkgDir, 'client.js');
    writeFileSync(clientJs, INPUT_BAR_FIXTURE, 'utf8');

    // 未打补丁前 assert 必须阻断
    assert.throws(() => assertComposerTooltipPortalApplied(tmp), /composer-tooltip-portal/);

    const logs: string[] = [];
    assert.equal(applyComposerTooltipPortalToNodeModules(tmp, (m) => logs.push(m)), 1);
    assert.ok(logs.some((m) => m.includes('已应用输入框 Tooltip Portal 补丁')));
    assert.doesNotThrow(() => assertComposerTooltipPortalApplied(tmp));

    // 二次重放为 0 变更
    assert.equal(applyComposerTooltipPortalToNodeModules(tmp), 0);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }

  // 验证三端重放接线（companion-sync / stage-resources / package.json）
  const companionSrc = readFileSync(join(REPO_ROOT, 'dsh-desktop/lib/desktop/companion-sync.ts'), 'utf8');
  assert.match(companionSrc, /applyComposerTooltipPortalFix\(\)/);
  const stageSrc = readFileSync(join(REPO_ROOT, 'tauri-shell/stage-resources.mjs'), 'utf8');
  assert.match(stageSrc, /applyComposerTooltipPortalToNodeModules/);
  assert.match(stageSrc, /assertComposerTooltipPortalApplied/);
  const pkgSrc = readFileSync(join(REPO_ROOT, 'dsh-desktop/package.json'), 'utf8');
  assert.match(pkgSrc, /applyComposerTooltipPortalToNodeModules/);
});
