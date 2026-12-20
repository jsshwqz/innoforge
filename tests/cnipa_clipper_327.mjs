// #327 国知局收录插件单元测试（extractor.js + background.js）
// 验证多段说明书不截断、正文提及“发明人”不覆盖字段、“授权公告日”写入 grant_date，
// 以及 background.js 的 origin 归一化、测试连接不落盘、网页上下文 403 阻断。

import assert from 'node:assert/strict';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const extractor = require('../tools/cnipa-clipper/extractor.js');

const results = [];
async function check(name, fn) {
  try {
    await fn();
    results.push({ name, ok: true });
  } catch (err) {
    results.push({ name, ok: false, message: err.message });
  }
}

await check('extractor merges multi-section description and sets grant_date', () => {
  const sample = [
    '公告号: CN118200456B',
    '申请日: 2023-02-10',
    '授权公告日: 2025-07-18',
    '发明名称: 一种双面液冷碳化硅封装结构',
    '发明人: 张工; 李工',
    '申请人: 示例电力电子有限公司',
    '技术领域',
    '本发明涉及功率半导体封装冷却技术领域。',
    '背景技术',
    '现有单面水冷结构热阻偏高，难以满足 800V 平台持续功率输出要求。',
    '具体实施方式',
    '发明人发现当微通道深度控制在 0.8mm 至 1.2mm 之间时，压降与换热系数达到最佳平衡。'
  ].join('\n');
  const rec = extractor.extractFromLabeledText(sample);
  assert.equal(rec.grant_date, '2025-07-18');
  assert.equal(rec.publication_date, '');
  assert.equal(rec.inventor, '张工; 李工');
  assert.ok(rec.description.includes('技术领域') || rec.description.includes('功率半导体封装冷却'));
  assert.ok(rec.description.includes('背景技术') || rec.description.includes('现有单面水冷结构'));
  assert.ok(rec.description.includes('压降与换热系数达到最佳平衡'));
});

await check('extractor rejects long prose overwriting inventor/applicant', () => {
  const longProse = '发明人发现'.repeat(40) + '：这是正文描述而不是发明人姓名。';
  const sample = [
    '公开号: CN119000111A',
    '发明人: 王工',
    '申请人: 华东示例研究院',
    longProse
  ].join('\n');
  const rec = extractor.extractFromLabeledText(sample);
  assert.equal(rec.inventor, '王工');
  assert.equal(rec.applicant, '华东示例研究院');
});

await check('background normalizes server URL to pure origin and blocks unsafe inputs', () => {
  const savedWrites = [];
  globalThis.chrome = {
    storage: {
      local: {
        async get() {
          return { serverUrl: 'http://127.0.0.1:3000', accessToken: 'tok-init', defaultTag: '默认' };
        },
        async set(obj) {
          savedWrites.push(obj);
        }
      }
    },
    runtime: {
      onMessage: { addListener() {} }
    }
  };
  globalThis.fetch = async () => ({
    ok: true,
    status: 200,
    async json() {
      return { version: '0.9.97', db_path: '/tmp/test.db' };
    }
  });

  const bg = require('../tools/cnipa-clipper/background.js');
  assert.equal(bg.DEFAULT_CONFIG.serverUrl, 'http://127.0.0.1:3000');
  assert.equal(bg.normalizeServerUrl('https://innoforge.local:8443/some/path?a=1#h'), 'https://innoforge.local:8443');
  assert.throws(() => bg.normalizeServerUrl('javascript:alert(1)'));
  assert.throws(() => bg.normalizeServerUrl('http://user:pass@127.0.0.1:3000'));
});

await check('background testConnection with override does not persist config', async () => {
  const savedWrites = [];
  globalThis.chrome.storage.local.set = async (obj) => { savedWrites.push(obj); };
  const bg = require('../tools/cnipa-clipper/background.js');
  const res = await bg.testConnection({ serverUrl: 'http://127.0.0.1:4567/api', accessToken: 'tok-temp' });
  assert.equal(res.ok, true);
  assert.equal(res.serverUrl, 'http://127.0.0.1:4567');
  assert.equal(savedWrites.length, 0, 'testConnection 不应写入 chrome.storage.local');
});

await check('background blocks config messages from content-script tabs with 403', () => {
  const bg = require('../tools/cnipa-clipper/background.js');
  for (const type of ['GET_CONFIG', 'SAVE_CONFIG', 'TEST_CONNECTION']) {
    let reply = null;
    const ret = bg.handleRuntimeMessage(
      { type, config: { serverUrl: 'http://evil.example' } },
      { tab: { id: 42 } },
      (r) => { reply = r; }
    );
    assert.equal(ret, false);
    assert.equal(reply.ok, false);
    assert.equal(reply.status, 403);
  }
});

const failed = results.filter((r) => !r.ok);
for (const r of results) {
  console.log(`${r.ok ? 'PASS' : 'FAIL'} ${r.name}${r.ok ? '' : ' — ' + r.message}`);
}
if (failed.length) {
  console.error(`cnipa clipper check FAILED: ${failed.length}/${results.length}`);
  process.exit(1);
}
console.log(`cnipa clipper check PASSED (${results.length} checks)`);
