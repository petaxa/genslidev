use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

const PROJECT_DIR: &str = ".genslidev";
const MANIFEST_FILE: &str = "project.json";
const CHAT_FILE: &str = "chat.json";
const CONTEXT_FILE: &str = "last-agent-context.md";
const TOKEN_BLOCK_START: &str = "/* genslidev:tokens:start */";
const TOKEN_BLOCK_END: &str = "/* genslidev:tokens:end */";
const DEFAULT_CODEX_COMMAND: &str =
    "codex --ask-for-approval never exec --sandbox workspace-write --skip-git-repo-check -";

type CommandResult<T> = Result<T, String>;

#[derive(Debug, Default)]
struct AppState {
    preview: Mutex<Option<RunningPreview>>,
}

#[derive(Debug)]
struct RunningPreview {
    project_path: PathBuf,
    port: u16,
    child: Child,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct AgentSettings {
    name: String,
    command: String,
}

impl Default for AgentSettings {
    fn default() -> Self {
        Self {
            name: "Codex".to_string(),
            command: DEFAULT_CODEX_COMMAND.to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct DesignTokens {
    main_color: String,
    accent_color: String,
    background_color: String,
    text_color: String,
    font_family: String,
    base_font_size: String,
    heading_font_size: String,
    spacing: String,
    radius: String,
}

impl Default for DesignTokens {
    fn default() -> Self {
        Self {
            main_color: "#0f766e".to_string(),
            accent_color: "#c2410c".to_string(),
            background_color: "#f8fafc".to_string(),
            text_color: "#111827".to_string(),
            font_family: "Inter, Avenir, Helvetica, Arial, sans-serif".to_string(),
            base_font_size: "18px".to_string(),
            heading_font_size: "44px".to_string(),
            spacing: "32px".to_string(),
            radius: "8px".to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ProjectManifest {
    name: String,
    path: String,
    agent: AgentSettings,
    preview_port: Option<u16>,
    design_tokens: DesignTokens,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ChatMessage {
    role: String,
    content: String,
    timestamp: String,
    context: Option<MessageContext>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct MessageContext {
    slide_number: Option<u32>,
    selected_element: Option<ElementContext>,
    agent_name: Option<String>,
    changed_files: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ElementContext {
    slide_number: u32,
    tag_name: String,
    id: Option<String>,
    class_name: Option<String>,
    inner_text: String,
    outer_html: String,
    rect: ElementRect,
    source: Option<ElementSource>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ElementRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ElementSource {
    path: String,
    line: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectState {
    name: String,
    path: String,
    slides_markdown: String,
    design_tokens: DesignTokens,
    chat_history: Vec<ChatMessage>,
    agent: AgentSettings,
    preview_url: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateProjectRequest {
    project_name: String,
    base_directory: String,
    initial_prompt: String,
    agent_name: String,
    agent_command: String,
    template: String,
}

#[derive(Debug, Clone, Copy)]
enum AgentTaskKind {
    InitialDeck,
    Revision,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveDesignTokensRequest {
    project_path: String,
    design_tokens: DesignTokens,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RunAgentRequest {
    project_path: String,
    instruction: String,
    agent_name: String,
    agent_command: String,
    slide_number: Option<u32>,
    selected_element: Option<ElementContext>,
    design_tokens: Option<DesignTokens>,
    chat_history: Vec<ChatMessage>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentRunResult {
    ok: bool,
    summary: String,
    stdout: String,
    stderr: String,
    exit_code: Option<i32>,
    changed_files: Vec<String>,
    project: ProjectState,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PreviewResult {
    url: String,
    port: u16,
    log_path: String,
}

#[tauri::command]
fn suggest_project_base_directory() -> String {
    home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Documents")
        .join("genslidev-projects")
        .to_string_lossy()
        .to_string()
}

#[tauri::command]
fn create_project(request: CreateProjectRequest) -> CommandResult<ProjectState> {
    let project_name = clean_required("project name", &request.project_name)?;
    let agent_command = clean_required("agent command", &request.agent_command)?;
    let base_directory = expand_user_path(&request.base_directory);
    let project_dir = base_directory.join(slugify(&project_name));

    if project_dir.exists()
        && project_dir
            .read_dir()
            .map_err(error_to_string)?
            .next()
            .is_some()
    {
        return Err(format!(
            "Project directory already exists and is not empty: {}",
            project_dir.display()
        ));
    }

    fs::create_dir_all(&base_directory).map_err(error_to_string)?;
    let scaffold_output = run_slidev_scaffold(&base_directory, &project_dir)?;
    ensure_project(&project_dir)?;

    let tokens = DesignTokens::default();
    let agent_name = fallback_to(&request.agent_name, "Codex");
    let agent = AgentSettings {
        name: agent_name.clone(),
        command: normalize_agent_command(&agent_name, &agent_command),
    };
    let manifest = ProjectManifest {
        name: project_name.clone(),
        path: project_dir.to_string_lossy().to_string(),
        agent,
        preview_port: None,
        design_tokens: tokens.clone(),
    };

    normalize_slidev_package_json(&project_dir)?;
    write_text(&project_dir.join("style.css"), &render_token_css(&tokens))?;
    write_manifest(&project_dir, &manifest)?;

    let create_instruction = build_initial_deck_instruction(
        &project_name,
        &request.initial_prompt,
        &request.template,
        &scaffold_output,
    );
    let agent_result = run_agent_for_project(
        RunAgentRequest {
            project_path: project_dir.to_string_lossy().to_string(),
            instruction: create_instruction,
            agent_name: manifest.agent.name.clone(),
            agent_command: manifest.agent.command.clone(),
            slide_number: Some(1),
            selected_element: None,
            design_tokens: Some(tokens),
            chat_history: Vec::new(),
        },
        AgentTaskKind::InitialDeck,
    )?;

    if !agent_result.ok {
        return Err(format!(
            "Slidev project was scaffolded, but the LLM agent failed to create the initial deck.\n\n{}",
            format_agent_failure(&agent_result)
        ));
    }

    read_project(project_dir.to_string_lossy().to_string())
}

#[tauri::command]
fn open_project(project_path: String) -> CommandResult<ProjectState> {
    let project_dir = expand_user_path(&project_path);
    ensure_project(&project_dir)?;

    if !manifest_path(&project_dir).exists() {
        let inferred_name = project_dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Slidev Project")
            .to_string();
        let manifest = ProjectManifest {
            name: inferred_name,
            path: project_dir.to_string_lossy().to_string(),
            agent: AgentSettings::default(),
            preview_port: None,
            design_tokens: read_tokens_from_manifest(&project_dir).unwrap_or_default(),
        };
        fs::create_dir_all(project_dir.join(PROJECT_DIR)).map_err(error_to_string)?;
        write_manifest(&project_dir, &manifest)?;
    }

    read_project(project_dir.to_string_lossy().to_string())
}

#[tauri::command]
fn read_project(project_path: String) -> CommandResult<ProjectState> {
    let project_dir = expand_user_path(&project_path);
    ensure_project(&project_dir)?;

    let mut manifest = read_manifest(&project_dir)?;
    manifest.path = project_dir.to_string_lossy().to_string();
    migrate_manifest_agent_command(&project_dir, &mut manifest)?;
    let slides_markdown = read_text(&project_dir.join("slides.md"))?;
    let chat_history = read_chat_history(&project_dir).unwrap_or_default();
    let preview_url = manifest
        .preview_port
        .map(|port| format!("http://127.0.0.1:{port}"));

    Ok(ProjectState {
        name: manifest.name,
        path: manifest.path,
        slides_markdown,
        design_tokens: manifest.design_tokens,
        chat_history,
        agent: manifest.agent,
        preview_url,
    })
}

#[tauri::command]
fn save_design_tokens(request: SaveDesignTokensRequest) -> CommandResult<ProjectState> {
    let project_dir = expand_user_path(&request.project_path);
    ensure_project(&project_dir)?;

    let mut manifest = read_manifest(&project_dir)?;
    manifest.design_tokens = request.design_tokens.clone();
    write_manifest(&project_dir, &manifest)?;

    let style_path = project_dir.join("style.css");
    let existing_style = if style_path.exists() {
        read_text(&style_path)?
    } else {
        String::new()
    };
    write_text(
        &style_path,
        &upsert_token_css(&existing_style, &request.design_tokens),
    )?;

    read_project(project_dir.to_string_lossy().to_string())
}

#[tauri::command]
fn run_agent(request: RunAgentRequest) -> CommandResult<AgentRunResult> {
    run_agent_for_project(request, AgentTaskKind::Revision)
}

fn run_agent_for_project(
    request: RunAgentRequest,
    task_kind: AgentTaskKind,
) -> CommandResult<AgentRunResult> {
    let project_dir = expand_user_path(&request.project_path);
    ensure_project(&project_dir)?;

    let started_at = SystemTime::now();
    let mut manifest = read_manifest(&project_dir)?;
    let agent_name = fallback_to(&request.agent_name, "Codex");
    manifest.agent = AgentSettings {
        name: agent_name.clone(),
        command: normalize_agent_command(&agent_name, &request.agent_command),
    };
    if manifest.agent.command.trim().is_empty() {
        return Err("An LLM agent command is required. Choose Codex, Claude Code, or provide a custom non-interactive command that reads the prompt from stdin.".to_string());
    }
    if let Some(tokens) = &request.design_tokens {
        manifest.design_tokens = tokens.clone();
    }
    write_manifest(&project_dir, &manifest)?;

    let context = build_agent_context(&project_dir, &request, &manifest, task_kind)?;
    write_text(&project_dir.join(PROJECT_DIR).join(CONTEXT_FILE), &context)?;

    let output = run_external_agent(&project_dir, &manifest.agent.command, &context)?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let exit_code = output.status.code();
    let ok = output.status.success();
    let summary = if ok {
        match task_kind {
            AgentTaskKind::InitialDeck => "LLM agent created the initial Slidev deck.".to_string(),
            AgentTaskKind::Revision => "LLM agent applied the requested revision.".to_string(),
        }
    } else {
        "LLM agent failed. Review stderr and the saved prompt context.".to_string()
    };

    let changed_files = collect_changed_files(&project_dir, started_at)?;
    let mut chat_history = if request.chat_history.is_empty() {
        read_chat_history(&project_dir).unwrap_or_default()
    } else {
        request.chat_history
    };
    chat_history.push(ChatMessage {
        role: "user".to_string(),
        content: request.instruction.trim().to_string(),
        timestamp: now_stamp(),
        context: Some(MessageContext {
            slide_number: request.slide_number,
            selected_element: request.selected_element.clone(),
            agent_name: Some(manifest.agent.name.clone()),
            changed_files: Vec::new(),
        }),
    });
    chat_history.push(ChatMessage {
        role: "assistant".to_string(),
        content: summary.clone(),
        timestamp: now_stamp(),
        context: Some(MessageContext {
            slide_number: request.slide_number,
            selected_element: request.selected_element,
            agent_name: Some(manifest.agent.name),
            changed_files: changed_files.clone(),
        }),
    });
    write_chat_history(&project_dir, &chat_history)?;

    Ok(AgentRunResult {
        ok,
        summary,
        stdout,
        stderr,
        exit_code,
        changed_files,
        project: read_project(project_dir.to_string_lossy().to_string())?,
    })
}

#[tauri::command]
fn start_slidev_preview(
    state: tauri::State<'_, AppState>,
    project_path: String,
) -> CommandResult<PreviewResult> {
    let project_dir = expand_user_path(&project_path);
    ensure_project(&project_dir)?;

    let mut running = state.preview.lock().map_err(|error| error.to_string())?;
    if let Some(preview) = running.as_mut() {
        if preview.project_path == project_dir
            && preview.child.try_wait().map_err(error_to_string)?.is_none()
        {
            return Ok(PreviewResult {
                url: format!("http://127.0.0.1:{}", preview.port),
                port: preview.port,
                log_path: project_dir
                    .join(PROJECT_DIR)
                    .join("slidev.log")
                    .to_string_lossy()
                    .to_string(),
            });
        }

        let _ = preview.child.kill();
    }
    *running = None;

    let port = pick_free_port()?;
    let log_path = project_dir.join(PROJECT_DIR).join("slidev.log");
    let log = fs::File::create(&log_path).map_err(error_to_string)?;
    let log_err = log.try_clone().map_err(error_to_string)?;
    let mut command = Command::new("vp");
    command
        .arg("run")
        .arg("dev")
        .arg("--")
        .arg("--port")
        .arg(port.to_string())
        .arg("--open")
        .arg("false")
        .current_dir(&project_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err));

    let child = command.spawn().map_err(|error| {
        format!(
            "Failed to start Slidev preview with `vp run dev`: {error}. Install Vite+ and project dependencies, then retry."
        )
    })?;

    let mut manifest = read_manifest(&project_dir)?;
    manifest.preview_port = Some(port);
    write_manifest(&project_dir, &manifest)?;

    *running = Some(RunningPreview {
        project_path: project_dir.clone(),
        port,
        child,
    });

    Ok(PreviewResult {
        url: format!("http://127.0.0.1:{port}"),
        port,
        log_path: log_path.to_string_lossy().to_string(),
    })
}

#[tauri::command]
fn stop_slidev_preview(
    state: tauri::State<'_, AppState>,
    project_path: Option<String>,
) -> CommandResult<()> {
    let mut running = state.preview.lock().map_err(|error| error.to_string())?;
    if let Some(preview) = running.as_mut() {
        let should_stop = project_path
            .as_ref()
            .map(|path| expand_user_path(path) == preview.project_path)
            .unwrap_or(true);
        if should_stop {
            let _ = preview.child.kill();
            *running = None;
        }
    }

    Ok(())
}

fn ensure_project(project_dir: &Path) -> CommandResult<()> {
    if !project_dir.exists() {
        return Err(format!(
            "Project path does not exist: {}",
            project_dir.display()
        ));
    }
    if !project_dir.join("slides.md").exists() {
        return Err(format!(
            "This does not look like a Slidev project because slides.md is missing: {}",
            project_dir.display()
        ));
    }
    Ok(())
}

fn clean_required(label: &str, value: &str) -> CommandResult<String> {
    let cleaned = value.trim();
    if cleaned.is_empty() {
        Err(format!("{label} is required"))
    } else {
        Ok(cleaned.to_string())
    }
}

fn fallback_to(value: &str, fallback: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

fn slugify(value: &str) -> String {
    let mut slug = String::new();
    for character in value.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
        } else if (character.is_whitespace() || character == '-' || character == '_')
            && !slug.ends_with('-')
        {
            slug.push('-');
        }
    }

    let slug = slug.trim_matches('-');
    if slug.is_empty() {
        "slidev-deck".to_string()
    } else {
        slug.to_string()
    }
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
}

fn expand_user_path(path: &str) -> PathBuf {
    let trimmed = path.trim();
    if trimmed == "~" {
        return home_dir().unwrap_or_else(|| PathBuf::from(trimmed));
    }

    if let Some(rest) = trimmed.strip_prefix("~/") {
        if let Some(home) = home_dir() {
            return home.join(rest);
        }
    }

    PathBuf::from(trimmed)
}

fn manifest_path(project_dir: &Path) -> PathBuf {
    project_dir.join(PROJECT_DIR).join(MANIFEST_FILE)
}

fn chat_path(project_dir: &Path) -> PathBuf {
    project_dir.join(PROJECT_DIR).join(CHAT_FILE)
}

fn read_manifest(project_dir: &Path) -> CommandResult<ProjectManifest> {
    let path = manifest_path(project_dir);
    let content = read_text(&path)?;
    serde_json::from_str(&content).map_err(error_to_string)
}

fn migrate_manifest_agent_command(
    project_dir: &Path,
    manifest: &mut ProjectManifest,
) -> CommandResult<()> {
    let next_command = normalize_agent_command(&manifest.agent.name, &manifest.agent.command);
    if next_command != manifest.agent.command {
        manifest.agent.command = next_command;
        write_manifest(project_dir, manifest)?;
    }

    Ok(())
}

fn normalize_agent_command(agent_name: &str, command: &str) -> String {
    let normalized_spacing = command.split_whitespace().collect::<Vec<_>>().join(" ");
    if agent_name.trim().eq_ignore_ascii_case("codex")
        && matches!(
            normalized_spacing.as_str(),
            "codex exec --sandbox workspace-write --ask-for-approval never --skip-git-repo-check -"
                | "codex exec --ask-for-approval never --sandbox workspace-write --skip-git-repo-check -"
        )
    {
        DEFAULT_CODEX_COMMAND.to_string()
    } else {
        command.trim().to_string()
    }
}

fn write_manifest(project_dir: &Path, manifest: &ProjectManifest) -> CommandResult<()> {
    fs::create_dir_all(project_dir.join(PROJECT_DIR)).map_err(error_to_string)?;
    let content = serde_json::to_string_pretty(manifest).map_err(error_to_string)?;
    write_text(&manifest_path(project_dir), &format!("{content}\n"))
}

fn read_chat_history(project_dir: &Path) -> CommandResult<Vec<ChatMessage>> {
    let path = chat_path(project_dir);
    if !path.exists() {
        return Ok(Vec::new());
    }

    let content = read_text(&path)?;
    serde_json::from_str(&content).map_err(error_to_string)
}

fn write_chat_history(project_dir: &Path, history: &[ChatMessage]) -> CommandResult<()> {
    fs::create_dir_all(project_dir.join(PROJECT_DIR)).map_err(error_to_string)?;
    let content = serde_json::to_string_pretty(history).map_err(error_to_string)?;
    write_text(&chat_path(project_dir), &format!("{content}\n"))
}

fn read_tokens_from_manifest(project_dir: &Path) -> Option<DesignTokens> {
    read_manifest(project_dir)
        .ok()
        .map(|manifest| manifest.design_tokens)
}

fn read_text(path: &Path) -> CommandResult<String> {
    fs::read_to_string(path).map_err(error_to_string)
}

fn write_text(path: &Path, content: &str) -> CommandResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(error_to_string)?;
    }
    fs::write(path, content).map_err(error_to_string)
}

fn run_slidev_scaffold(base_directory: &Path, project_dir: &Path) -> CommandResult<String> {
    let target = project_dir
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("Invalid project directory: {}", project_dir.display()))?;

    let output = Command::new("vp")
        .arg("create")
        .arg("slidev")
        .arg("--no-interactive")
        .arg("--no-git")
        .arg("--no-hooks")
        .arg("--package-manager")
        .arg("pnpm")
        .arg("--")
        .arg(target)
        .current_dir(base_directory)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(error_to_string)?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    if !output.status.success() {
        return Err(format!(
            "`vp create slidev` failed while scaffolding the project.\n\nstdout:\n{stdout}\n\nstderr:\n{stderr}"
        ));
    }

    Ok(format!("stdout:\n{stdout}\n\nstderr:\n{stderr}"))
}

fn normalize_slidev_package_json(project_dir: &Path) -> CommandResult<()> {
    let package_path = project_dir.join("package.json");
    let content = read_text(&package_path)?;
    let mut package_json: serde_json::Value =
        serde_json::from_str(&content).map_err(error_to_string)?;

    let scripts = package_json
        .get_mut("scripts")
        .and_then(serde_json::Value::as_object_mut)
        .ok_or_else(|| "package.json is missing a scripts object".to_string())?;
    scripts.insert(
        "dev".to_string(),
        serde_json::Value::String("slidev --host 127.0.0.1 --open false".to_string()),
    );

    let formatted = serde_json::to_string_pretty(&package_json).map_err(error_to_string)?;
    write_text(&package_path, &format!("{formatted}\n"))
}

fn build_initial_deck_instruction(
    project_name: &str,
    initial_prompt: &str,
    template: &str,
    scaffold_output: &str,
) -> String {
    format!(
        r#"Create the initial Slidev presentation for this genslidev project.

Project name: {project_name}
Deck style / template hint: {template}

User's deck request:

{initial_prompt}

The project has already been scaffolded with `vp create slidev --no-interactive -- <project>`.
Replace the starter Slidev content with a real presentation that satisfies the user's request.

Implementation requirements:

- Edit the generated Slidev project directly.
- Prefer `slides.md` for deck content and `style.css` for shared visual tokens/styles.
- Keep the project runnable with `vp run dev`.
- Use Slidev semantics: headmatter/frontmatter, slide separators, layouts, Markdown, Vue components only when they materially help.
- Produce a complete first draft, not a placeholder note.
- Do not start the dev server.

Scaffold log:

```text
{scaffold_output}
```
"#,
        project_name = project_name.trim(),
        template = fallback_to(template, "default"),
        initial_prompt = initial_prompt.trim(),
    )
}

fn render_token_css(tokens: &DesignTokens) -> String {
    format!(
        r#"{TOKEN_BLOCK_START}
:root {{
  --genslidev-main-color: {main};
  --genslidev-accent-color: {accent};
  --genslidev-background-color: {background};
  --genslidev-text-color: {text};
  --genslidev-font-family: {font_family};
  --genslidev-base-font-size: {base_size};
  --genslidev-heading-font-size: {heading_size};
  --genslidev-spacing: {spacing};
  --genslidev-radius: {radius};
}}

.slidev-layout {{
  color: var(--genslidev-text-color);
  background: var(--genslidev-background-color);
  font-family: var(--genslidev-font-family);
  font-size: var(--genslidev-base-font-size);
}}

.slidev-layout h1,
.slidev-layout h2 {{
  color: var(--genslidev-main-color);
  font-size: var(--genslidev-heading-font-size);
  letter-spacing: 0;
}}

.slidev-layout a,
.slidev-layout strong {{
  color: var(--genslidev-accent-color);
}}

.deck-kicker {{
  margin-top: var(--genslidev-spacing);
  color: var(--genslidev-accent-color);
  font-size: 0.72em;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}}
{TOKEN_BLOCK_END}
"#,
        main = tokens.main_color,
        accent = tokens.accent_color,
        background = tokens.background_color,
        text = tokens.text_color,
        font_family = tokens.font_family,
        base_size = tokens.base_font_size,
        heading_size = tokens.heading_font_size,
        spacing = tokens.spacing,
        radius = tokens.radius,
    )
}

fn upsert_token_css(existing: &str, tokens: &DesignTokens) -> String {
    let block = render_token_css(tokens);
    if let (Some(start), Some(end)) = (
        existing.find(TOKEN_BLOCK_START),
        existing.find(TOKEN_BLOCK_END),
    ) {
        let end = end + TOKEN_BLOCK_END.len();
        let mut next = String::new();
        next.push_str(existing[..start].trim_end());
        if !next.is_empty() {
            next.push_str("\n\n");
        }
        next.push_str(block.trim_end());
        next.push_str("\n");
        next.push_str(existing[end..].trim_start());
        next
    } else if existing.trim().is_empty() {
        block
    } else {
        format!("{}\n\n{}", existing.trim_end(), block)
    }
}

fn build_agent_context(
    project_dir: &Path,
    request: &RunAgentRequest,
    manifest: &ProjectManifest,
    task_kind: AgentTaskKind,
) -> CommandResult<String> {
    let slides = read_text(&project_dir.join("slides.md"))?;
    let tokens_json =
        serde_json::to_string_pretty(&manifest.design_tokens).map_err(error_to_string)?;
    let selected_json = request
        .selected_element
        .as_ref()
        .map(serde_json::to_string_pretty)
        .transpose()
        .map_err(error_to_string)?
        .unwrap_or_else(|| "null".to_string());
    let task_label = match task_kind {
        AgentTaskKind::InitialDeck => "initial deck generation",
        AgentTaskKind::Revision => "targeted deck revision",
    };

    Ok(format!(
        r#"# genslidev Agent Task

You are editing a Slidev project through genslidev.
Your job is {task_label}. You must edit files in this project directly.

## User Instruction

{instruction}

## Project

- Path: {path}
- Current slide: {slide}
- Agent: {agent}

## Selected DOM Element

```json
{selected_json}
```

## Design Tokens

```json
{tokens_json}
```

## Constraints

- Keep the project valid as a Slidev deck.
- For initial generation, replace starter content with a complete first draft.
- For revision requests, prefer small, focused edits.
- Respect the existing project structure and design tokens.
- If changing visual design, update `style.css` rather than scattering one-off styles.
- Do not start long-running dev servers.
- After edits, leave the project ready for preview.
- If possible, use `vp run build` or an appropriate lightweight check after substantial edits.

## Current slides.md

```md
{slides}
```
"#,
        instruction = request.instruction.trim(),
        path = project_dir.display(),
        slide = request
            .slide_number
            .map(|number| number.to_string())
            .unwrap_or_else(|| "unknown".to_string()),
        agent = manifest.agent.name,
        task_label = task_label,
    ))
}

fn run_external_agent(
    project_dir: &Path,
    command: &str,
    context: &str,
) -> CommandResult<std::process::Output> {
    let mut child = shell_command(command)
        .current_dir(project_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(error_to_string)?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(context.as_bytes())
            .map_err(error_to_string)?;
    }

    child.wait_with_output().map_err(error_to_string)
}

fn format_agent_failure(result: &AgentRunResult) -> String {
    let mut message = String::new();
    message.push_str(&result.summary);
    if let Some(code) = result.exit_code {
        message.push_str(&format!("\nexit code: {code}"));
    }
    if !result.stdout.trim().is_empty() {
        message.push_str("\n\nstdout:\n");
        message.push_str(result.stdout.trim());
    }
    if !result.stderr.trim().is_empty() {
        message.push_str("\n\nstderr:\n");
        message.push_str(result.stderr.trim());
    }
    message
}

#[cfg(target_os = "windows")]
fn shell_command(command: &str) -> Command {
    let mut shell = Command::new("cmd");
    shell.arg("/C").arg(command);
    shell
}

#[cfg(not(target_os = "windows"))]
fn shell_command(command: &str) -> Command {
    let mut shell = Command::new("sh");
    shell.arg("-lc").arg(command);
    shell
}

fn collect_changed_files(project_dir: &Path, since: SystemTime) -> CommandResult<Vec<String>> {
    let mut changed = Vec::new();
    collect_changed_files_inner(project_dir, project_dir, since, &mut changed)?;
    changed.sort();
    changed.dedup();
    Ok(changed)
}

fn collect_changed_files_inner(
    root: &Path,
    current: &Path,
    since: SystemTime,
    changed: &mut Vec<String>,
) -> CommandResult<()> {
    for entry in fs::read_dir(current).map_err(error_to_string)? {
        let entry = entry.map_err(error_to_string)?;
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().to_string();
        if [".git", "node_modules", ".slidev", "dist"].contains(&file_name.as_str()) {
            continue;
        }

        let metadata = entry.metadata().map_err(error_to_string)?;
        if metadata.is_dir() {
            collect_changed_files_inner(root, &path, since, changed)?;
        } else if metadata.modified().map_err(error_to_string)? >= since {
            changed.push(
                path.strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .to_string(),
            );
        }
    }
    Ok(())
}

fn pick_free_port() -> CommandResult<u16> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(error_to_string)?;
    listener
        .local_addr()
        .map(|address| address.port())
        .map_err(error_to_string)
}

fn now_stamp() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

fn error_to_string(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_legacy_codex_approval_flag_order() {
        assert_eq!(
            normalize_agent_command(
                "Codex",
                "codex exec --sandbox workspace-write --ask-for-approval never --skip-git-repo-check -"
            ),
            DEFAULT_CODEX_COMMAND
        );
    }

    #[test]
    fn migrates_legacy_codex_approval_flag_before_sandbox() {
        assert_eq!(
            normalize_agent_command(
                "codex",
                "codex exec --ask-for-approval never --sandbox workspace-write --skip-git-repo-check -"
            ),
            DEFAULT_CODEX_COMMAND
        );
    }

    #[test]
    fn preserves_custom_commands() {
        let command = "custom-agent --write";
        assert_eq!(normalize_agent_command("Custom", command), command);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            suggest_project_base_directory,
            create_project,
            open_project,
            read_project,
            save_design_tokens,
            run_agent,
            start_slidev_preview,
            stop_slidev_preview
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
