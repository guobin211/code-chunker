use std::path::Path;

pub enum FileType {
  Code(String),
  Markdown,
  Text,
}

pub fn detect_file_type(file_path: &str) -> FileType {
  let path = Path::new(file_path);
  let extension = path
    .extension()
    .and_then(|ext| ext.to_str())
    .unwrap_or("")
    .to_lowercase();

  match extension.as_str() {
    "js" | "jsx" | "mjs" | "cjs" => FileType::Code("javascript".to_string()),
    "ts" | "tsx" | "mts" | "cts" => FileType::Code("typescript".to_string()),
    "py" | "pyi" | "pyw" => FileType::Code("python".to_string()),
    "go" => FileType::Code("go".to_string()),
    "java" => FileType::Code("java".to_string()),
    "rs" => FileType::Code("rust".to_string()),
    "cpp" | "cc" | "cxx" | "c" | "h" | "hpp" | "hxx" => FileType::Code("cpp".to_string()),
    "sh" | "bash" => FileType::Code("bash".to_string()),
    "json" => FileType::Code("json".to_string()),
    "html" | "htm" => FileType::Code("html".to_string()),
    "css" | "scss" | "sass" | "less" => FileType::Code("css".to_string()),
    "md" | "markdown" => FileType::Markdown,
    _ => FileType::Text,
  }
}
