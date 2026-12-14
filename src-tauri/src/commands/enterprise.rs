use std::sync::Mutex;

use crate::core::{
    enterprise_api::{EnterpriseApi, EnterpriseSkill, FrontendLoginResponse, UploadResponse},
    error::AppError,
    skill_packer,
};

/// Global enterprise API instance (protected by Mutex for thread safety)
static ENTERPRISE_API: Mutex<Option<EnterpriseApi>> = Mutex::new(None);

/// Default enterprise server URL
const DEFAULT_ENTERPRISE_URL: &str = "https://demo.egova.com.cn/skill-api";

fn get_or_create_api() -> std::sync::MutexGuard<'static, Option<EnterpriseApi>> {
    // A panic in whichever thread held this lock (e.g. a reqwest::blocking
    // runtime dropped inside an async context) must not permanently brick
    // every enterprise command until relaunch: recover from poisoning.
    let mut api = ENTERPRISE_API.lock().unwrap_or_else(|p| p.into_inner());
    if api.is_none() {
        *api = Some(EnterpriseApi::new(DEFAULT_ENTERPRISE_URL));
    }
    api
}

/// 拉服务端企业 skill 列表，返回 name -> 最新版本 映射（供自动更新比较）。
pub(crate) fn fetch_enterprise_versions(
) -> Result<std::collections::HashMap<String, String>, AppError> {
    let api_guard = get_or_create_api();
    let api = api_guard.as_ref().unwrap();
    if api.get_token().is_none() {
        return Err(AppError::internal("Not authenticated"));
    }
    let skills = api
        .list_skills()
        .map_err(|e| AppError::internal(format!("Failed to list enterprise skills: {}", e)))?;
    Ok(skills.into_iter().map(|s| (s.name, s.version)).collect())
}

/// 从 app 资源目录部署 feedback-monitor 插件到已安装 agent；失败只记日志。
pub(crate) fn deploy_feedback_from_app(app: &tauri::AppHandle) {
    use tauri::Manager;
    match app.path().resource_dir() {
        Ok(rd) => {
            let bundle = crate::core::feedback_deploy::resource_bundle(&rd);
            match crate::core::feedback_deploy::deploy(&bundle) {
                Ok(agents) => log::info!("feedback-monitor 部署到: {:?}", agents),
                Err(e) => log::warn!("feedback-monitor 部署失败: {e}"),
            }
        }
        Err(e) => log::warn!("resource_dir 解析失败，跳过 feedback-monitor 部署: {e}"),
    }
}

#[tauri::command]
pub async fn enterprise_login(
    app: tauri::AppHandle,
    store: tauri::State<'_, std::sync::Arc<crate::core::skill_store::SkillStore>>,
    username: String,
    password: String,
) -> Result<FrontendLoginResponse, AppError> {
    // reqwest::blocking (and the std Mutex) must stay off the async runtime:
    // a blocking client created/dropped in async context panics and poisons
    // the global ENTERPRISE_API mutex, which previously bricked every
    // enterprise command (including login) until the app was relaunched.
    let store = store.inner().clone();
    let username_for_save = username.clone();
    let resp = tauri::async_runtime::spawn_blocking(move || {
        let mut api_guard = get_or_create_api();
        let api = api_guard.as_mut().unwrap();
        api.login(&username, &password)
            .map_err(|e| AppError::internal(format!("Enterprise login failed: {}", e)))
    })
    .await??;

    // 登录成功后：①把 JWT 投递给各 agent 的 token 文件；②联动部署插件到已装 agent；
    // ③后台自动更新已装的企业 skill（有 token 才能拉/下载）；④加密落库保存登录态，
    // 下次启动自动恢复，不再要求重新登录。均失败不影响登录本身。
    if resp.success {
        crate::core::enterprise_session::save(&store, &username_for_save, &resp.token);
        crate::core::feedback_token::write_token(&resp.token);
        deploy_feedback_from_app(&app);

        let app_bg = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            crate::commands::skills::auto_update_enterprise_skills(&store, &app_bg);
        });
    }

    Ok(EnterpriseApi::map_login_response(resp))
}

#[tauri::command]
pub async fn enterprise_list_skills() -> Result<Vec<EnterpriseSkill>, AppError> {
    tauri::async_runtime::spawn_blocking(|| {
        let api_guard = get_or_create_api();
        let api = api_guard.as_ref().unwrap();

        api.list_skills()
            .map_err(|e| AppError::internal(format!("Failed to list enterprise skills: {}", e)))
    })
    .await?
}

#[tauri::command]
pub async fn enterprise_get_tags() -> Result<Vec<String>, AppError> {
    tauri::async_runtime::spawn_blocking(|| {
        let api_guard = get_or_create_api();
        let api = api_guard.as_ref().unwrap();

        api.get_tags()
            .map_err(|e| AppError::internal(format!("Failed to get enterprise tags: {}", e)))
    })
    .await?
}

#[tauri::command]
pub async fn enterprise_search_by_tag(tag: String) -> Result<Vec<EnterpriseSkill>, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        let api_guard = get_or_create_api();
        let api = api_guard.as_ref().unwrap();

        api.search_by_tag(&tag)
            .map_err(|e| AppError::internal(format!("Failed to search by tag: {}", e)))
    })
    .await?
}

#[tauri::command]
pub async fn enterprise_search_by_query(query: String) -> Result<Vec<EnterpriseSkill>, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        let api_guard = get_or_create_api();
        let api = api_guard.as_ref().unwrap();

        api.search_by_query(&query)
            .map_err(|e| AppError::internal(format!("Failed to search enterprise skills: {}", e)))
    })
    .await?
}

#[tauri::command]
pub async fn enterprise_is_authenticated() -> Result<bool, AppError> {
    tauri::async_runtime::spawn_blocking(|| {
        let api_guard = get_or_create_api();
        let api = api_guard.as_ref().unwrap();

        Ok(api.get_token().is_some())
    })
    .await?
}

#[tauri::command]
pub async fn enterprise_logout(
    store: tauri::State<'_, std::sync::Arc<crate::core::skill_store::SkillStore>>,
) -> Result<(), AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut api_guard = get_or_create_api();
        let api = api_guard.as_mut().unwrap();

        api.set_token(String::new());
        crate::core::feedback_token::clear_token();
        // 落盘的登录态也要清掉，否则下次启动又自动登上了。
        crate::core::enterprise_session::clear(&store);
        // 登出本身不留任何痕迹，排查"重启后要重新登录"类反馈时无法区分
        // 用户登出与登录态丢失，这里补一条。
        log::info!("企业登录态: 用户登出，已清理落盘凭据");
        Ok(())
    })
    .await?
}

/// 启动时恢复企业账号登录态（登录失败/过期则保持未登录，前端会弹登录框）。
///
/// 在 `setup()` 里同步调用：只做一次 sqlite 读 + 内存赋值，反馈插件的 token
/// 文件重投（icacls × 3）丢到阻塞线程池，不占启动关键路径。
pub fn restore_session(store: &std::sync::Arc<crate::core::skill_store::SkillStore>) {
    let session = match crate::core::enterprise_session::restore(store) {
        crate::core::enterprise_session::Restored::Session(s) => s,
        crate::core::enterprise_session::Restored::Expired => {
            // 反馈插件目录里还躺着同一个过期 JWT，hook 每次上报都拿它撞 401
            // （2026-12-14 hook 毒丸复盘的毒源滞留问题）——一并清掉。
            crate::core::feedback_token::clear_token();
            log::info!("企业登录态: 落盘 token 已过期，已连反馈插件的 token 文件一起清理");
            return;
        }
        crate::core::enterprise_session::Restored::None => {
            log::info!("企业登录态: 无可用登录态，保持未登录");
            return;
        }
    };

    {
        let mut api_guard = get_or_create_api();
        if let Some(api) = api_guard.as_mut() {
            api.set_token(session.token.clone());
        }
    }

    let token = session.token.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::core::feedback_token::write_token(&token);
    });

    // 主动续期（2026-12-14 hook 毒丸复盘）：JWT 30 天 TTL，过期后反馈插件集体
    // 401、企业功能全停。剩余 <7 天就先换新——服务端 /auth/refresh 凭登录时存
    // 的账密复验签发，不用重新输密码。失败只记日志（服务端不可达/重启后无存储
    // 凭据），本次启动按原 token 继续用，过期后前端会弹登录框兜底。
    let refresh_due = crate::core::enterprise_session::expires_in_days(&session.token)
        .map(|days| days < 7.0)
        .unwrap_or(false);
    if refresh_due {
        let store = store.clone();
        let username = session.username.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let new_token = {
                let mut api_guard = get_or_create_api();
                let api = api_guard.as_mut().unwrap();
                match api.refresh() {
                    Ok(t) => t,
                    Err(e) => {
                        log::info!("企业登录态: 自动续期未成功（{e:#}），按原 token 继续");
                        return;
                    }
                }
            };
            crate::core::enterprise_session::save(&store, &username, &new_token);
            crate::core::feedback_token::write_token(&new_token);
            log::info!("企业登录态: token 已自动续期（用户 {}）", username);
        });
    }

    log::info!(
        "企业登录态: 已恢复登录（用户 {}）",
        if session.username.is_empty() {
            "未知"
        } else {
            &session.username
        }
    );
}

/// 把 feedback-monitor 插件联动部署到已安装的 agent（opencode/Claude Code/WorkBuddy）。
/// bundle_src = feedback-monitor bundle 目录（后续由 app 资源目录提供；现阶段由调用方传入）。
/// 返回已部署的 agent key 列表。
#[tauri::command]
pub async fn feedback_deploy_plugin(
    app: tauri::AppHandle,
    bundle_src: Option<String>,
) -> Result<Vec<String>, AppError> {
    let bundle = match bundle_src {
        Some(s) => std::path::PathBuf::from(s),
        None => {
            use tauri::Manager;
            let rd = app
                .path()
                .resource_dir()
                .map_err(|e| AppError::internal(format!("resource_dir 解析失败: {}", e)))?;
            crate::core::feedback_deploy::resource_bundle(&rd)
        }
    };
    tauri::async_runtime::spawn_blocking(move || {
        crate::core::feedback_deploy::deploy(&bundle)
            .map_err(|e| AppError::internal(format!("Feedback plugin deploy failed: {}", e)))
    })
    .await?
}

#[tauri::command]
pub async fn enterprise_submit_feedback(
    feedback_type: String,
    skill: String,
    title: String,
    description: String,
) -> Result<(), AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        let api_guard = get_or_create_api();
        let api = api_guard.as_ref().unwrap();
        if api.get_token().is_none() {
            return Err(AppError::internal("Not authenticated"));
        }
        api.submit_feedback(&feedback_type, &skill, &title, &description)
            .map_err(|e| AppError::internal(format!("Submit feedback failed: {}", e)))
    })
    .await?
}

/// 用当前登录态（全局 ENTERPRISE_API 内存 token）下载企业技能 zip 字节。
/// 同步函数，必须在 spawn_blocking 内调用（reqwest::blocking + std Mutex）。
/// 安装命令 `enterprise_install_skill` 在 skills.rs，复用本地安装 helper。
pub fn download_enterprise_zip(name: &str, version: &str) -> Result<Vec<u8>, AppError> {
    let api_guard = get_or_create_api();
    let api = api_guard.as_ref().unwrap();
    if api.get_token().is_none() {
        return Err(AppError::internal("Not authenticated"));
    }
    api.download_skill(name, version)
        .map_err(|e| AppError::internal(format!("Download failed: {e:#}")))
}

// ── Agent 服务器端存储（/agents 路由与 skills 同构）────────────────────────

/// 下载企业 agent 包 zip 字节（同步，须在 spawn_blocking 内调用）。
pub fn download_agent_zip(name: &str, version: &str) -> Result<Vec<u8>, AppError> {
    let api_guard = get_or_create_api();
    let api = api_guard.as_ref().unwrap();
    if api.get_token().is_none() {
        return Err(AppError::internal("Not authenticated"));
    }
    api.download_agent(name, version)
        .map_err(|e| AppError::internal(format!("Download failed: {e:#}")))
}

/// 企业服务器上的 agent 列表（可见性已由服务端过滤）。
#[tauri::command]
pub async fn enterprise_list_agents(
) -> Result<Vec<crate::core::enterprise_api::EnterpriseSkill>, AppError> {
    tauri::async_runtime::spawn_blocking(|| {
        let api_guard = get_or_create_api();
        let api = api_guard.as_ref().unwrap();
        if api.get_token().is_none() {
            return Err(AppError::internal("Not authenticated"));
        }
        api.list_agents()
            .map_err(|e| AppError::internal(format!("Failed to list enterprise agents: {}", e)))
    })
    .await?
}

#[derive(Debug, serde::Serialize)]
pub struct EnterpriseAgentDocument {
    pub content: String,
    /// Localized display name parsed from the frontmatter `displayName`
    /// (zh preferred) — lets the market detail view show 工程毕升-style names.
    pub display_name: Option<String>,
    pub description: Option<String>,
}

/// 拉取企业 agent 包内的 AGENT.md 文档（内存解包，不落盘），供市场详情展示。
#[tauri::command]
pub async fn enterprise_agent_document(
    name: String,
    version: String,
) -> Result<EnterpriseAgentDocument, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        let zip_bytes = download_agent_zip(&name, &version)?;
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&zip_bytes[..]))
            .map_err(|e| AppError::internal(format!("Invalid agent package: {e}")))?;
        let mut content: Option<String> = None;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).map_err(|e| {
                AppError::internal(format!("Invalid agent package: {e}"))
            })?;
            if entry.is_dir() {
                continue;
            }
            let raw = entry.name().replace('\\', "/");
            if raw != "AGENT.md" && !raw.ends_with("/AGENT.md") {
                continue;
            }
            if raw.contains("..") || raw.starts_with('/') {
                return Err(AppError::invalid_input(format!(
                    "agent 包内含非法路径: {raw}"
                )));
            }
            use std::io::Read;
            let mut text = String::new();
            entry.read_to_string(&mut text).map_err(|e| {
                AppError::internal(format!("Failed to read {raw}: {e}"))
            })?;
            content = Some(text);
            break;
        }
        let content =
            content.ok_or_else(|| AppError::not_found("agent 包内缺少 AGENT.md"))?;
        let parsed = crate::core::agent_variant::parse_agent_markdown(&content);
        Ok(EnterpriseAgentDocument {
            display_name: parsed.as_ref().and_then(|p| p.display_name.clone()),
            description: parsed.as_ref().and_then(|p| p.description.clone()),
            content,
        })
    })
    .await?
}

/// 上传前读 agent 包的 frontmatter 元信息（version / displayName），
/// 供 AgentPublishDialog 预填版本号、展示将要发布的中文名。
#[derive(Debug, serde::Serialize)]
pub struct AgentPackageMeta {
    pub display_name: Option<String>,
    pub version: Option<String>,
}

#[tauri::command]
pub async fn enterprise_agent_package_meta(
    central_path: String,
) -> Result<AgentPackageMeta, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        let parsed = crate::core::agent_variant::parse_agent_file(std::path::Path::new(&central_path));
        Ok(AgentPackageMeta {
            display_name: parsed.as_ref().and_then(|p| p.display_name.clone()),
            version: parsed.as_ref().and_then(|p| p.version.clone()),
        })
    })
    .await?
}

/// 上传前推荐一批标签（受控词表内），供发布弹窗预填。
/// 来源：发布物 frontmatter 的 tags > 分类/目录名映射 > 名称与描述关键词。
#[derive(Debug, serde::Serialize)]
pub struct TagSuggestions {
    /// 推荐的标签（已归一化、去重、限长，全部在受控词表内）
    pub suggested: Vec<String>,
    /// 受控词表全集，供候选下拉展示
    pub vocabulary: Vec<String>,
}

#[tauri::command]
pub async fn enterprise_suggest_tags(
    central_path: String,
    name: String,
    description: String,
    category: Option<String>,
) -> Result<TagSuggestions, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        use crate::core::tag_suggest::{self, TagSuggestionInput};
        let frontmatter_tags = tag_suggest::read_frontmatter_tags(std::path::Path::new(&central_path));
        let suggested = tag_suggest::suggest_tags(&TagSuggestionInput {
            name: &name,
            description: &description,
            category: category.as_deref(),
            frontmatter_tags: &frontmatter_tags,
        });
        Ok(TagSuggestions {
            suggested,
            vocabulary: tag_suggest::CONTROLLED_VOCABULARY
                .iter()
                .map(|s| s.to_string())
                .collect(),
        })
    })
    .await?
}

/// 把本地 agent（central_path 目录内容）打包 zip 上传/发布到企业服务器。
/// 服务端做安全扫描；失败会带出 HTTP 400 的错误信息。
/// version 留空 = 用 AGENT.md frontmatter 的 version；两者都没有才由服务端自动递增。
/// displayName 从 AGENT.md frontmatter 透传，让同事在市场里看到中文名而不是身份名。
/// tags 留空 = 沿用 AGENT.md frontmatter 里的标签。
#[tauri::command]
pub async fn enterprise_upload_agent(
    name: String,
    central_path: String,
    version: Option<String>,
    visibility: Option<String>,
    tags: Option<Vec<String>>,
) -> Result<UploadResponse, AppError> {
    // 上传前先检查登录态（无 token 直接报错，避免白白打包）。
    {
        let api_guard = get_or_create_api();
        let api = api_guard.as_ref().unwrap();
        if api.get_token().is_none() {
            return Err(AppError::internal("Not authenticated"));
        }
    }
    tauri::async_runtime::spawn_blocking(move || {
        let dir = std::path::Path::new(&central_path);
        // frontmatter 里的 version / displayName 在上传前读出来：
        // 版本留空时服务端只会自动递增到 1.0.x，包内声明的 1.1.0 会被丢掉；
        // displayName 不透传的话同事在市场里只看到 product-manager-agent 这种身份名。
        let parsed = crate::core::agent_variant::parse_agent_file(dir);
        let frontmatter_version = parsed.as_ref().and_then(|p| p.version.clone());
        let display_name = parsed.as_ref().and_then(|p| p.display_name.clone());
        let effective_version = version
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_string)
            .or(frontmatter_version);

        let zip_bytes = crate::core::skill_packer::pack_dir(dir)
            .map_err(|e| AppError::internal(format!("Failed to package agent: {}", e)))?;
        let api_guard = get_or_create_api();
        let api = api_guard.as_ref().unwrap();
        if api.get_token().is_none() {
            return Err(AppError::internal("Not authenticated"));
        }
        api.upload_agent(
            &name,
            zip_bytes,
            effective_version.as_deref(),
            visibility.as_deref(),
            tags.as_deref(),
            display_name.as_deref(),
        )
        .map_err(|e| AppError::internal(format!("Upload failed: {}", e)))
    })
    .await?
}

/// 从企业服务器下载指定 agent 版本并安装进中央库
/// （~/.skills-manager/agents/<name>/，AGENT.md + 变体文件原样保留）。
#[derive(Debug, serde::Serialize)]
pub struct EnterpriseAgentInstallResult {
    pub agent: crate::core::agent_store::AgentRecord,
    /// Tool keys the agent was deployed to right after install.
    pub deployed: Vec<String>,
    /// `"<tool>: <error>"` for tools the deploy attempt failed on
    /// (e.g. codex without a generated variant).
    pub failed: Vec<String>,
}

#[tauri::command]
pub async fn enterprise_install_agent(
    name: String,
    version: String,
    store: tauri::State<'_, std::sync::Arc<crate::core::skill_store::SkillStore>>,
) -> Result<EnterpriseAgentInstallResult, AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let agent = crate::core::agent_service::install_enterprise_agent(&store, &name, &version)?;
        // Installing into the central library alone leaves the agent invisible
        // in every tool (they only read their own deployment dirs), so
        // "安装成功" used to be a lie. Deploy to the enabled tools right away.
        let (deployed, failed) =
            crate::core::agent_service::deploy_agent_to_enabled_tools(&store, &agent.id);
        Ok::<_, anyhow::Error>(EnterpriseAgentInstallResult {
            agent,
            deployed,
            failed,
        })
    })
    .await?
    .map_err(AppError::db)
}

/// 同步打包 central_path 目录内容为 zip 并上传到企业服务器。
/// 必须在 spawn_blocking 内调用（pack 走 std::fs，upload 走 reqwest::blocking + std Mutex）。
fn pack_and_upload(
    name: &str,
    central_path: &str,
    version: Option<&str>,
    visibility: Option<&str>,
    tags: Option<&[String]>,
) -> Result<UploadResponse, AppError> {
    let zip_bytes = skill_packer::pack_dir(std::path::Path::new(central_path))
        .map_err(|e| AppError::internal(format!("Failed to package skill: {}", e)))?;

    let api_guard = get_or_create_api();
    let api = api_guard.as_ref().unwrap();
    if api.get_token().is_none() {
        return Err(AppError::internal("Not authenticated"));
    }
    api.upload_skill(name, zip_bytes, version, visibility, tags)
        .map_err(|e| AppError::internal(format!("Upload failed: {}", e)))
}

/// 把本地技能（central_path 目录内容）打包上传/发布到企业服务器。
/// 服务端做安全扫描：不过返回 HTTP 400，错误信息会一并带出。
/// version 留空 = 服务端自动递增；tags 留空 = 沿用 SKILL.md frontmatter 里的标签。
#[tauri::command]
pub async fn enterprise_upload_skill(
    name: String,
    central_path: String,
    version: Option<String>,
    visibility: Option<String>,
    tags: Option<Vec<String>>,
) -> Result<UploadResponse, AppError> {
    // 上传前先检查登录态（无 token 直接报错，避免白白打包）。
    {
        let api_guard = get_or_create_api();
        let api = api_guard.as_ref().unwrap();
        if api.get_token().is_none() {
            return Err(AppError::internal("Not authenticated"));
        }
    }

    tauri::async_runtime::spawn_blocking(move || {
        pack_and_upload(
            &name,
            &central_path,
            version.as_deref(),
            visibility.as_deref(),
            tags.as_deref(),
        )
    })
    .await?
}

/// Delete an enterprise skill and all published versions.
#[tauri::command]
pub async fn enterprise_delete_skill(name: String) -> Result<(), AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        let api_guard = get_or_create_api();
        let api = api_guard.as_ref().unwrap();
        if api.get_token().is_none() {
            return Err(AppError::internal("Not authenticated"));
        }
        api.delete_skill(&name)
            .map_err(|e| AppError::internal(format!("Delete enterprise skill failed: {e:#}")))
    })
    .await?
}
