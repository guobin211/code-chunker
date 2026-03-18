use crate::types::TextBlock;
use std::fs;

pub struct TextIndexer {
  max_tokens: u32,
  chunk_overlap: u32,
}

impl TextIndexer {
  pub fn new(max_tokens: u32, chunk_overlap: u32) -> Self {
    Self {
      max_tokens,
      chunk_overlap,
    }
  }

  pub fn index_file(&self, file_path: &str) -> anyhow::Result<Vec<TextBlock>> {
    let content = fs::read_to_string(file_path)?;
    let mut blocks = Vec::new();
    let lines: Vec<&str> = content.lines().collect();
    let mut current_chunk_lines = Vec::new();
    let mut current_start_line = 1;

    for (i, line) in lines.iter().enumerate() {
      let line_number = (i + 1) as u32;
      current_chunk_lines.push(*line);

      let current_content = current_chunk_lines.join("\n");
      let token_count = self.estimate_tokens(&current_content);

      if token_count >= self.max_tokens {
        blocks.push(TextBlock {
          id: format!("{}_text_{}", file_path, blocks.len()),
          file_path: file_path.to_string(),
          content: current_content,
          start_line: current_start_line,
          end_line: line_number,
          token_count,
        });

        let overlap_count = (self.chunk_overlap as usize / 50).max(1);
        let keep_from = current_chunk_lines.len().saturating_sub(overlap_count);
        current_chunk_lines = current_chunk_lines[keep_from..].to_vec();
        current_start_line = line_number - current_chunk_lines.len() as u32 + 1;
      }
    }

    if !current_chunk_lines.is_empty() {
      let content = current_chunk_lines.join("\n");
      blocks.push(TextBlock {
        id: format!("{}_text_{}", file_path, blocks.len()),
        file_path: file_path.to_string(),
        content,
        start_line: current_start_line,
        end_line: lines.len() as u32,
        token_count: self.estimate_tokens(&current_chunk_lines.join("\n")),
      });
    }

    Ok(blocks)
  }

  fn estimate_tokens(&self, text: &str) -> u32 {
    let chinese_chars = text
      .chars()
      .filter(|c| ('\u{4e00}'..='\u{9fa5}').contains(c))
      .count();
    let other_chars = text.chars().count() - chinese_chars;
    (chinese_chars as f64 / 1.5 + other_chars as f64 / 4.0).ceil() as u32
  }
}
