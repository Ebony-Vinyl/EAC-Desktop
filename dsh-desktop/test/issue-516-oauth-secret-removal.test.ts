import test from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = resolve(fileURLToPath(new URL('.', import.meta.url)));
const PLUGINS_ROOT = resolve(__dirname, '../assets/plugins');
const PACK_JS = join(PLUGINS_ROOT, 'dsh-our-free-model/vendor/channel-pack/pack.js');

function walkFiles(dir: string, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    const full = join(dir, name);
    const st = statSync(full);
    if (st.isDirectory()) {
      walkFiles(full, out);
    } else if (/\.(js|mjs|cjs|ts|json|yml|yaml)$/i.test(name)) {
      out.push(full);
    }
  }
  return out;
}

/**
 * 从 pack.js 截取 gemini-oauth.ts 对应函数段并在隔离沙盒中求值，
 * 验证运行时环境变量注入、无硬编码默认凭据与可选 client_secret 行为。
 */
function loadGeminiOAuthHelpers() {
  const src = readFileSync(PACK_JS, 'utf8');
  const start = src.indexOf('var GEMINI_AUTH_ENDPOINT =');
  const end = src.indexOf('async function fetchGeminiUserInfo(');
  assert.ok(start > 0 && end > start, 'pack.js 中必须存在 gemini-oauth 函数段');

  const snippet = src.slice(start, end);
  const postedForms: Array<{ url: string; body: Record<string, string> }> = [];
  const mockFetcher = async (url: string, init?: { body?: string }) => {
    const params = new URLSearchParams(init?.body ?? '');
    const body: Record<string, string> = {};
    for (const [k, v] of params.entries()) body[k] = v;
    postedForms.push({ url, body });
    const mockPayload = JSON.stringify({ access_token: 'mock-access-token', expires_in: 3600, token_type: 'Bearer' });
    return {
      ok: true,
      status: 200,
      text: async () => mockPayload,
      json: async () => JSON.parse(mockPayload),
    };
  };

  const factory = new Function(
    `${snippet}\nreturn { geminiClientId, geminiClientSecret, buildGeminiAuthUrl, exchangeGeminiCode, refreshGeminiCredential };`,
  );
  const helpers = factory() as {
    geminiClientId: () => string;
    geminiClientSecret: () => string | undefined;
    buildGeminiAuthUrl: (flow: { state: string; redirectUri: string }) => string;
    exchangeGeminiCode: (code: string, redirectUri: string, opts?: { fetcher?: typeof mockFetcher }) => Promise<{ access_token: string }>;
    refreshGeminiCredential: (refreshToken: string, opts?: { fetcher?: typeof mockFetcher }) => Promise<{ access_token: string }>;
  };
  return { ...helpers, mockFetcher, postedForms };
}

test('issue #516: dsh-our-free-model pack.js 及随包插件树中不得包含硬编码 Google OAuth Client ID 或 Client Secret', () => {
  const packSrc = readFileSync(PACK_JS, 'utf8');
  assert.doesNotMatch(packSrc, /GOCSPX-[A-Za-z0-9_-]+/, 'pack.js 不得硬编码 Google OAuth client secret');
  assert.doesNotMatch(packSrc, /\d+-[a-z0-9]+\.apps\.googleusercontent\.com/i, 'pack.js 不得硬编码 Google OAuth client ID');
  assert.doesNotMatch(packSrc, /GEMINI_DEFAULT_CLIENT_(ID|SECRET)/, 'pack.js 不得保留默认硬编码 OAuth 凭据常量');

  for (const file of walkFiles(PLUGINS_ROOT)) {
    const content = readFileSync(file, 'utf8');
    assert.doesNotMatch(content, /GOCSPX-[A-Za-z0-9_-]+/, `随包插件文件不得包含 Google OAuth secret: ${file}`);
  }

  // 验证 startGeminiOAuthFlow 入口先于 listenCallback 校验 client_id，避免缺省凭据时先绑定本地端口
  const flowStart = packSrc.indexOf('async function startGeminiOAuthFlow(');
  assert.ok(flowStart > 0, 'pack.js 中必须存在 startGeminiOAuthFlow');
  const flowHead = packSrc.slice(flowStart, flowStart + 400);
  const checkIdx = flowHead.indexOf('geminiClientId()');
  const listenIdx = flowHead.indexOf('listenCallback(');
  assert.ok(checkIdx > 0 && (listenIdx === -1 || checkIdx < listenIdx), 'startGeminiOAuthFlow 必须在 listenCallback 之前前置校验 geminiClientId()');
});

test('issue #516: 未设置 CMDC_PAK_GOOGLE_CLIENT_ID 时显式报错，绝不回退硬编码凭据', async () => {
  const prevId = process.env.CMDC_PAK_GOOGLE_CLIENT_ID;
  const prevSecret = process.env.CMDC_PAK_GOOGLE_CLIENT_SECRET;
  delete process.env.CMDC_PAK_GOOGLE_CLIENT_ID;
  delete process.env.CMDC_PAK_GOOGLE_CLIENT_SECRET;
  try {
    const { geminiClientId, geminiClientSecret, buildGeminiAuthUrl, exchangeGeminiCode, refreshGeminiCredential } = loadGeminiOAuthHelpers();
    assert.throws(() => geminiClientId(), /CMDC_PAK_GOOGLE_CLIENT_ID/);
    assert.equal(geminiClientSecret(), undefined);
    assert.throws(
      () => buildGeminiAuthUrl({ state: 's1', redirectUri: 'http://localhost:1234/oauth-callback' }),
      /CMDC_PAK_GOOGLE_CLIENT_ID/,
    );
    await assert.rejects(
      () => exchangeGeminiCode('code-1', 'http://localhost:1234/oauth-callback'),
      /CMDC_PAK_GOOGLE_CLIENT_ID/,
    );
    await assert.rejects(
      () => refreshGeminiCredential('refresh-1'),
      /CMDC_PAK_GOOGLE_CLIENT_ID/,
    );
  } finally {
    if (prevId !== undefined) process.env.CMDC_PAK_GOOGLE_CLIENT_ID = prevId;
    else delete process.env.CMDC_PAK_GOOGLE_CLIENT_ID;
    if (prevSecret !== undefined) process.env.CMDC_PAK_GOOGLE_CLIENT_SECRET = prevSecret;
    else delete process.env.CMDC_PAK_GOOGLE_CLIENT_SECRET;
  }
});

test('issue #516: 运行时注入环境变量生效；未配置 secret 时支持无 client_secret 的公开客户端表单', async () => {
  const prevId = process.env.CMDC_PAK_GOOGLE_CLIENT_ID;
  const prevSecret = process.env.CMDC_PAK_GOOGLE_CLIENT_SECRET;
  try {
    const { buildGeminiAuthUrl, exchangeGeminiCode, refreshGeminiCredential, mockFetcher, postedForms } = loadGeminiOAuthHelpers();

    // 1) 仅注入 client_id（公开 OAuth 客户端，不传空 client_secret）
    process.env.CMDC_PAK_GOOGLE_CLIENT_ID = 'runtime-client-id.example';
    delete process.env.CMDC_PAK_GOOGLE_CLIENT_SECRET;
    const authUrl = buildGeminiAuthUrl({ state: 'st', redirectUri: 'http://localhost:4321/oauth-callback' });
    assert.ok(authUrl.includes('client_id=runtime-client-id.example'));

    await exchangeGeminiCode('auth-code', 'http://localhost:4321/oauth-callback', { fetcher: mockFetcher });
    await refreshGeminiCredential('rt-1', { fetcher: mockFetcher });
    assert.equal(postedForms.length, 2);
    assert.equal(postedForms[0]!.body.client_id, 'runtime-client-id.example');
    assert.equal('client_secret' in postedForms[0]!.body, false, '未配置 secret 时不得发送空 client_secret 字段');
    assert.equal(postedForms[1]!.body.client_id, 'runtime-client-id.example');
    assert.equal('client_secret' in postedForms[1]!.body, false);

    // 2) 同时注入运行时 client_secret 时透传
    process.env.CMDC_PAK_GOOGLE_CLIENT_SECRET = 'runtime-secret-example';
    await exchangeGeminiCode('auth-code-2', 'http://localhost:4321/oauth-callback', { fetcher: mockFetcher });
    assert.equal(postedForms[2]!.body.client_secret, 'runtime-secret-example');
  } finally {
    if (prevId !== undefined) process.env.CMDC_PAK_GOOGLE_CLIENT_ID = prevId;
    else delete process.env.CMDC_PAK_GOOGLE_CLIENT_ID;
    if (prevSecret !== undefined) process.env.CMDC_PAK_GOOGLE_CLIENT_SECRET = prevSecret;
    else delete process.env.CMDC_PAK_GOOGLE_CLIENT_SECRET;
  }
});
