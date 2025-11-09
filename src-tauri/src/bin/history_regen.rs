use std::{
    env, fs,
    path::{Path, PathBuf},
};

use chrono::Utc;
use d_creates_system_lib::{
    generate_pipeline_yaml, record_step, run_project_pipeline, PipelineArtifactRef,
    PipelineStepMeta, RecordedStep, StepInputMeta,
};
use serde_json::json;

const SAMPLE_CONTENT: &str = r#"### Chapter 1
This is the first chapter.

### Chapter 2
This is the second chapter.
"#;

fn resolve_project_root() -> Result<PathBuf, Box<dyn std::error::Error>> {
    if let Some(arg) = env::args().nth(1) {
        let base = env::current_dir()?;
        return Ok(base.join(arg));
    }
    if let Ok(from_env) = env::var("PIPELINE_PROJECT_ROOT") {
        return Ok(PathBuf::from(from_env));
    }
    Ok(env::current_dir()?)
}

fn cleanup_paths(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    for entry in ["history", "logs"] {
        let dir = root.join(entry);
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
    }
    let project_yaml = root.join("project.yaml");
    if project_yaml.exists() {
        fs::remove_file(project_yaml)?;
    }
    Ok(())
}

fn ensure_input_file(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let input_dir = root.join("input");
    fs::create_dir_all(&input_dir)?;
    let sample_file = input_dir.join("sample.txt");
    fs::write(sample_file, SAMPLE_CONTENT)?;
    Ok(())
}

fn build_artifact(step_name: &str, slot: &str, label: &str, pattern: &str) -> PipelineArtifactRef {
    PipelineArtifactRef {
        id: format!("{}.{}", step_name, slot),
        slot: slot.to_string(),
        label: Some(label.to_string()),
        pattern: Some(pattern.to_string()),
        description: Some("デモ用アーティファクト".to_string()),
    }
}

fn build_steps() -> Vec<RecordedStep> {
    let mut ts = Utc::now().timestamp_millis();
    let step_a_name = "split_chapter_v1";
    let step_a = RecordedStep {
        ts,
        r#type: "regex_replace".to_string(),
        params: json!({
            "pattern": "^###\\s+(.*)$",
            "replacement": "## $1",
            "flags": "m"
        }),
        name: Some(step_a_name.to_string()),
        tags: Some(vec!["split".to_string(), "regex".to_string()]),
        inputs: None,
        outputs: Some(vec![build_artifact(
            step_a_name,
            "fragments",
            "Fragments",
            "chapter_{index:03}.txt",
        )]),
        meta: Some(PipelineStepMeta {
            input: Some(StepInputMeta {
                mode: Some("filesystem".to_string()),
                source_id: None,
                path: Some("input/sample.txt".to_string()),
            }),
            notes: Some("冒頭見出しを抽出して章ごとに分割".to_string()),
        }),
    };

    ts += 1;
    let step_b_name = "uppercase_summary";
    let step_b = RecordedStep {
        ts,
        r#type: "case_convert".to_string(),
        params: json!({
            "mode": "upper"
        }),
        name: Some(step_b_name.to_string()),
        tags: Some(vec!["format".to_string(), "uppercase".to_string()]),
        inputs: Some(vec!["split_chapter_v1.fragments".to_string()]),
        outputs: Some(vec![build_artifact(
            step_b_name,
            "merged",
            "Merged",
            "chapter_uppercase.txt",
        )]),
        meta: Some(PipelineStepMeta {
            input: Some(StepInputMeta {
                mode: Some("artifact".to_string()),
                source_id: Some("split_chapter_v1.fragments".to_string()),
                path: None,
            }),
            notes: Some("分割済みチャプターを大文字化".to_string()),
        }),
    };

    vec![step_a, step_b]
}

async fn regenerate() -> Result<(), Box<dyn std::error::Error>> {
    let project_root = resolve_project_root()?;
    cleanup_paths(&project_root)?;
    ensure_input_file(&project_root)?;

    let steps = build_steps();
    let root_str = project_root.to_string_lossy().to_string();
    let editor_file = "input/sample.txt".to_string();

    for step in steps {
        record_step(root_str.clone(), editor_file.clone(), step).await?;
    }

    let yaml = generate_pipeline_yaml(root_str.clone(), None, None).await?;
    println!("生成した project.yaml:\n{yaml}");

    let report = run_project_pipeline(root_str.clone(), None, false).await?;
    println!(
        "Runner 実行結果: files={} success={} failed={} logs={}",
        report.files_total, report.success, report.failed, report.logs_path
    );

    Ok(())
}

fn main() {
    if let Err(err) = tauri::async_runtime::block_on(regenerate()) {
        eprintln!("Failed to regenerate history/project yaml: {err}");
        std::process::exit(1);
    }
}
