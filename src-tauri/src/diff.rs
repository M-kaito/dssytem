use similar::TextDiff;

#[tauri::command]
pub fn diff_output(
    before: String,
    after: String,
    _context: Option<usize>,
) -> Result<String, String> {
    let diff = TextDiff::from_lines(&before, &after);
    Ok(diff.unified_diff().header("before", "after").to_string())
}
