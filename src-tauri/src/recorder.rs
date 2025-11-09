use chrono::{Local, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use tokio::fs;
use tokio::io::AsyncWriteExt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordedStep {
    pub ts: i64,
    #[serde(rename = "type")]
    pub r#type: String,
    pub params: Value,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub inputs: Option<Vec<String>>,
    #[serde(default)]
    pub outputs: Option<Vec<PipelineArtifactRef>>,
    #[serde(default)]
    pub meta: Option<PipelineStepMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ManualHistory {
    session_id: String,
    editor_file: String,
    steps: Vec<RecordedStep>,
}

impl ManualHistory {
    fn new(session_id: String, editor_file: String) -> Self {
        Self {
            session_id,
            editor_file,
            steps: Vec::new(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct PipelineMeta {
    project_name: String,
    template: Option<String>,
    created_at: String,
    author: Option<String>,
    encoding: Option<String>,
    newline: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct TargetConfig {
    include: Vec<String>,
    exclude: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct OutputSettings {
    format: String,
    path: String,
    keep_intermediate: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PipelineArtifactRef {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub slot: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct PipelineYamlStep {
    id: String,
    #[serde(rename = "type")]
    r#type: String,
    params: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inputs: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    outputs: Option<Vec<PipelineArtifactRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    meta: Option<PipelineStepMeta>,
}

#[derive(Debug, Serialize, Deserialize)]
struct PipelineDocument {
    version: u8,
    meta: PipelineMeta,
    targets: TargetConfig,
    pipeline: Vec<PipelineYamlStep>,
    output: OutputSettings,
}

impl Default for PipelineDocument {
    fn default() -> Self {
        Self {
            version: 1,
            meta: PipelineMeta::default(),
            targets: TargetConfig {
                include: vec!["input/**/*.txt".to_string()],
                exclude: vec![],
            },
            pipeline: Vec::new(),
            output: OutputSettings {
                format: "markdown".to_string(),
                path: "./output/final_text.md".to_string(),
                keep_intermediate: true,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StepInputMeta {
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PipelineStepMeta {
    #[serde(default)]
    pub input: Option<StepInputMeta>,
    #[serde(default)]
    pub notes: Option<String>,
}

fn ensure_history_path(project_root: &Path, session: Option<&str>) -> Result<PathBuf, String> {
    let history_dir = project_root.join("history");
    std::fs::create_dir_all(&history_dir)
        .map_err(|e| format!("履歴ディレクトリの作成に失敗: {e}"))?;
    let sid = session
        .map(|s| s.to_string())
        .unwrap_or_else(|| Utc::now().format("%Y%m%d").to_string());
    Ok(history_dir.join(format!("manual_steps_{sid}.json")))
}

async fn read_history(file_path: &Path, editor_file: &str) -> Result<ManualHistory, String> {
    if file_path.exists() {
        let content = fs::read_to_string(file_path)
            .await
            .map_err(|e| format!("履歴ファイルの読み込みに失敗: {e}"))?;
        serde_json::from_str(&content).map_err(|e| format!("履歴JSONの解析に失敗: {e}"))
    } else {
        Ok(ManualHistory::new(
            file_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("session")
                .replace("manual_steps_", ""),
            editor_file.to_string(),
        ))
    }
}

async fn write_history(file_path: &Path, history: &ManualHistory) -> Result<(), String> {
    let json = serde_json::to_string_pretty(history)
        .map_err(|e| format!("履歴のシリアライズに失敗: {e}"))?;
    if let Some(parent) = file_path.parent() {
        fs::create_dir_all(parent)
            .await
            .map_err(|e| format!("履歴ディレクトリの作成に失敗: {e}"))?;
    }
    let mut file = fs::File::create(file_path)
        .await
        .map_err(|e| format!("履歴ファイルの作成に失敗: {e}"))?;
    file.write_all(json.as_bytes())
        .await
        .map_err(|e| format!("履歴ファイルの書き込みに失敗: {e}"))?;
    Ok(())
}

fn infer_project_name(project_root: &Path) -> String {
    project_root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project")
        .to_string()
}

fn collect_history_files(
    project_root: &Path,
    session_id: Option<&str>,
) -> Result<Vec<PathBuf>, String> {
    let history_dir = project_root.join("history");
    if !history_dir.exists() {
        return Err(
            "historyディレクトリが存在しません。record_stepを先に実行してください。".to_string(),
        );
    }

    if let Some(id) = session_id {
        let file = history_dir.join(format!("manual_steps_{id}.json"));
        if file.exists() {
            Ok(vec![file])
        } else {
            Err(format!(
                "指定されたセッションIDの履歴が見つかりません: {id}"
            ))
        }
    } else {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(&history_dir)
            .map_err(|e| format!("履歴ディレクトリの読み込みに失敗: {e}"))?
        {
            let entry = entry.map_err(|e| format!("履歴エントリの取得に失敗: {e}"))?;
            let path = entry.path();
            if path
                .file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.starts_with("manual_steps_") && name.ends_with(".json"))
                .unwrap_or(false)
            {
                files.push(path);
            }
        }
        if files.is_empty() {
            Err("履歴ファイルが存在しません".to_string())
        } else {
            Ok(files)
        }
    }
}

#[tauri::command]
pub async fn record_step(
    project_root: String,
    editor_file: String,
    step: RecordedStep,
) -> Result<(), String> {
    let root = PathBuf::from(&project_root);
    let history_path = ensure_history_path(&root, None)?;
    let mut history = read_history(&history_path, &editor_file).await?;
    history.editor_file = editor_file;
    history.steps.push(step);
    write_history(&history_path, &history).await
}

#[tauri::command]
pub async fn generate_pipeline_yaml(
    project_root: String,
    session_id: Option<String>,
    dest: Option<String>,
) -> Result<String, String> {
    let root = PathBuf::from(&project_root);
    let history_files = collect_history_files(&root, session_id.as_deref())?;
    let mut pipeline_doc = PipelineDocument::default();
    pipeline_doc.meta.project_name = infer_project_name(&root);
    pipeline_doc.meta.created_at = Local::now().format("%Y-%m-%d").to_string();
    pipeline_doc.meta.encoding = Some("utf-8".to_string());
    pipeline_doc.meta.newline = Some("lf".to_string());

    let mut steps = Vec::new();
    for history_path in history_files {
        let content = tokio::fs::read_to_string(&history_path)
            .await
            .map_err(|e| format!("履歴の読み込みに失敗: {e}"))?;
        let history: ManualHistory =
            serde_json::from_str(&content).map_err(|e| format!("履歴JSONの解析に失敗: {e}"))?;
        for recorded in history.steps {
            let step_type = recorded.r#type;
            let step_ts = recorded.ts;
            let step_id = format!("{}_{}", step_type, step_ts);
            steps.push(PipelineYamlStep {
                id: step_id,
                r#type: step_type,
                params: recorded.params,
                name: recorded.name,
                tags: recorded.tags,
                inputs: recorded.inputs,
                outputs: recorded.outputs,
                meta: recorded.meta,
            });
        }
    }

    pipeline_doc.pipeline = steps;
    let yaml =
        serde_yaml::to_string(&pipeline_doc).map_err(|e| format!("YAMLの生成に失敗: {e}"))?;

    let yaml_dest = dest
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("project.yaml"));

    if let Some(parent) = yaml_dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| format!("出力先ディレクトリの作成に失敗: {e}"))?;
    }

    tokio::fs::write(&yaml_dest, &yaml)
        .await
        .map_err(|e| format!("YAMLファイルの書き込みに失敗: {e}"))?;

    Ok(yaml)
}
