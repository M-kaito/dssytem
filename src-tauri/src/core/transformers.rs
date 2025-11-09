/**
 * 機能: テキスト変換処理（トランスフォーマー）
 * 理由: 各変換処理を独立したモジュールとして実装
 * 設計思想:
 *   - 各変換処理は単一責任の原則に従う
 *   - Result型による安全なエラーハンドリング
 *   - ステートレスな設計（副作用なし）
 */
use crate::core::types::{CaseMode, TransformStep, TrimMode};
use crate::utils::TextTransformError;
use regex::{Regex, RegexBuilder};

/**
 * 変換ステップを実行
 * 理由: TransformStepを受け取り、対応する変換処理を実行
 *
 * # Arguments
 * * `text` - 入力テキスト
 * * `step` - 変換ステップ
 *
 * # Returns
 * * `Result<String, TextTransformError>` - 変換後のテキストまたはエラー
 */
pub fn apply_transform(text: String, step: &TransformStep) -> Result<String, TextTransformError> {
    match step {
        TransformStep::RegexReplace {
            pattern,
            replacement,
            case_insensitive,
            multiline,
        } => regex_replace(&text, pattern, replacement, *case_insensitive, *multiline),

        TransformStep::CaseConvert { mode } => Ok(case_convert(&text, mode)),

        TransformStep::LineFilter {
            pattern,
            keep_matching,
            use_regex,
        } => line_filter(&text, pattern, *keep_matching, *use_regex),

        TransformStep::AddLineNumbers { start_from, format } => {
            Ok(add_line_numbers(&text, *start_from, format))
        }

        TransformStep::Trim { mode } => Ok(trim_text(&text, mode)),

        TransformStep::Join { separator: _ } => Ok(text), // Join は複数テキスト用のため、単一テキストではそのまま返す

        TransformStep::RemoveEmptyLines => Ok(remove_empty_lines(&text)),

        TransformStep::SortLines {
            descending,
            case_sensitive,
        } => Ok(sort_lines(&text, *descending, *case_sensitive)),

        TransformStep::RemoveDuplicateLines { case_sensitive } => {
            Ok(remove_duplicate_lines(&text, *case_sensitive))
        }

        TransformStep::AddPrefix {
            prefix,
            skip_empty_lines,
        } => Ok(add_prefix(&text, prefix, *skip_empty_lines)),

        TransformStep::AddSuffix {
            suffix,
            skip_empty_lines,
        } => Ok(add_suffix(&text, suffix, *skip_empty_lines)),
    }
}

/**
 * 正規表現置換
 * 理由: パターンマッチングによる柔軟なテキスト置換
 */
fn regex_replace(
    text: &str,
    pattern: &str,
    replacement: &str,
    case_insensitive: bool,
    multiline: bool,
) -> Result<String, TextTransformError> {
    let regex = RegexBuilder::new(pattern)
        .case_insensitive(case_insensitive)
        .multi_line(multiline)
        .build()
        .map_err(|e| TextTransformError::InvalidRegexPattern(format!("{}: {}", pattern, e)))?;

    Ok(regex.replace_all(text, replacement).to_string())
}

/**
 * 大文字小文字変換
 * 理由: テキストの書式統一
 */
fn case_convert(text: &str, mode: &CaseMode) -> String {
    match mode {
        CaseMode::Upper => text.to_uppercase(),
        CaseMode::Lower => text.to_lowercase(),
        CaseMode::Title => {
            // タイトルケース: 各単語の先頭を大文字
            text.split_whitespace()
                .map(|word| {
                    let mut chars = word.chars();
                    match chars.next() {
                        None => String::new(),
                        Some(first) => {
                            first.to_uppercase().collect::<String>()
                                + &chars.as_str().to_lowercase()
                        }
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        }
        CaseMode::Sentence => {
            // センテンスケース: 各文の先頭を大文字
            let mut result = String::new();
            let mut capitalize_next = true;

            for ch in text.chars() {
                if capitalize_next && ch.is_alphabetic() {
                    result.push_str(&ch.to_uppercase().to_string());
                    capitalize_next = false;
                } else {
                    result.push(ch);
                }

                if ch == '.' || ch == '!' || ch == '?' {
                    capitalize_next = true;
                }
            }

            result
        }
    }
}

/**
 * 行フィルタリング
 * 理由: 条件に合う行のみを抽出または削除
 */
fn line_filter(
    text: &str,
    pattern: &str,
    keep_matching: bool,
    use_regex: bool,
) -> Result<String, TextTransformError> {
    let lines: Vec<&str> = text.lines().collect();

    let filtered: Vec<&str> = if use_regex {
        let regex = Regex::new(pattern)
            .map_err(|e| TextTransformError::InvalidRegexPattern(format!("{}: {}", pattern, e)))?;

        lines
            .into_iter()
            .filter(|line| {
                let matches = regex.is_match(line);
                if keep_matching {
                    matches
                } else {
                    !matches
                }
            })
            .collect()
    } else {
        lines
            .into_iter()
            .filter(|line| {
                let contains = line.contains(pattern);
                if keep_matching {
                    contains
                } else {
                    !contains
                }
            })
            .collect()
    };

    Ok(filtered.join("\n"))
}

/**
 * 行番号追加
 * 理由: デバッグや参照用に行番号を付与
 */
fn add_line_numbers(text: &str, start_from: usize, format: &str) -> String {
    text.lines()
        .enumerate()
        .map(|(i, line)| {
            let line_num = i + start_from;
            format.replace("{}", &line_num.to_string()) + line
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/**
 * トリム（空白削除）
 * 理由: 不要な空白を削除してテキストを整形
 */
fn trim_text(text: &str, mode: &TrimMode) -> String {
    match mode {
        TrimMode::Both => text.trim().to_string(),
        TrimMode::Start => text.trim_start().to_string(),
        TrimMode::End => text.trim_end().to_string(),
        TrimMode::Lines => text
            .lines()
            .map(|line| line.trim())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/**
 * 空行削除
 * 理由: 不要な空行を削除してテキストを圧縮
 */
fn remove_empty_lines(text: &str) -> String {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/**
 * 行の並び替え
 * 理由: テキストの整列
 */
fn sort_lines(text: &str, descending: bool, case_sensitive: bool) -> String {
    let mut lines: Vec<String> = text.lines().map(|s| s.to_string()).collect();

    if case_sensitive {
        lines.sort();
    } else {
        lines.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    }

    if descending {
        lines.reverse();
    }

    lines.join("\n")
}

/**
 * 重複行削除
 * 理由: 重複したテキストを除去
 */
fn remove_duplicate_lines(text: &str, case_sensitive: bool) -> String {
    let mut seen = std::collections::HashSet::new();
    let mut result = Vec::new();

    for line in text.lines() {
        let key = if case_sensitive {
            line.to_string()
        } else {
            line.to_lowercase()
        };

        if seen.insert(key) {
            result.push(line);
        }
    }

    result.join("\n")
}

/**
 * プレフィックス追加
 * 理由: 各行の先頭に文字列を追加
 */
fn add_prefix(text: &str, prefix: &str, skip_empty_lines: bool) -> String {
    text.lines()
        .map(|line| {
            if skip_empty_lines && line.trim().is_empty() {
                line.to_string()
            } else {
                format!("{}{}", prefix, line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/**
 * サフィックス追加
 * 理由: 各行の末尾に文字列を追加
 */
fn add_suffix(text: &str, suffix: &str, skip_empty_lines: bool) -> String {
    text.lines()
        .map(|line| {
            if skip_empty_lines && line.trim().is_empty() {
                line.to_string()
            } else {
                format!("{}{}", line, suffix)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_regex_replace() {
        let result = regex_replace("hello123world456", r"\d+", "X", false, false).unwrap();
        assert_eq!(result, "helloXworldX");
    }

    #[test]
    fn test_case_convert_upper() {
        let result = case_convert("hello world", &CaseMode::Upper);
        assert_eq!(result, "HELLO WORLD");
    }

    #[test]
    fn test_case_convert_title() {
        let result = case_convert("hello world", &CaseMode::Title);
        assert_eq!(result, "Hello World");
    }

    #[test]
    fn test_remove_empty_lines() {
        let input = "line1\n\nline2\n  \nline3";
        let result = remove_empty_lines(input);
        assert_eq!(result, "line1\nline2\nline3");
    }

    #[test]
    fn test_sort_lines() {
        let input = "zebra\napple\nbanana";
        let result = sort_lines(input, false, true);
        assert_eq!(result, "apple\nbanana\nzebra");
    }

    #[test]
    fn test_remove_duplicate_lines() {
        let input = "apple\nbanana\napple\ncherry\nbanana";
        let result = remove_duplicate_lines(input, true);
        assert_eq!(result, "apple\nbanana\ncherry");
    }

    #[test]
    fn test_add_prefix() {
        let input = "line1\nline2";
        let result = add_prefix(input, "> ", false);
        assert_eq!(result, "> line1\n> line2");
    }

    #[test]
    fn test_line_filter() {
        let input = "apple\nbanana\ncherry";
        let result = line_filter(input, "a", true, false).unwrap();
        assert_eq!(result, "apple\nbanana");
    }
}
