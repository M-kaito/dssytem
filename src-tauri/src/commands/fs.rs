use crate::utils::file_io::PathUtils;
use chrono::{DateTime, Local};
use serde::Serialize;
use std::cmp::Ordering;
use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};
use tokio::fs as async_fs;

#[derive(Debug, Serialize, PartialEq, Eq, Clone)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    File,
    Dir,
}

#[derive(Debug, Serialize)]
pub struct DirectoryEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    pub kind: EntryKind,
    pub size: Option<u64>,
    pub modified_at: Option<String>,
    pub children: Option<Vec<DirectoryEntry>>,
}

fn detect_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().to_string())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| path.display().to_string())
}

fn to_entry(path: &Path, depth: usize) -> Result<DirectoryEntry, String> {
    let metadata =
        fs::metadata(path).map_err(|e| format!("メタデータの取得に失敗しました: {}", e))?;

    let kind = if metadata.is_dir() {
        EntryKind::Dir
    } else {
        EntryKind::File
    };

    let children = if kind == EntryKind::Dir {
        if depth == 0 {
            None
        } else {
            let mut nodes = collect_children(path, depth - 1)?;
            sort_entries(&mut nodes);
            Some(nodes)
        }
    } else {
        None
    };

    let modified_at = metadata.modified().ok().map(|time| {
        DateTime::<Local>::from(time)
            .naive_local()
            .format("%Y-%m-%d %H:%M:%S")
            .to_string()
    });

    Ok(DirectoryEntry {
        id: path.display().to_string(),
        name: detect_name(path),
        path: path.display().to_string(),
        kind,
        size: if metadata.is_file() {
            Some(metadata.len())
        } else {
            None
        },
        modified_at,
        children,
    })
}

fn collect_children(path: &Path, depth: usize) -> Result<Vec<DirectoryEntry>, String> {
    let mut nodes = Vec::new();
    for entry in
        fs::read_dir(path).map_err(|e| format!("ディレクトリの読み込みに失敗しました: {}", e))?
    {
        let entry = entry.map_err(|e| e.to_string())?;
        let child = to_entry(&entry.path(), depth)?;
        nodes.push(child);
    }
    Ok(nodes)
}

fn sort_entries(entries: &mut Vec<DirectoryEntry>) {
    entries.sort_by(|a, b| match (a.kind.clone(), b.kind.clone()) {
        (EntryKind::Dir, EntryKind::File) => Ordering::Less,
        (EntryKind::File, EntryKind::Dir) => Ordering::Greater,
        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    });
}

#[tauri::command]
pub async fn read_directory_tree(
    path: String,
    depth: Option<usize>,
) -> Result<DirectoryEntry, String> {
    let abs_path = PathUtils::validate_file_path(&path).map_err(|e| e.to_frontend_message())?;

    if !abs_path.exists() {
        return Err(format!(
            "ディレクトリが存在しません: {}",
            abs_path.display()
        ));
    }
    if !abs_path.is_dir() {
        return Err(format!(
            "ディレクトリではありません: {}",
            abs_path.display()
        ));
    }

    let max_depth = depth.unwrap_or(2);
    tokio::task::spawn_blocking(move || to_entry(&abs_path, max_depth))
        .await
        .map_err(|e| format!("ディレクトリ走査エラー: {}", e))?
}

#[tauri::command]
pub async fn read_directory_children(path: String) -> Result<Vec<DirectoryEntry>, String> {
    let abs_path = PathUtils::validate_file_path(&path).map_err(|e| e.to_frontend_message())?;

    if !abs_path.exists() || !abs_path.is_dir() {
        return Err(format!(
            "ディレクトリではありません: {}",
            abs_path.display()
        ));
    }

    tokio::task::spawn_blocking(move || -> Result<Vec<DirectoryEntry>, String> {
        let mut nodes = collect_children(&abs_path, 0)?;
        sort_entries(&mut nodes);
        Ok(nodes)
    })
    .await
    .map_err(|e| format!("子ディレクトリ読み込みエラー: {}", e))?
}

#[tauri::command]
pub async fn create_file_entry(path: String) -> Result<(), String> {
    let abs_path = PathUtils::validate_file_path(&path).map_err(|e| e.to_frontend_message())?;

    if abs_path.exists() {
        return Err(format!("既に存在しています: {}", abs_path.display()));
    }

    if let Some(parent) = abs_path.parent() {
        async_fs::create_dir_all(parent)
            .await
            .map_err(|e| format!("ディレクトリ作成に失敗しました: {}", e))?;
    }

    async_fs::File::create(&abs_path)
        .await
        .map_err(|e| format!("ファイル作成に失敗しました: {}", e))?;

    Ok(())
}

#[tauri::command]
pub async fn create_directory_entry(path: String) -> Result<(), String> {
    let abs_path = PathUtils::validate_file_path(&path).map_err(|e| e.to_frontend_message())?;
    async_fs::create_dir_all(&abs_path)
        .await
        .map_err(|e| format!("ディレクトリ作成に失敗しました: {}", e))?;
    Ok(())
}

#[tauri::command]
pub async fn delete_entry(path: String) -> Result<(), String> {
    let abs_path = PathUtils::validate_file_path(&path).map_err(|e| e.to_frontend_message())?;

    if abs_path.is_dir() {
        async_fs::remove_dir_all(&abs_path)
            .await
            .map_err(|e| format!("ディレクトリ削除に失敗しました: {}", e))?;
    } else if abs_path.is_file() {
        async_fs::remove_file(&abs_path)
            .await
            .map_err(|e| format!("ファイル削除に失敗しました: {}", e))?;
    } else {
        return Err(format!("対象が存在しません: {}", abs_path.display()));
    }

    Ok(())
}

#[tauri::command]
pub async fn rename_entry(source_path: String, target_path: String) -> Result<(), String> {
    let src = PathUtils::validate_file_path(&source_path).map_err(|e| e.to_frontend_message())?;
    let dst = PathUtils::validate_file_path(&target_path).map_err(|e| e.to_frontend_message())?;

    if let Some(parent) = dst.parent() {
        async_fs::create_dir_all(parent)
            .await
            .map_err(|e| format!("親ディレクトリの作成に失敗しました: {}", e))?;
    }

    async_fs::rename(&src, &dst)
        .await
        .map_err(|e| format!("リネームに失敗しました: {}", e))?;
    Ok(())
}

#[tauri::command]
pub async fn move_entry(source_path: String, target_directory: String) -> Result<(), String> {
    let src = PathUtils::validate_file_path(&source_path).map_err(|e| e.to_frontend_message())?;
    let target_dir =
        PathUtils::validate_file_path(&target_directory).map_err(|e| e.to_frontend_message())?;

    if !target_dir.exists() {
        async_fs::create_dir_all(&target_dir)
            .await
            .map_err(|e| format!("移動先ディレクトリの作成に失敗しました: {}", e))?;
    }

    if !target_dir.is_dir() {
        return Err(format!(
            "移動先がディレクトリではありません: {}",
            target_dir.display()
        ));
    }

    let file_name = src
        .file_name()
        .map(|name| name.to_owned())
        .ok_or_else(|| "ファイル名の解決に失敗しました".to_string())?;
    let destination = PathBuf::from(target_dir).join(file_name);

    async_fs::rename(&src, &destination)
        .await
        .map_err(|e| format!("移動に失敗しました: {}", e))?;

    Ok(())
}

fn sanitize_relative_path(path: &str) -> Result<PathBuf, String> {
    let mut sanitized = PathBuf::new();
    for component in Path::new(path).components() {
        match component {
            Component::Normal(part) => sanitized.push(part),
            Component::CurDir => continue,
            Component::RootDir | Component::Prefix(_) | Component::ParentDir => {
                return Err("取り込み先に絶対パスや .. は使用できません".to_string())
            }
        }
    }
    Ok(sanitized)
}

fn ensure_parent_dir(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("ディレクトリ作成に失敗しました: {e}"))?;
    }
    Ok(())
}

fn unique_destination(base: &Path, name: &OsStr) -> PathBuf {
    let mut candidate = base.join(name);
    if !candidate.exists() {
        return candidate;
    }

    let original = Path::new(name);
    let stem_owned = original
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| name.to_string_lossy().into_owned());
    let extension_owned = original
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string());
    let stem = stem_owned.as_str();
    let extension = extension_owned.as_deref().unwrap_or("");

    let mut counter = 1;
    loop {
        let mut file_name = format!("{stem}_copy{counter}");
        if !extension.is_empty() {
            file_name = format!("{file_name}.{extension}");
        }
        candidate = base.join(&file_name);
        if !candidate.exists() {
            return candidate;
        }
        counter += 1;
    }
}

fn copy_file_with_dirs(src: &Path, dst: &Path) -> Result<(), String> {
    ensure_parent_dir(dst)?;
    fs::copy(src, dst).map_err(|e| format!("ファイルコピーに失敗しました: {e}"))?;
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("ディレクトリ作成に失敗しました: {e}"))?;
    for entry in fs::read_dir(src).map_err(|e| format!("ディレクトリの走査に失敗しました: {e}"))?
    {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target)?;
        } else if path.is_file() {
            copy_file_with_dirs(&path, &target)?;
        }
    }
    Ok(())
}

fn normalize_relative_path(root: &Path, target: &Path) -> String {
    target
        .strip_prefix(root)
        .unwrap_or(target)
        .to_string_lossy()
        .replace('\\', "/")
}

fn default_import_folder_name() -> String {
    Local::now().format("import_%Y%m%d_%H%M%S").to_string()
}

#[tauri::command]
pub async fn import_entries(
    sources: Vec<String>,
    project_root: String,
    target_dir: Option<String>,
) -> Result<Vec<String>, String> {
    if sources.is_empty() {
        return Ok(Vec::new());
    }
    let root = PathBuf::from(&project_root)
        .canonicalize()
        .map_err(|e| format!("プロジェクトルートの解決に失敗しました: {e}"))?;
    let input_root = root.join("input");
    std::fs::create_dir_all(&input_root)
        .map_err(|e| format!("input ディレクトリの作成に失敗しました: {e}"))?;

    let mut destination_folder = if let Some(rel) = target_dir {
        if rel.trim().is_empty() {
            PathBuf::from(default_import_folder_name())
        } else {
            sanitize_relative_path(rel.trim())?
        }
    } else {
        PathBuf::from(default_import_folder_name())
    };
    if destination_folder.as_os_str().is_empty() {
        destination_folder = PathBuf::from(default_import_folder_name());
    }

    let destination_base = input_root.join(&destination_folder);
    std::fs::create_dir_all(&destination_base)
        .map_err(|e| format!("取り込み先ディレクトリの作成に失敗しました: {e}"))?;

    let job = move || -> Result<Vec<String>, String> {
        let mut imported = Vec::new();
        for source in sources {
            let src_path = PathBuf::from(&source);
            if !src_path.exists() {
                return Err(format!("取り込み元が存在しません: {}", source));
            }
            let name = src_path
                .file_name()
                .ok_or_else(|| format!("ファイル名を解決できません: {}", source))?;
            let target_path = unique_destination(&destination_base, name);
            if src_path.is_dir() {
                copy_dir_recursive(&src_path, &target_path)?;
            } else if src_path.is_file() {
                copy_file_with_dirs(&src_path, &target_path)?;
            } else {
                return Err(format!("取り込みに対応していない種別です: {}", source));
            }
            imported.push(normalize_relative_path(&root, &target_path));
        }
        Ok(imported)
    };

    tokio::task::spawn_blocking(job)
        .await
        .map_err(|e| format!("取り込み処理に失敗しました: {e}"))?
}
