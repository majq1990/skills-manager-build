# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.25.16] - 2026-12-28

### Release Overview
- Enterprise identity isolation: the app moves to its own product identity and data root so open-source upstream builds can never overwrite the enterprise install again (root-cause fix for the 2026-12-28 incident where an upstream build silently replaced the whole install directory on a user machine)

### User-facing
- **New install location and app name**: the app now installs to `skills-manager-egova` instead of `skills-manager`. The window title and in-app branding stay "Skills Manager". Your skills, agents, presets and settings are migrated automatically on first launch
- **One-time migration on upgrade**: the updater stops the old app, removes the old install, and the new app adopts the old data directory (`~/.skills-manager` -> `~/.skills-manager-egova`) in one atomic move. If files are still held open right after the upgrade, the app keeps serving the old location for that session and completes the move on the next start - no data is ever split or lost
- A customized central-repository path (if configured) is carried over to the new config location automatically
- Fixed: migration outcome is now reported in the startup log (`startup: identity migration: ...`), so the move is observable instead of silent

### Developer & Governance
- Bundle identity changed: identifier `com.agentskills.desktop` -> `com.egova.skillsmanager`, productName `skills-manager` -> `skills-manager-egova`; artifact names switch to `skills-manager-egova_*`
- NSIS installer hook added: on upgrade it stops and silently uninstalls the legacy product before installing the new one (user data is untouched by the legacy uninstaller; the first-run migration adopts it)
- Updater feed, endpoint and signing key are unchanged (`https://demo.egova.com.cn/MediaRoot/skill-manager/latest.json`)

## [1.25.15] - 2026-12-14

### Release Overview
- feedback-monitor hook timeout poison-pill fix + enterprise login token auto-renewal loop (full-chain postmortem of the 2026-12-14 WorkBuddy "hook timed out after 15000ms" incident)

### User-facing
- **Fixed the poison pill that stalled WorkBuddy**: after the enterprise token expired, every feedback submission failed and queued up; the plugin re-sent the whole queue on every tool call and only persisted progress after a full pass, exceeding the 15s hook budget and getting killed mid-run, so the queue never shrank and even prompt submissions got blocked. Now: offline-queue flushing runs in a detached background process and the hook itself never waits on the network; each pass retries at most 10 records with incremental persistence; 401/403 responses are archived immediately instead of spinning; the turn tracker prunes itself beyond 500 sessions (19 days accumulated 2,670 entries / 371KB in the field)
- **Enterprise login token auto-renewal**: at startup, when the token has less than 7 days left, a fresh JWT is fetched from the server and written back to each agent's token file - no re-login needed; when the token is already expired, startup also clears the stale copies in each agent's directory instead of leaving the poison behind for the feedback plugin
- Fixed the token-file permission defect: the owner was restricted to read-only, so even re-login could not write back a fresh token and files stayed on the very first install's credentials - now the owner gets full control and other accounts get none

### Developer & Governance
- Server counterpart (skill-server 2cb54e3, already live): `/auth/refresh` now accepts any signature-valid token expired no more than 30 days (`JWT_REFRESH_GRACE_DAYS` tunable), re-verifying the account via the admin API key instead of in-memory stored passwords, so the renewal chain survives server restarts
## [1.25.14] - 2026-11-01

### Release Overview
- Upstream sync: complete the 1.4x sync/preset engine fix series (batch B) into the 1.25.x line

### User-facing
- Deploying a skill no longer rewrites the agent's copy when the library content is unchanged; user edits made inside a deployed copy now survive resyncs (#598)
- When a tool's skills directory moves (settings path change, adapter default moved, preset redeploys elsewhere), abandoned copy-mode deployments are preserved instead of deleted: they are moved into the library's `kept-copies/<tool>/` for retrieval (#593/#595)
- Preset batch deploy/undeploy now maintains the active preset's per-agent toggles: undeploying keeps a skill off at the next launch, redeploying brings it back on (#549 behavior completes the 1.25.13 groundwork)
- Git skill update checks no longer flag monorepo siblings: when the repo head moved but this skill's subdirectory did not, the new head is recorded as the source and the skill reports up-to-date (#561 minimal path + subtree infrastructure)

### Developer & Governance
- New `recorded_target_is_current` / `release_abandoned_target` / `kept-copies` primitives in scenario_service; `unchanged_subtrees` + `run_git_watched_at` infrastructure in git_fetcher; `update_skill_source_revision` in skill_store
- Skipped this round (documented): cli_bridge module (security-tool blocked + optional feature), well_known skills.sh website install and file_manager modules (1.4x feature additions, separate feature batches recommended)
## [1.25.13] - 2026-10-29

### Release Overview
- Upstream sync batch: salvage-port six non-conflicting upstream fixes (1.4x line) into the 1.25.x line

### User-facing
- Local install now reports the installed skill back: the success toast opens that skill's detail page directly (#558)
- Skills uploaded from a workspace survive a restart instead of vanishing at reindex (#586)
- Git install errors no longer leak the internal temp checkout path; they name the missing skill and point at the source/subpath (#594)
- New WorkBuddy AI (overseas edition) agent adapter: deploys to `~/.workbuddy-ai/skills` instead of failing silently (#587)
- Skill search boxes (workspace, project, add-skills, command palette) now treat `-`, `_` and spaces alike, so a skill found on one page is found on all (#510)

### Developer & Governance
- New `set_active_preset_tool_toggles` + `write_scenario_skill_unlocked` metadata helpers (#549 groundwork; preset-toggle behavior changes ship in a later batch)
- Reindex regression tests for preset memberships when the last membership file disappears (#553)
## [1.25.12] - 2026-10-29

### Release Overview
- Upstream sync: port three general defect fixes

### User-facing
- Market install failures now show the real error returned by skills.sh (#529)

### Developer & Governance
- Installing into a central target that is the source directory itself short-circuits, protecting the source data (#596)
- Git install URLs normalize: owner/repo vs `.git`/ssh forms are recognized as the same repo (#517)
## [1.25.11] - 2026-10-29

### Release Overview
- Upstream sync: port two crash-safety fixes from the 1.4x line

### User-facing
- Installing a skill that is already a symlink back into the central library no longer deletes the source data (#565)

### Developer & Governance
- CLI `check` validates skills from their source directory for local/import skills, not just hub skills (#597)
## [1.25.10] - 2026-10-29

### Release Overview
- 

### User-facing
- 

### Developer & Governance
- 
## [1.25.9] - 2026-10-15

### Added
- **Skill upload tags end to end**: the publish dialog accepts tags as chips (Enter to commit, controlled vocabulary dropdown, custom tags allowed) and pre-fills a suggestion from the skill's frontmatter, category and name/description keywords — editable before upload. Tags are stored server-side, written into the published artifact's frontmatter, and survive server restarts.
- **Agent display name and version pass-through**: the agent publish dialog pre-fills the version and display name from AGENT.md, and the enterprise market now shows the server-side Chinese display name on cards and in search — agents uploaded with a `displayName` show as e.g. 「需求处理 Agent」 instead of the ASCII identity name for every colleague, not just the uploader.

### Fixed
- **Deployments never destroy content they cannot prove is ours** (ported upstream #363/#435): deploying into a path owned by a recorded deployment requires that record to match what is on disk; undeploy, tool path changes, skill deletion and preset toggles preserve a directory that replaced our link instead of recursively deleting it, and a symlink-to-copy mode switch no longer fails forever.
- **Startup self-heals empty sync metadata** (ported upstream #421): when the metadata lists no skills while the central library is intact, it is rebuilt from the database at startup instead of aborting every launch — the same silent "app never opens" class as the migration bug below.
- **Migration no longer dies silently on old databases**: the v8→v9 migration creates the `agents` table when missing instead of panicking before the window shows (the 10-12 "打不开、无进程" report).
- **Login-state observability**: logout now logs, and a startup restore that finds a stored username without a token logs that distinction, so "keeps asking me to log in" reports can be told apart from never-logged-in.
- **`skills-manager-cli` export refuses to overwrite** an existing destination directory.

## [1.25.8] - 2026-09-24

### Fixed
- **Enterprise login now survives a restart**: the token is saved encrypted at rest (settings table + AES-256-GCM, same protection as proxy credentials) and restored on startup; JWT expiry is checked locally, so re-login is only demanded when the token has actually expired instead of after a burst of 401s. Logging out clears the stored credentials and the in-memory token (an empty token previously stayed set, leaving `is_authenticated` true).
- **Occasional crash on quit** (`cannot move state from Destroyed`): tray/Settings quit is now idempotent, so a second trigger can no longer call `exit()` on an already-dismantling event loop; the manual `window.destroy()` before exit is gone — `app.exit()` tears the window down itself, and that destroy call was posting window events into the winding-down loop, which is exactly what panicked.
- **Crash on Windows shutdown / logoff / restart** (same `cannot move state from Destroyed` panic; both the 2026-09-18 and 2026-09-24 log captures happened at shutdown time): tao 0.34.5's window subclass proc parks the event-loop runner state in `Destroyed` as soon as it sees `WM_ENDSESSION`, and the next dispatched event panics. A session-end guard now installs its own subclass proc on the main window: it intercepts `WM_ENDSESSION` first (swallowing it so tao never runs its handler) and posts `WM_QUIT`, letting the message loop exit through its normal path and shut down cleanly.
- **"skills repository is busy" errors**: when the central repository is held by another operation, installing skills, managing skills to agents and git backup no longer fail outright — they now wait up to 30 seconds for the lock and proceed as soon as it is released. Root cause: the background tray update check took an exclusive repo lock per skill, so with many skills installed the lock was almost always held and starved every user action. That check only reads the git remote / local path and writes DB columns — it never touches the central repo files — so the lock was removed.
- **Error dialogs showing "[object Object]"**: the Rust `AppError` serializes to a `{kind, message}` object, and the frontend's `String(err)` rendered it as `[object Object]`. All invoke calls now go through one wrapper that unwraps structured errors back into readable messages, so real causes (like the lock conflict above) are no longer hidden.

## [1.25.7] - 2026-09-16

### Release Overview
- "Report issue" now goes straight to the internal feedback channel instead of asking users to paste diagnostics into a GitHub issue; internal users no longer need a GitHub account.

### User-facing
- **"Report issue" opens the feedback channel directly**: clicking it in Settings collects diagnostics (version, OS, recent log excerpt), opens the feedback dialog with the description pre-filled, and submits through the internal feedback flow. The old "diagnostics copied — paste into a GitHub issue" path is gone; internal users cannot reach GitHub, so that path never actually worked.
- **Feedback dialog gains prefill and submit callback**: the description is pre-populated but stays editable; on successful submit the panic banner and `last_panic.log` record are cleared.
- The log excerpt is trimmed to the last 60 lines (full logs remain available via "Export logs" as a zip) to keep the feedback description readable.

### Developer & Governance
- FeedbackDialog gains `prefillDescription` / `onSubmitted` props; Settings no longer depends on the clipboard manager plugin.

## [1.25.6] - 2026-09-10

### Added
- **Per-tool memory sync opt-out**: the Unified Memory page's "Cross-Agent Deployment" section now has a "sync memory" checkbox per agent. Unchecking it persists a `memory_excluded_tools` setting; on the next sync that agent's `memory-*` entries and bridge are swept and never redeployed — fixing the "cleaned 274 memory skills out of dsh, they came back within 60 seconds" cycle. The exclusion is honored by the desktop periodic sync, the CLI sync, and manual GUI syncs alike.

### Changed
- Internal memory sync entry point `sync_all` → `sync_all_with(store, dry_run)` to read the exclusion setting; store-less callers keep working via the old wrapper (no exclusions).

## [1.25.5] - 2026-09-10

### Fixed
- **A clear explanation when the WebView2 install fails**: Windows installers keep the online runtime install (installer size unchanged), but when a machine carries a dead WebView2 registration (the bootstrapper reports "already installed for the system" and skips, leaving the app to die at startup with "Could not find the WebView2 Runtime"), the installer now verifies after copying files that a usable runtime really exists. When it does not, the user gets an explanation plus a one-click jump to the official download page instead of a silent install and an unexplained startup error.
- Reverted the 1.25.4 embedded-offline-runtime approach (274MB installers were not worth it; that build was never published to users).

## [1.25.4] - 2026-09-10

### Fixed
- Internal test build, never published to users (the embedded-offline-WebView2 attempt, superseded by 1.25.5's online-install + detection approach).

## [1.25.3] - 2026-09-10

### Fixed
- **Enterprise Capability Library, Agents tab interactions**: added a search box (filters by name, description, or the locally-known Chinese display name); clicking an agent card now opens a detail sheet that fetches the AGENT.md from the published package and renders it as Markdown, matching the skill detail experience; card titles prefer the locally-known display name.
- **The sidebar "Agents Library" entry rendered the literal `agents.nav`** (wrong i18n key path, key missing); it now shows "Agents 库 / Agents 庫 / Agents Library".
- **The refresh button rendered the literal `common.refresh`** (key missing in all three languages); added 刷新 / 重新整理 / Refresh.

## [1.25.2] - 2026-09-10

### Release Overview
- "Enterprise Skills" becomes the "Enterprise Capability Library", hosting both skills and agents; the Agent Library gains a readable detail view, search, and WorkBuddy expert display-name preservation.

### User-facing
- **Enterprise Skills → Enterprise Capability Library**: every user-facing string (entry title, login prompts, load/error/delete copy) renamed across Simplified Chinese, Traditional Chinese, and English, covering both the Skills and Agents tabs. Server addresses and internal API paths are unchanged.
- **Readable agent details**: the Agent Library detail panel now renders its document as Markdown (matching the skill detail experience) instead of raw text, so an agent's capabilities are easy to read.
- **Agent Library search**: a toolbar search box filters agents by name or description in real time, mirroring the skills page.
- **Agent display names**: importing a WorkBuddy expert now captures its `displayName` (Chinese preferred, English fallback) as a display name, so the Agent Library shows 「工程毕升自主交付专家」-style localized names on cards and in details; deploying back to WorkBuddy writes `displayName`/`profession`/`tags`/`quickPrompts` through into plugin.json, keeping metadata intact. Identity names stay stable and cross-tool deployment is unaffected.

### Fixed
- The Agents tab counter showed the literal `{count} agents` (single-brace placeholders disabled i18next interpolation in all three languages); it now shows the real count.

## [1.25.1] - 2026-09-10

### Release Overview
- Unified-memory sync is now idempotent: generated SKILL.md headers no longer accumulate across sync rounds, and historically bloated files self-heal.

### Fixed
- **Idempotent memory sync (P0)**: the sync now strips leftover generated artifacts (banner comments and `**Memory type**` lines, plus generated frontmatter) from sources before regenerating — repeated syncs can no longer snowball files, no matter what writes generated output back into the shared root. Previously every round appended one more header to each of 273 memory skills' SKILL.md (~2.7MB per file, ~1.7GB total), exhausting the WorkBuddy task runner's heap.
- **Self-healing for bloated sources**: when a source still carries generated artifacts, the canonical clean form is written back in place — the existing bloat is cleaned up on the first sync after upgrading, no manual dedup pass required.
- **Idempotent deploy**: unchanged SKILL.md targets are skipped instead of being rewritten every minute, so mtimes stop churning and downstream agents stop reloading.
- **Size watchdog**: generated SKILL.md bodies over 100KB are logged as a warning, so abnormal sizes can no longer spread to every agent silently.

### Verification
- Regression coverage: 100 consecutive sync rounds (including the worst case where generated output is written back as the next source) keep the target byte size and banner count constant.

## [1.25.0] - 2026-09-09

### Release Overview
- Skills Manager can now manage and distribute agent definitions across coding tools, with selected upstream community improvements folded in.

### User-facing
- New **Agent Library**: manage custom agent definitions centrally and deploy them to OpenCode (canonical Markdown), Codex (TOML variant), WorkBuddy (ExpertPlugin), and DSH (SKILL.md wrapper). One-click variant generation, per-tool deploy toggles, import from tools, file upload, and built-in agent collision protection.
- Presets can now include agents: applying a preset deploys its member agents alongside skills; the sidebar shows an agent badge per preset.
- The Agent Library now connects to the enterprise server: publish local agents with visibility and version metadata, and install agents from the enterprise market in one click.
- Added out-of-the-box **ZCode** support: user-level skills sync to `~/.zcode/skills/`.
- **Kimi Code path fixed**: skills now go to `~/.kimi-code/skills/`, which kimi-code actually reads, instead of the legacy `.config/agents/skills` shared with Amp and Replit. Re-sync Kimi once after upgrading.
- Installing a skill by name that does not exist in the source now fails with a clear error instead of copying the whole repository.
- Skills installed from a tag-pinned git source no longer show a permanent "check failed" update state.
- Deeper user feedback integration: feedback can be attached to a specific agent from the Agent Library.

### Security
- Git-sourced installs now validate the requested subpath and the resolved directory against path escapes (`..`, absolute paths, symlink escapes) before anything is copied.

### Developer & Governance
- Windows builds now embed a long-path-aware application manifest, so installing skills with deeply nested paths no longer fails with "path too long" when `LongPathsEnabled` is on.
- First launch now follows the system language (zh / zh-TW / en) with explicit-script precedence; an explicit setting always wins.
- Enterprise login no longer breaks after a blocked blocking-call panic; all enterprise commands run off the async thread.
- The Windows updater manifest is normalized to the NSIS installer so 1.24.1 clients keep a working silent upgrade path, and the process capability required for post-update relaunch is declared.

## [1.24.2] - 2026-08-10

### Release Overview
- Fixed the Windows enterprise auto-update flow so installation completes reliably.

### User-facing
- Automatically relaunches the client after a Windows update is installed.
- Explicitly selects the NSIS updater package on Windows for silent installation.
- Fixed the generic Windows updater entry so 1.24.1 can perform its first upgrade using the NSIS installer.
- Fixed the WorkBuddy skills directory lookup after installation so installed skills are available.
- Fixed Windows enterprise-market downloads failing when HTTP/2 connections are reset by using HTTP/1.1 for enterprise API requests.

### Developer & Governance
- Added the Tauri Process plugin required for post-install relaunch.
- Kept MSI as the manual-install entry while normalizing the generic Windows updater entry to NSIS.
## [1.24.1] - 2026-07-31

### Added
- Added multi-skill package installation for local ZIP imports and enterprise downloads. A single package can now discover and install multiple child skills independently.
- Persisted each child skill's package-relative `source_subpath` while retaining the enterprise package name as its update source.

### Fixed
- Enterprise auto-update now resolves bundled child skills through their shared package source and processes each package only once.
- Increased enterprise package upload and download timeouts to five minutes so larger multi-skill archives can complete.
- Expanded enterprise download errors with the underlying connection, TLS, or timeout cause.
- Preserved nested `SKILL.md` files inside a valid parent skill instead of incorrectly splitting them into separate installations.

## [1.24.0] - 2026-07-22

### Added
- Unified personal-memory repository shared by Claude Code, Codex, OpenCode, WorkBuddy, Cursor and other installed agents.
- Native memory discovery, SHA-256 deduplication, newest-mtime conflict resolution, automatic backups and audit logs.
- Universal memory bridge, startup sync, 60-second background reconciliation, GUI management page, and complete CLI workflow.

### Fixed
- Replaced the non-functional OpenCode pseudo-plugin with a universal bridge contract.
- Corrected the Windows memory symlink layout and added a safe copy fallback.

## [1.23.2] - 2026-07-09

### Fixed
- 反馈监控「关联技能」记录不准：此前把工具名（Read/Bash 等）当成技能名上报，现改为正确归属到真实企业技能。
- 修复反馈插件因缺失文件导致的 Claude Code / WorkBuddy 采集失效（hook 静默崩溃、零上报）。
- opencode 技能识别：opencode 以上下文注入方式加载技能（不走技能工具），改为从注入内容识别当前技能，报错才能正确归属。

### Added
- 反馈内容大幅增强：上报除描述外，新增「会话摘要」「卡点时间线（工具调用序列 + 报错）」「错误详情」，便于定位技能异常卡点。
- 反馈表新增分析列（会话摘要 / 卡点时间线 / 错误详情 / 详情ID）与全文取回接口，支撑后续问题分析。

## [1.23.1] - 2026-07-07

### Fixed
- 设置页版本号显示改为动态读取真实应用版本（此前硬编码为旧版本号）。
- 更新失败时的「下载页」跳转指向 download.html（原目录地址会 403）。

## [1.23.0] - 2026-07-07

### Added
- 反馈监控（feedback-monitor）：为 opencode / Claude Code / 腾讯 WorkBuddy 三个已验证的 agent 默认部署反馈插件，登录或安装企业技能时自动联动部署。三通道——连续多轮同类问题卡住、工具执行报错自动上报，以及使用中主动触发；上报前本地脱敏，经登录态提交到企业服务器。
- 企业技能自动更新：登录后自动将已安装的企业技能更新到服务端最新版本（此前企业技能无法更新）。

### Fixed
- 修正反馈提交接口路径（去掉多余的 `/api/v1` 前缀，此前手动反馈会 404）。

## [1.22.9] - 2026-06-15

### Added
- 恢复企业技能上传/发布功能（单个 + 批量）：在「我的技能」每个技能卡片新增「发布到企业」入口（UploadCloud 图标），打开发布弹窗可选填目标版本（留空由服务端自动递增），将本地技能打包上传到企业技能服务器并触发安全扫描；多选状态下工具栏新增「批量发布」按钮，逐个发布并展示每项的成功/失败状态与进度。安全扫描未通过或无上传权限时给出明确错误提示。

## [1.22.8] - 2026-06-15

### Added
- 企业技能市场：本地已安装的技能不再显示"安装"按钮，改为标记"已安装"（仍可点击重新拉取企业最新版覆盖更新）。
- 问题反馈/建议入口：在「设置 - 关于」工具栏新增「反馈 / 建议」按钮（工具反馈），并在「我的技能」每个技能卡片新增反馈入口（预填关联技能）。反馈经登录态提交到企业服务器，自动记录提交人与时间。

## [1.22.7] - 2026-06-12

### Release Overview
- 

### User-facing
- 

### Developer & Governance
- 
## [1.22.6] - 2026-06-11

### Release Overview
- 

### User-facing
- 

### Developer & Governance
- 
## [1.22.4] - 2026-05-30

### Release Overview
- A fix release that restores the missing delete/manage button after uploading a global-workspace skill to the central library, and makes the "update available" badge agree with what the Diff tab actually shows.

### User-facing
- **Uploaded skills get their delete button back** — Uploading a skill from the Global Workspace to the central library used to leave the card with no actions at all: the skill was synced but unmanaged, so neither a delete nor a re-upload button appeared. Newly uploaded skills are now registered as managed targets, and a one-time startup repair restores the button for skills that were already stranded by the earlier behavior.
- **Update badge and diff now agree** — The "update available" badge hashed the whole skill directory, but the Diff tab only compared the main `SKILL.md`, so a change inside `references/`, `scripts/`, an added/removed file, or an exec-bit flip would flag an update yet show an empty diff. The Diff tab now reports per-file changes across the entire skill directory, so the badge and the diff always match.

### Developer & Governance
- Uploading a local agent skill to the center now reuses the regular `sync_single_skill_to_tool` path so the adopted skill becomes a managed target consistent with every other managed skill; the freshly inserted skill row is rolled back if target registration fails.
- Added a `backfill_stranded_agent_targets` startup repair that scans each installed, enabled agent for center skills whose `source_ref` points at an agent skills dir but lack a target. It matches strictly by `source_ref` (never content hash, to avoid adopting look-alikes) and only repairs skills the workspace classifies as `in_sync` (since the sync rewrites the agent artifact from central). The pass is idempotent and short-circuits on a cheap pre-check once everything is targeted.
- Shared one file-enumeration helper (`content_hash::list_content_files`) for both hashing and diffing so their scope can never drift, and added a `get_skill_source_diff` command returning per-file entries (added / removed / modified; text / binary / too_large / permission_only); the Diff tab renders `SkillSourceDiffViewer` per changed file, lazily loaded on open.
- Documented the macOS 15 Gatekeeper "could not verify this app is free of malware" dialog in the README, with a screenshot and the steps to open the app anyway.
- CI: skip the rust-cache save step to avoid false-positive failures on Windows release builds.
## [1.22.3] - 2026-05-30

### Release Overview
- A small fix release that keeps each project's agent buttons readable in the skill detail panel when a project targets many agents.

### User-facing
- **Agent buttons no longer overflow the card** — In a skill's detail panel, projects that target many agents used to push the per-agent add/installed buttons past the card edge, where they were clipped. The buttons now sit on their own line below the project name and wrap as needed, so both the project name and every agent button stay visible (#188, #189).

### Developer & Governance
- Restructured the project row in `SkillProjectsSection` from a single horizontal flex line to a two-line stack (name + wrapping chip row), dropped the `shrink-0` that prevented `flex-wrap` from triggering, left-aligned the chips under the project name, and cleaned up the leftover indentation in the chip map block.
## [1.22.2] - 2026-05-28

### Release Overview
- A maintenance release that fixes a startup crash and makes skills visible to the Codex CLI again.

### User-facing
- **Codex skills are visible again** — Skills now deploy to `~/.codex/skills/`, which is where the Codex CLI actually reads user-level skills. Earlier builds wrote them to `~/.agents/skills/`, so installed skills never showed up in Codex; that path is kept as a discovery fallback so existing installs still surface in the Codex tab (#182).
- **No more startup crash from stale presets** — Fixed a foreign-key panic that could crash the app on launch when a preset still referenced a skill that had been deleted. Stale memberships are now skipped (and logged) during reindex instead of aborting startup (#170).

### Developer & Governance
- Sync logging is quieter and more useful: dropped the spurious `package-lock` peer-marker noise and now warns when a stale preset membership is skipped, with a regression test covering memberships that point at a missing skill or preset.
- Reworked both CHANGELOG files and the release-notes template around three audience-aware sections (Release Overview / User-facing / Developer & Governance), replacing the old Added/Changed/Fixed/Removed split.
- Release notes are now assembled with auto-injected metadata — release date, the previous-tag→current-tag compare URL, and a verification block — and an awk pass strips any empty section so half-filled entries can't leak placeholder headings.

## [1.22.1] - 2026-05-22

### Release Overview
- This release cleans up two confusing status indicators so the Library cards and Settings agent toggle are readable at a glance.

### User-facing
- **Library card status indicator** — Removed the small circle in the top-left of each Library skill card. It conflated "synced to any agent" with preset membership, which the green left border already shows; per-agent sync status remains in the bottom-right agent dots.
- **Discoverable agent toggle in Settings** — The tiny status icon next to each agent has been replaced with a macOS-style switch (green = enabled, gray = disabled). The previous icon looked like a status badge, so users didn't realize they could click it to enable or disable an agent.

## [1.22.0] - 2026-05-21

### User-facing
- **Skill auto-update** — New **Settings → Skill Auto-Update** section. Pick a background check frequency (hourly / every 6 hours / daily) so the "update available" badge stays current while the app is open, and optionally enable **Apply updates automatically** to pull and apply detected upstream updates without a manual click — off by default; when off, updates are only flagged in the Library. The redundant in-Settings "Check Now" button was removed, since the Library toolbar already has "Check All".
- **Lobster Agents** now form their own group in the sidebar, separate from coding agents.
- Applying a preset from the tray menu is no longer blocked while a skill update check is running.
- **Presets are curation labels** — Adding or removing a skill from a preset no longer immediately changes what is deployed to your agents; deployment happens only when you explicitly apply a preset.

### Developer & governance
- Reworked the preset model around curation-label semantics: membership edits are decoupled from disk sync, with explicit batch apply modes and a workspace-scoped tray apply path.
- The background auto-update scheduler polls every 15 minutes to honor the shortest (hourly) interval and to pick up settings changes promptly.
- Tray preset-apply and update-check use independent locks so the two operations no longer block each other.

## [1.21.0] - 2026-05-18

### Added
- **Add from Library sheet** — In any workspace, click **+ Add Skills** to open a unified picker: search your central library, toggle target agents with always-visible chips (with select-all / clear shortcuts), and batch-add multiple skills in one click.
- **Untagged filter pill** in the Library tag-filter row to quickly surface skills that haven't been tagged yet.
- **Delete from agent cards** — In **Global Workspace**, skills that only live inside an agent's directory (not linked from the central library) can now be deleted right from the card. In **Project Workspaces** the per-card delete button is always visible instead of hover-only.
- **Activity log bundled with Export Logs** — Install / remove / update / sync operations are recorded locally, and **Settings → Export Logs** now packages them together with recent log files into a single zip — much easier to attach when filing an issue.
- **Startup timing diagnostics** added to logs to help track down slow Windows launches (#153).

### Changed
- **Dashboard refocused on library-wide state** — The hero replaces the old "Current Preset: …" framing with total library skills, sync coverage, and the actual count of installed-and-enabled agents. Recent activity now pulls from all managed skills.
- **Faster Copy-mode sync** — Skip the per-file rewrite when the source hash hasn't changed; large libraries (especially on Windows) now resync noticeably faster (#153).

### Fixed
- **Global Workspace agent reload could get stuck** — A stale "loaded agent" reference is now cleared on cleanup so switching agents always re-fetches.
- **Project Workspace skill toggles** behave more reliably after changing the target agent set.

## [1.20.0] - 2026-05-18

### Added
- **`skills-manager-cli` write commands** — the CLI now lets agents fully manage skills: `install` (local path / git URL / `owner/repo[@skill]` shorthand), `update`, `check`, `remove`, `sync`, `search` (skills.sh marketplace, no API key), `adopt` (pull existing skills from agent directories into the central library), and `tag add/remove/list`. Every command supports `--json`; `remove`, `sync`, and `adopt` support `--dry-run`. `remove` always requires `--yes`.
- **`presets add-skill` / `remove-skill` CLI commands** — manage which skills belong to a preset from the command line.
- **`presets deactivate` CLI command** (with `close` / `stop` / `off` / `disable` aliases) — close a preset and tear down its sync targets. When the closed preset is the active one a replacement is applied automatically; when it isn't, the active preset is re-synced so any shared skills keep their sync targets.
- **`manage-skills` skill** (`assets/manage-skills/SKILL.md`) — drop into `~/.claude/skills/` so Claude Code (and other agents) prefers `skills-manager-cli` over installing skills directly into one agent's directory.
- **Cmd/Ctrl+R in the app** — refresh skills, presets, and agent status without restarting (ignored while typing in an input).

### Changed
- **User-facing scenario terminology is now preset terminology** — Tauri commands (`apply_preset_to_default`, etc.), CLI subcommands (`skills-manager-cli presets ...`), CLI JSON fields (`preset_id` / `preset_name`), frontend types, and i18n keys now consistently use `preset`. The CLI keeps `scenarios`, `--scenario`, and `--sync-scenario` as hidden backward-compatible aliases for one release. Internal Rust types, the SQLite schema, and Git Backup metadata still use `scenario` for compatibility.
- **Enable/disable a skill by preset membership** — `presets add-skill` / `presets remove-skill` are now the supported way to include or exclude a skill from sync. The legacy `enabled` flag is no longer consulted when computing what to sync.
- **Sidebar preset selection sticks across external switches** — when the CLI or tray menu switches the active preset, the sidebar only follows if you were already viewing the previous active preset. A preset you're browsing manually is no longer yanked away.

### Deprecated
- **`skills enable` / `skills disable` CLI** — both are now no-ops that print a deprecation notice. Use `presets add-skill` / `presets remove-skill` instead.

### Fixed
- **`presets close <non-active preset>` no longer breaks the active preset's sync** — previously closing a non-active preset removed sync targets for any skill it shared with the active preset; the active preset is now re-synced afterwards.
- **`skills disable` no longer secretly re-enables the skill** — the deprecated command used to flip the legacy `enabled` flag back to `true`, the opposite of what was asked. It now leaves the flag alone.

### Removed
- **SkillsMP AI search** — the third-party `skillsmp.com` integration (API key in Settings, "AI Search" toggle in Install Skills, the `search_skillsmp` Tauri command) has been removed. The free skills.sh marketplace and its keyword search remain. The SkillsMP service was not used by any major agent ecosystem and added a paid third-party dependency without unique value.

## [1.19.3] - 2026-05-17

### Added
- **Report Issue button (Settings → About)** — one click copies app version, OS, enabled agents, UI language, and a smart excerpt of recent logs to the clipboard, then opens a pre-filled GitHub issue template so you just paste and submit.
- **Export Logs button (Settings → About)** — bundles the most recent log files (with sensitive paths and tokens sanitized) into a zip in your Downloads folder and reveals it in your file manager so you can drag it straight into an issue.
- **Crash banner on next launch** — if the previous session crashed, Settings → About now shows a red banner with a one-click report button so unexpected exits don't go unnoticed.
- **GitHub issue templates** — bug reports and feature requests now have lightweight bilingual templates that guide you to use the buttons above.

### Changed
- **Production builds now write a log file** (Info level, 5 MB × 3 rotation). User home paths, git credentials, tokens, and email addresses are sanitized before anything is exported or copied. Repeated noisy lines are collapsed so important events stay visible.

### Fixed
- **Runaway git-fetch loop that pinned CPU at 100%+ and could freeze the window** — a self-driving fetch loop (refresh → fetch → file-watcher → refresh) has been cut; on some macOS setups this also presented as the skill preview going black and only `⌘Q` being able to close the app (#144, #69, #151, #150).
- **Tray icon visible on Windows / Linux** — the previous all-white tray icon disappeared on light Windows taskbars; non-macOS platforms now use a colored variant while macOS keeps the template-style white icon (#154, #149).



### Fixed
- **Codex skills now use the official `~/.agents/skills` location** — Codex reads user-level skills only from `~/.agents/skills` per its official docs, but skills-manager was deploying to `~/.codex/skills` (which Codex never reads) and not scanning `~/.agents/skills`. Both deployment target and discovery are now corrected; skills already at the old `~/.codex/skills` remain visible for backward compatibility (#143, #147).
- **GitHub Copilot also scans `~/.agents/skills`** — in addition to the existing `~/.copilot/skills` (#147).
- **Real error message on local install failure** — `[object Object]` no longer shows in the toast when an install fails; the actual error is displayed (#101).
- **Description in the central list refreshes when SKILL.md changes** — editing `SKILL.md` externally now updates the displayed description without re-import (#92).
- **No more false "install failed" toast when install actually succeeded** — post-install refresh failures (background scan / state refresh) are now silently logged instead of being surfaced as install errors (#92).
- **Changing the central repository path twice before restart no longer loses data** — the migration source is now tracked even across multiple path changes within one session (#92).
- **Multi-variant skill installs prefer the generic version** — when a repo ships several agent-specific variants (`.cursor/skills/<id>`, `.claude/skills/<id>`, …), the installer now consistently picks `.agents/skills/<id>` instead of an arbitrary one (#103).

## [1.19.1] - 2026-05-15

### Fixed
- **macOS "app is damaged" error on first launch** — Release builds are now ad-hoc signed in CI, so downloading the `.dmg` no longer triggers the Gatekeeper "damaged" warning that forced users to run `xattr -cr` manually (#138).
- **Black screen when opening a skill detail on older macOS** — The skill detail sheet now uses explicit stacking, fixing a regression where the panel rendered as a black overlay on Monterey/older WKWebView versions (#69, #144).
- **Importing skills from nested category folders** — `git` skill import now walks nested category directories instead of only looking at top-level folders, so repos that organize skills under subcategories import correctly (#121).
## [1.19.0] - 2026-05-13

### Added
- **Agent-local skills in Global Workspace** — Each agent's page now lists every skill in its global folder, including ones installed outside Skills Manager. Per agent you can upload a local-only skill into your central library, pull library updates down to a local copy, or remove a managed one — with search and tag filtering on the list.

### Changed
- **Install skills straight from the card** — Every skill card now shows an agent icon badge for each enabled agent (replacing the old two-letter labels). Click a badge to install or remove that skill for that agent right from the card; the badge shows live sync state with a spinner while the change is applied.
- **Customizable agent order** — Settings lets you drag to reorder agents within each group (mainstream / more / custom), and that order is used everywhere agents appear — skill card badges, workspace lists, and toggles.
- **Unified skill-card click** — Clicking anywhere on a skill card opens its detail panel in the Library, Global Workspace, and Project Workspace; action buttons no longer also trigger the card click.
- **Help dialog** — Added a "Global Workspace" entry and refreshed the Library and Settings entries to cover the new agent icon badges and agent reordering.

### Fixed
- **OpenCode project skills path** — Project-level skills for OpenCode are now installed to `<project>/.opencode/skills/`, where OpenCode actually reads them, instead of `<project>/.config/opencode/skills/`.
- **Opening an agent in Global Workspace no longer reloads the page several times** — the agent-local skills list is fetched once per agent, and a slow request left over from a previously selected agent can no longer overwrite the current one.
- **CLI hardening** — `skills-manager-cli` now returns JSON error envelopes when `--json` is set (including argument-parse errors), refuses to clone into a non-empty non-git directory, sets a 5-second SQLite busy timeout so running it alongside the desktop app doesn't fail immediately, and handles `PATH` correctly on Windows.

## [1.18.0] - 2026-05-09

### Changed

- **Scenarios renamed to Presets** — "场景 / Scenario" has been renamed to "Preset" throughout the app (UI labels, sidebar, settings, help, and all translations). If you were using scenarios, they are now called Presets and work exactly the same way — no data migration needed.
- **Preset bar replaces the "Apply Preset" modal** — Presets now appear as inline pill tags directly below the search and tag filters in Global Workspace and Project Workspace. Click a pill to instantly activate or deactivate all its skills for the current agent scope. Active presets show ✓; partially installed ones show an installed/total count. No more modal dialog.
- **Global Workspace redesigned** — Each agent now has its own dedicated page accessible from the sidebar. Use the pinned **All Agents** entry to manage skills across every installed agent at once. Tag filters, multi-select, and batch remove are all available per-agent.
- **Sidebar improvements** — The Presets and Project Workspaces sections can be collapsed. Agents in the Global Workspace section support drag-to-reorder.
- **Agent icons added** — Built-in agents now show their own icons across Settings, Global Workspace, project dialogs, and agent toggles, making multi-agent lists easier to scan.
- **More Preset icons** — Presets now offer a broader icon picker, including options for agents, CLI work, data, analytics, research, security, automation, infrastructure, and experiments.

## [1.17.0] - 2026-05-07

### Added
- Agent-friendly CLI (`skills-manager-cli`) to operate on the skills repo without opening the desktop app — list, inspect, and export skills; preview and apply scenarios; run git backup commands. Supports `--json` for scripting and `--skills-root` to point at any cloned skills checkout. Install with `npm run cli:install`.

### Fixed
- Git Backup: cloning a remote skills repository on Windows no longer fails — the repo lock has been moved outside the skills directory so the clone target can be empty when needed.
- CLI: `--skills-root` no longer writes `skills-manager.db` and other manager state into the parent directory of the cloned skills repo. Per-checkout state now lives under `~/.skills-manager/external/`, namespaced by the canonical path of the skills root.

## [1.16.1] - 2026-05-01

### Changed
- Project pages now feature **Add Skills to Project** as the primary action — a high-contrast button right next to the project title, plus a one-time inline tip showing where to bulk-add by tag.
- The Add Skills dialog calls out tag filtering ("Filter by tag — pick one or more tags to bulk-add related skills") so the batch workflow is discoverable instead of hidden.
- Empty project pages now show a clear **Add Skills from Library** call-to-action so first-time visitors know what to do next.
- Added a new **Recommended Workflows** entry to the Help dialog covering single-agent, multi-project, and multi-machine flows.

## [1.16.0] - 2026-05-01

### Changed
- Clicking a scene in the sidebar now only opens it for browsing/editing — it no longer immediately syncs skills to your agents. Use the new **Apply to Default** button at the top of My Skills to sync the viewed scene whenever you're ready. The first time you open a scene after upgrading, an inline tip explains the new flow.

### Added
- Show **Applied** / **Not applied yet** status next to the scene title so it's clear which scene is currently live on disk vs. which one you're editing.
- Warn when no agent is enabled/installed so you can't accidentally trigger an apply with no target.

## [1.15.2] - 2026-04-29

### Changed
- Replaced the single-skill delete confirmation modal with an inline popover next to the trash button. Deletions now run in the background with a per-card spinner, so you can keep deleting other skills without waiting for each one to finish.

### Fixed
- Sped up scenario switching, especially for libraries with many skills.

## [1.15.1] - 2026-04-28

### Added
- Show real-time clone progress while installing skills from Git repositories.
- Cache cloned Git repositories to speed up repeated installs and reduce network wait time.

### Changed
- Redesigned the Git backup experience with clearer health status and recovery actions.
- Improved the Git toolbar layout to reduce crowding around filter controls.
- Use symlinks as the default sync mode for faster scenario switching and a single source of truth.

### Fixed
- Improved Git sync robustness and recovery behavior.
- Avoided no-op commit failures when initializing Git backup.
- Hardened sync metadata handling across lifecycle events and Windows directory cleanup.
- Improved cached Git checkout isolation and materialization reliability.
- Improved bulk skill deletion performance by processing selected skills in one operation.

## [1.15.0] - 2026-04-25

### Added
- Allow editing project skills path for custom agents
- Multi-device sync metadata support
- New cyan/teal S app icon design

### Changed
- Updated sidebar icon to match the new S design (transparent background)

### Fixed
- Wrap Dock icon in proper macOS squircle so corners render rounded
- Emit refresh event when polling rescan picks up new watch directories
- Stop watching empty skill dirs so users can delete agent folders
- Remove emptied skills-disabled directory after re-enabling last skill

## [1.14.3] - 2026-04-21

### Added
- 

### Changed
- 

### Fixed
- 

### Removed
- 
## [1.14.3] - 2026-04-21

### Changed
- Improved text size scaling to keep the Settings page scrollable at all zoom levels

### Fixed
- Fixed symlink skill uninstall failure on Windows
- Fixed Windows symlink sync issues when using agent directories
- Added logging for Windows symlink fallback to aid troubleshooting

## [1.14.2] - 2026-04-21

### Added
- 

### Changed
- 

### Fixed
- Avoid black screen when opening skill detail sheet on macOS
- Preserve update check settings when importing skills from archives
- Sync skill symlinks to agent directories on install

## [1.14.1] - 2026-04-18

### Added
- Command palette for quick navigation and actions
- Per-agent sync status indicators to see which agents need syncing
- Bulk tag editing for skills to organize skills faster
- Agent toggle in project detail panel for quick agent assignment
- Skill detail panel with local/diff/center tabs to compare skill versions
- Agent dots and tags displayed in skill detail panel

### Changed
- Improved project workspace skill management with better organization
- Skill detail panel now fully scrollable with a persistent close button

### Fixed
- Removed agent assignment count label from project skill cards for a cleaner look

### Removed
- No removals in this release
## [1.14.0] - 2026-04-18

### Added
- Bulk skill update actions to update multiple installed skills in one step
- Custom central repository path support for users who keep their managed skills outside the default location

### Changed
- Refined Settings form controls for a cleaner and more consistent configuration experience

### Fixed
- Deduplicated startup skill update notifications to avoid repeated alerts for the same update
- Updated Antigravity path defaults so installs and sync use the correct skills directory
- Tightened Claude Code skill discovery and import matching to avoid false positives from plugin marketplace caches and mismatched same-name skills

### Removed
- No removals in this release
## [1.13.3] - 2026-04-11

### Changed
- Linking an external workspace no longer asks for a disabled-skills directory. Skills Manager now creates and uses a sibling `*-disabled` folder automatically, and gracefully degrades to read-only mode when that folder cannot be created.

## [1.13.2] - 2026-04-11

### Fixed
- Quitting Skills Manager on Linux no longer terminates other running applications or the desktop session (#47)

## [1.13.1] - 2026-04-10

### Fixed
- Prevented symlink cycles from causing infinite loops when scanning project skills or computing timestamps
- Validated symlink targets in skill document reads to stay within allowed project roots
- Fixed import matching to stay consistent with the sync-status displayed in the UI

## [1.13.0] - 2026-04-10

### Added
- Improved agent assignment controls in project workspaces for clearer setup and management flows

### Changed
- Refined sidebar typography and alignment for a cleaner, more consistent app layout
- Refreshed in-app help content and guidance copy for a clearer user experience

### Fixed
- No user-facing bug fixes in this release

### Removed
- No removals in this release
## [1.12.0] - 2026-04-10

### Added
- Skill source diff viewer to compare source changes before updating local skills
- Richer skill detail metadata panel with source and update context
- Missing local skill source handling to keep installed skills manageable even when source files disappear
- Project improvements including empty project initialization, tag-filtered batch export, and sidebar sync health indicator
- Expanded agent support and refined agent settings management

### Changed
- Clarified project workspace wording and add-skill actions across project flows
- Improved routing for startup skill update notifications and refined parts of the settings and sidebar UI

### Fixed
- Prevent skill detail markdown refreshes from resetting the current view
- Avoid incorrect file swaps for monorepo no-op updates and show the correct update toast
- Improved project sync status accuracy, git sync error messages, and network error detection
- Fixed grid card height alignment, sidebar action button layout shift, larger text clipping, and scenario sync mode persistence
## [1.11.1] - 2026-03-28

### Changed
- Simplified custom agent form layout and copy
- Bilingual release notes (English + Chinese) in GitHub Releases
- Updated README with custom tools documentation

### Fixed
- Prevent action buttons clipping with larger text size in Settings

## [1.11.0] - 2026-03-27

### Added
- Custom agent support: add, configure, and remove user-defined agents with custom skills directories
- Path override for built-in agents: customize skills directory for any supported agent
- Inline path editing with native folder picker in Settings
- Legacy tool key migration (clawdbot → openclaw) with automatic data migration

### Fixed
- Fixed tool key remap logic that could incorrectly drop existing records during migration
## [1.10.0] - 2026-03-25

### Added
- Drag-and-drop skill reordering in project skill lists
- Clickable skill cards on dashboard for quick navigation
- Marketplace contributor quick filter
- Expand/collapse all groups button in marketplace view
- Auto-check skill updates on startup with notification badge
- Toast notification navigation (click to jump to relevant page)
- Text size setting for better readability
- zh-TW locale support

### Changed
- Simplified marketplace layout by removing source grouping
- Improved scan with plugin directory detection, rename support, and date display

### Fixed
- Missing dnd-kit dependencies causing build errors
- React hook violations and lint warnings
- Scenario deletion edge cases and sync error logging
- Git duplicate warning on skill scan
## [1.9.0] - 2026-03-23

### Added
- Multi-select batch operations for skills and project skills
- Per-scenario skill-agent toggles for fine-grained control
- Auto-create Default scenario when no scenarios exist

### Fixed
- Improved batch operation resilience and export selection handling
## [1.8.0] - 2026-03-23

### Added
- Drag-and-drop reordering for scenarios and projects in sidebar
- Git install preview dialog with backup sync
- Dynamic overflow for source filter tags with popover popup
- System tray menu improvements with scenario switcher

### Fixed
- Prevent skill install from overwriting existing skills; improved name collision detection
- Preserve Unix file permissions when extracting ZIP archives
- Security hardening: path traversal prevention, CSP improvements, input sanitization
- Temp directory cleanup in git preview/install lifecycle
- Source filter overflow robustness, accessibility, and layout fixes
## [1.7.0] - 2026-03-22

### Added
- Custom tray icon with full-color RGBA rendering on macOS
- Hide-to-tray on window close with configurable close action dialog
- Tray icon toggle in settings with lazy tray creation
- Proxy support for git clone and network requests
- Multi-select mode and batch delete for My Skills
- Enable/disable toggle for agents in Settings

### Fixed
- Improved tray close behavior with proper quit flow and UI polish
- Consolidated proxy handling and added URL validation
- Security hardening across frontend, backend, and CI
- Better error handling for batch delete and missing i18n keys
## [1.6.0] - 2026-03-19

### Added
- Show current snapshot version in git version history panel

### Changed
- Enlarged sidebar logo for better visibility
- Improved error handling and code structure

### Fixed
- Fixed snapshot tag display format in version history
- Fixed commit message placeholder text
## [1.5.0] - 2026-03-18

### Added
- Git snapshot versioning: create and restore point-in-time snapshots of your skills library
- Batch import skills from a local folder
- Snapshot tags are now automatically pushed to remote during sync

### Changed
- Redesigned skill detail panel header layout
- Sync button uses amber tone instead of red for better visual clarity
- Deeper directory scanning when reconciling skills index (supports nested folder structures)

### Fixed
- Snapshot restore now correctly handles file deletions with automatic rollback on failure
- Duplicate snapshot tags no longer created when retrying after a failed push
## [1.4.1] - 2026-03-15

### Added
- Skill installation can now be cancelled mid-progress
- Clone timeout to prevent installations from hanging indefinitely
- Duplicate install detection to prevent reinstalling the same skill
- Single instance restriction to prevent multiple app windows

### Changed
- Improved app responsiveness by making all backend operations async

### Fixed
- Skill directory not recognized when folder name differs from SKILL.md name
- Install button not showing "Cancel" label text
- Auto-update not working on Windows
- Release builds missing updater signature files
## [1.4.0] - 2026-03-14

### Added
- Install progress toasts and installed state indicators for skill cards

### Changed
- Browse commands now async with client-side search result caching for better performance

### Fixed
- Disable autocorrect and spellcheck on all search inputs

## [1.3.0] - 2026-03-12

### Added
- Project management: view and manage `.claude/skills/` in project directories
- Skill actions for project skills (import, export, toggle, delete)
- Skill tagging system with filter UI
- Sync status tracking and bidirectional update for project skills

### Changed
- Extracted SkillMarkdown component and improved tag UX
- Hardened project skill path traversal and use dir_name as stable key

## [1.2.0] - 2026-03-12

### Added
- Git backup and sync for skill library with multi-machine sync support
- Git sync controls (commit & push, pull) on My Skills page

### Changed
- Moved Git sync operations from Settings to My Skills page for easier access
- Simplified Git backup UI by removing custom commit message input
- Updated Git sync documentation to reflect new UI layout

## [1.1.3] - 2026-03-09

### Added
- In-app auto-update support via tauri-plugin-updater

### Fixed
- Improve update UX with semver comparison, fallback download, and i18n fixes

## [1.1.2] - 2026-03-09

### Added
- Check-for-updates button in Settings page

## [1.1.1] - 2026-03-09

### Added
- Sort market search results by download count

### Fixed
- Debounce market search input to reduce lag and prevent stale results
- Improve light/dark mode color contrast and simplify skill status badges
- Improve text readability across light and dark themes
- Increase font sizes for readability and add CJK font stack
- Increase font sizes and window dimensions for better readability

## [1.1.0] - 2026-03-08

### Added
- Windows and Linux support: cross-platform file manager opening, console window suppression
- Backend command `get_central_repo_path` to expose real repo path to frontend
- Tool adapter fallback strategy for `.config/` paths on Windows

### Changed
- UI text from macOS-specific ("Open in Finder", "Built for macOS") to cross-platform wording
- Settings page now displays dynamic repo path instead of hardcoded `~/.skills-manager/`
- CI Windows smoke check reduced to `cargo check` only (avoids duplicate frontend build)
- Renamed `open_central_repo_in_finder` to `open_central_repo_folder` across backend and frontend

### Fixed
- Windows `explorer.exe` false error due to non-zero exit code on success
- Missing Linux `/home/<user>` → `~` path abbreviation in Settings UI

## [1.0.1] - 2026-03-08

### Added
- GitHub Actions cross-platform build workflow (macOS, Linux, Windows)
- CHANGELOG and macOS troubleshooting guide

### Changed
- Moved sync/unsync buttons from skill card list into SkillDetailPanel
- Moved assets (icon, demo GIFs) from docs/ to assets/
- Set bundle targets to "all" for cross-platform builds

## [1.0.0] - 2025-03-08

### Added
- Initial release of Skills Manager v2 with Tauri backend
- Scenario management: create, rename, delete, and switch scenarios
- Scenario icons and sync engine improvements
- Light/dark theme support with system preference detection
- Global search dialog and help dialog
- Configurable sync mode and startup scenario sync
- External link button for market skill cards
- Market search/filter, error banners, and enhanced confirm dialog
- Skill update checking and updating for git-based skills
- Load-more pagination for market skill list
- Skill deduplication: check central path before installing

### Changed
- Redesigned MySkills card and list layout for compactness
- Unified UI styling with compact, consistent design system
- Paginate market skill list and flatten local scan UI
- Consolidated skill card metadata into a single priority-based status badge
- Compact skill card and list row layout with inline action buttons
- Compact market toolbar layout and redesigned skill cards
- Simplified local install section UI
- Improved skill detail panel rendering and market card layout
- Introduced shared app-page utility classes and standardized UI layout
- Removed global search and topbar; added help button to settings
- Updated app icons

### Fixed
- Replaced CSS `-webkit-app-region` drag with programmatic Tauri drag bar
- Replaced Hammer icon with custom app logo image in sidebar
