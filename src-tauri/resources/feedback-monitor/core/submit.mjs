// 上报：读 token（keyring）→ 脱敏 → POST /api/v1/feedback → 失败入离线队列。
import { readFileSync, writeFileSync, appendFileSync, existsSync, mkdirSync, unlinkSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { execFileSync, spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { summarize, sanitize } from './sanitize.mjs';
import { FEEDBACK_ENDPOINT, STATE_DIR, AGENT, CRED_SERVICE, CRED_ACCOUNT } from './config.mjs';

const QUEUE = join(STATE_DIR, 'queue.jsonl');
const DEAD = join(STATE_DIR, 'dead.jsonl');

// token 读取优先级：环境变量 → token 文件（skills-manager 写）→ OS 凭据库。
// 注意：Windows Credential Manager 用 cmdkey 读不出密码，需 CredRead（PowerShell）。
export function readToken() {
  if (process.env.FEEDBACK_TOKEN) return process.env.FEEDBACK_TOKEN.trim();
  const tf = join(STATE_DIR, 'token');
  if (existsSync(tf)) { const t = readFileSync(tf, 'utf8').trim(); if (t) return t; }
  try {
    if (process.platform === 'darwin')
      return execFileSync('security', ['find-generic-password', '-a', CRED_ACCOUNT, '-s', CRED_SERVICE, '-w'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
    if (process.platform === 'linux')
      return execFileSync('secret-tool', ['lookup', 'service', CRED_SERVICE, 'account', CRED_ACCOUNT], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
    if (process.platform === 'win32') {
      // cmdkey 不回显密码；用 PowerShell + CredentialManager 读取（需 skills-manager 装机时用同一 target 写入）
      const ps = `[void][Windows.Security.Credentials.PasswordVault,Windows.Security.Credentials,ContentType=WindowsRuntime];` +
        `(New-Object Windows.Security.Credentials.PasswordVault).Retrieve('${CRED_SERVICE}','${CRED_ACCOUNT}').Password`;
      return execFileSync('powershell', ['-NoProfile', '-Command', ps], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
    }
  } catch { /* 读取失败 → 无 token */ }
  return null;
}

function enqueue(file, record) {
  if (!existsSync(STATE_DIR)) mkdirSync(STATE_DIR, { recursive: true });
  appendFileSync(file, JSON.stringify(record) + '\n');
}

// 组装并脱敏 payload；自动触发默认 summary（不传全文）
function buildPayload({ type, skill, title, description, conversation, error, rounds, sessionId, toolTrail, failedTool }) {
  const isAuto = type === 'auto_stuck' || type === 'auto_error';
  // 会话上下文脱敏后存 sink（给分析用），放宽到 4000 字；钉钉表侧由服务端再截短展示
  const conv = conversation ? summarize(conversation, 4000) : null;
  const err = error ? sanitize(error) : null;
  // 工具调用时间线：逐行脱敏（分析卡点的核心材料），存 sink
  let trail, trailReview = false;
  if (Array.isArray(toolTrail) && toolTrail.length) {
    trail = toolTrail.slice(-30).map(s => { const r = sanitize(String(s)); if (r.needsReview) trailReview = true; return r.text; });
  }
  return {
    payload: {
      type, skill: skill || '',
      title: title ? sanitize(title).text : '',
      description: description ? sanitize(description).text : '',
      source: { trigger: type, agent: AGENT, platform: process.platform },
      conversation: conv ? { rounds: rounds || null, session_id: sessionId || null, summary: conv.text } : undefined,
      error: err ? { message: err.text, failedTool: failedTool || undefined } : undefined,
      toolTrail: trail,
    },
    needsReview: (conv?.needsReview || err?.needsReview || trailReview) === true,
    isAuto,
  };
}

export async function submit(input, opts = {}) {
  const { payload } = buildPayload(input);
  const q = (reason) => { if (!opts.noQueue) enqueue(QUEUE, { input, reason }); return { ok: false, reason }; };
  const token = readToken();
  if (!token) return q('no-token');
  try {
    const res = await fetch(FEEDBACK_ENDPOINT, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${token}` },
      body: JSON.stringify(payload),
      signal: AbortSignal.timeout(8000),
    });
    if (!res.ok) return q(`http-${res.status}`);
    return { ok: true };
  } catch (e) {
    return q(String(e?.message || e));
  }
}

// 重试离线队列：成功删除，>=5 次失败移入 dead。
// 加固（2026-12-14 hook 超时毒丸复盘）：原版每次全量重试且只在跑完后回写，
// 积压一多（token 过期 → 401 全入队）就被宿主 15s hook 超时强杀，tries 永不落盘，
// 队列永远原样 → 每次 PostToolUse 都全量重试 → 永久毒丸拖垮整个 hook 通道。
// ① 每次只重试 10 条，剩余先落盘再退出，进度增量持久；
// ② 401/403 是鉴权失败，等 skills-manager 重新登录才有新 token，重试不会自愈，直接进 dead。
const FLUSH_BATCH = 10;

export async function flushQueue() {
  if (!existsSync(QUEUE)) return;
  let lines; try { lines = readFileSync(QUEUE, 'utf8').split('\n').filter(Boolean); } catch { return; }
  const batch = lines.slice(0, FLUSH_BATCH);
  const remain = lines.slice(FLUSH_BATCH);
  for (const line of batch) {
    let rec; try { rec = JSON.parse(line); } catch { continue; }
    const r = await submit(rec.input, { noQueue: true });
    if (!r.ok) {
      rec.tries = (rec.tries || 0) + 1;
      if (rec.tries >= 5 || /http-40[13]/.test(r.reason || '')) enqueue(DEAD, rec);
      else remain.push(rec);
    }
  }
  if (remain.length) writeFileSync(QUEUE, remain.map(r => JSON.stringify(r)).join('\n') + '\n');
  else try { unlinkSync(QUEUE); } catch {}
}

// 队列清空挪出 hook 进程（2026-12-14 毒丸复盘第二层加固）：hook 只负责
// 「有队列就孵化一个 detached 后台 runner」，自己绝不等网络——网络慢/挂、
// token 过期都不再占用宿主的 15s hook 预算（flushQueue 仅由 runner 调用）。
// .flush.lock 目录互斥防止每次工具调用都孵化 runner；60s 残留锁兜底 runner 被硬杀。
export function spawnFlushRunner() {
  if (!existsSync(QUEUE)) return;
  const lock = join(STATE_DIR, '.flush.lock');
  const take = () => {
    try { mkdirSync(lock); writeFileSync(join(lock, 'ts'), String(Date.now())); return true; }
    catch { return false; }
  };
  if (!take()) {
    let ts = 0;
    try { ts = Number(readFileSync(join(lock, 'ts'), 'utf8')) || 0; } catch { return; } // 刚建还没写 ts，当它活着
    if (Date.now() - ts < 60000) return; // 别的 runner 在跑
    try { rmSync(lock, { recursive: true, force: true }); } catch { return; }
    if (!take()) return;
  }
  try {
    const runner = join(dirname(fileURLToPath(import.meta.url)), 'flush-runner.mjs');
    const child = spawn(process.execPath, [runner], { detached: true, stdio: 'ignore' });
    child.unref();
  } catch {
    try { rmSync(lock, { recursive: true, force: true }); } catch {}
  }
}
