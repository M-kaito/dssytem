use chrono::Local;
use glob::{glob, Pattern};
use regex::RegexBuilder;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_yaml;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use tokio::fs;

#[derive(Debug, Deserialize, Clone)]
pub struct PipelineMeta {
    pub project_name: Option<String>,
    pub template: Option<String>,
    pub encoding: Option<String>,
    pub newline: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct TargetSpec {
    pub include: Vec<String>,
    pub exclude: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct OutputSettings {
    pub format: Option<String>,
    pub path: Option<String>,
    pub keep_intermediate: Option<bool>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct PipelineYamlStep {
    pub id: Option<String>,
    #[serde(rename = "type")]
    pub r#type: String,
    pub params: Value,
}

#[derive(Debug, Deserialize, Clone)]
pub struct PipelineDef {
    pub version: Option<u8>,
    pub meta: Option<PipelineMeta>,
    pub targets: TargetSpec,
    pub pipeline: Vec<PipelineYamlStep>,
    pub output: Option<OutputSettings>,
}

#[derive(Debug, Serialize, Clone)]
pub struct OutputEntry {
    pub path: String,
    pub status: String,
    pub message: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RunnerReport {
    pub started_at: String,
    pub finished_at: String,
    pub files_total: usize,
    pub steps_total: usize,
    pub success: usize,
    pub failed: usize,
    pub outputs: Vec<OutputEntry>,
    pub logs_path: String,
}

impl RunnerReport {
    fn new() -> Self {
        let now = Local::now().to_rfc3339();
        Self {
            started_at: now.clone(),
            finished_at: now,
            files_total: 0,
            steps_total: 0,
            success: 0,
            failed: 0,
            outputs: Vec::new(),
            logs_path: String::new(),
        }
    }

    fn finish(&mut self) {
        self.finished_at = Local::now().to_rfc3339();
    }
}

fn resolve_yaml_path(project_root: &str, yaml_path: Option<String>) -> PathBuf {
    yaml_path
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(project_root).join("project.yaml"))
}

fn ensure_dir(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("ディレクトリの作成に失敗しました: {e}"))?;
    }
    Ok(())
}

fn read_pipeline_yaml(path: &Path) -> Result<PipelineDef, String> {
    let content =
        std::fs::read_to_string(path).map_err(|e| format!("YAMLの読み込みに失敗: {e}"))?;
    serde_yaml::from_str(&content).map_err(|e| format!("YAMLの解析に失敗: {e}"))
}

fn compile_excludes(_root: &Path, patterns: Option<&Vec<String>>) -> Vec<Pattern> {
    patterns
        .unwrap_or(&vec![])
        .iter()
        .filter_map(|pattern| {
            let rel = pattern.replace('\\', "/");
            Pattern::new(&rel).ok()
        })
        .collect()
}

fn matches_exclude(path: &Path, root: &Path, excludes: &[Pattern]) -> bool {
    if excludes.is_empty() {
        return false;
    }
    let rel = path.strip_prefix(root).unwrap_or(path);
    let rel_str = rel.to_string_lossy().replace('\\', "/");
    excludes.iter().any(|pattern| pattern.matches(&rel_str))
}

fn collect_target_files(
    project_root: &Path,
    targets: &TargetSpec,
) -> Result<HashSet<PathBuf>, String> {
    let mut files = HashSet::new();
    let excludes = compile_excludes(project_root, targets.exclude.as_ref());
    for pattern in &targets.include {
        let abs_pattern = project_root.join(pattern);
        let pattern_str = abs_pattern.to_string_lossy().into_owned();
        for entry in glob(&pattern_str).map_err(|e| format!("globパターンが無効です: {e}"))?
        {
            match entry {
                Ok(path) => {
                    if path.is_file() && !matches_exclude(&path, project_root, &excludes) {
                        files.insert(path);
                    }
                }
                Err(err) => {
                    return Err(format!("ターゲットファイルの取得に失敗: {err}"));
                }
            }
        }
    }
    Ok(files)
}

fn apply_regex(text: &str, params: &Value) -> Result<String, String> {
    let pattern = params
        .get("pattern")
        .and_then(|v| v.as_str())
        .ok_or("regex_replace: pattern が指定されていません")?;
    let replacement = params
        .get("replacement")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let flags = params.get("flags").and_then(|v| v.as_str()).unwrap_or("g");

    let mut builder = RegexBuilder::new(pattern);
    builder.multi_line(flags.contains('m'));
    builder.case_insensitive(flags.contains('i'));
    builder.dot_matches_new_line(flags.contains('s'));

    let regex = builder
        .build()
        .map_err(|e| format!("regex_replace: 正規表現が不正です: {e}"))?;
    Ok(regex.replace_all(text, replacement).to_string())
}

fn apply_step(input: &str, step: &PipelineYamlStep) -> Result<String, String> {
    match step.r#type.as_str() {
        "regex_replace" => apply_regex(input, &step.params),
        _ => Ok(input.to_string()), // 他のステップは将来的に実装
    }
}

async fn write_processed_file(
    project_root: &Path,
    relative: &Path,
    content: &str,
    dir_name: &str,
) -> Result<PathBuf, String> {
    let dir = project_root.join(dir_name).join(relative);
    ensure_dir(&dir)?;
    fs::write(&dir, content)
        .await
        .map_err(|e| format!("ファイルの書き込みに失敗: {e}"))?;
    Ok(dir)
}

async fn process_file(
    path: &Path,
    project_root: &Path,
    steps: &[PipelineYamlStep],
    dry_run: bool,
    output: &OutputSettings,
) -> Result<OutputEntry, String> {
    let content = fs::read_to_string(path)
        .await
        .map_err(|e| format!("ファイル読み込みに失敗: {e}"))?;
    let mut text = content.clone();

    for step in steps {
        text = apply_step(&text, step)?;
    }

    let relative = path.strip_prefix(project_root).unwrap_or(path);
    if dry_run || output.keep_intermediate.unwrap_or(true) {
        write_processed_file(project_root, relative, &text, "processed").await?;
    }

    if !dry_run {
        if let Some(output_path) = output.path.as_ref() {
            let mut dest = project_root.join(output_path);
            if dest.is_dir() {
                dest = dest.join(relative);
            }
            ensure_dir(&dest)?;
            fs::write(&dest, &text)
                .await
                .map_err(|e| format!("出力ファイルの書き込みに失敗: {e}"))?;
        } else {
            write_processed_file(project_root, relative, &text, "output").await?;
        }
    }

    Ok(OutputEntry {
        path: relative.to_string_lossy().to_string(),
        status: "ok".to_string(),
        message: None,
    })
}

fn save_report(project_root: &Path, report: &RunnerReport) -> Result<PathBuf, String> {
    let logs_dir = project_root.join("logs");
    std::fs::create_dir_all(&logs_dir).map_err(|e| format!("logsディレクトリの作成に失敗: {e}"))?;
    let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let path = logs_dir.join(format!("report_{timestamp}.json"));
    let json = serde_json::to_string_pretty(report)
        .map_err(|e| format!("レポートのシリアライズに失敗: {e}"))?;
    std::fs::write(&path, json).map_err(|e| format!("レポートの書き込みに失敗: {e}"))?;
    Ok(path)
}

#[tauri::command]
pub async fn run_project_pipeline(
    project_root: String,
    yaml_path: Option<String>,
    dry_run: bool,
) -> Result<RunnerReport, String> {
    let root = PathBuf::from(&project_root);
    if !root.exists() {
        return Err("project_root が存在しません".to_string());
    }
    let yaml = resolve_yaml_path(&project_root, yaml_path);
    if !yaml.exists() {
        return Err(format!(
            "パイプライン定義が見つかりません: {}",
            yaml.display()
        ));
    }

    let def = read_pipeline_yaml(&yaml)?;
    let steps = def.pipeline.clone();
    let targets = collect_target_files(&root, &def.targets)?;

    let output_settings = def.output.clone().unwrap_or(OutputSettings {
        format: Some("markdown".into()),
        path: Some("./output".into()),
        keep_intermediate: Some(true),
    });

    let mut report = RunnerReport::new();
    report.steps_total = steps.len();
    report.files_total = targets.len();

    for file in targets {
        match process_file(&file, &root, &steps, dry_run, &output_settings).await {
            Ok(entry) => {
                report.success += 1;
                report.outputs.push(entry);
            }
            Err(err) => {
                report.failed += 1;
                let relative = file
                    .strip_prefix(&root)
                    .unwrap_or(&file)
                    .to_string_lossy()
                    .to_string();
                report.outputs.push(OutputEntry {
                    path: relative,
                    status: "error".to_string(),
                    message: Some(err),
                });
            }
        }
    }

    report.finish();
    let log_path = save_report(&root, &report)?;
    report.logs_path = log_path.to_string_lossy().to_string();

    Ok(report)
}
