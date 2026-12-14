// 由 submit.mjs spawnFlushRunner 以 detached 后台进程运行：全量清离线队列，
// 不受宿主 hook 15s 超时约束；结束/异常都释放 .flush.lock，锁残留由 60s 兜底回收。
import { rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { STATE_DIR } from './config.mjs';
import { flushQueue } from './submit.mjs';

const here = dirname(fileURLToPath(import.meta.url));
try { await flushQueue(); } catch {}
try { rmSync(join(STATE_DIR, '.flush.lock'), { recursive: true, force: true }); } catch {}
