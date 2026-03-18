use crate::types::CodeBlock;

pub struct CodeChunker {
  max_tokens: u32,
  chunk_overlap: u32,
}

impl CodeChunker {
  pub fn new(max_tokens: u32, chunk_overlap: u32) -> Self {
    Self {
      max_tokens,
      chunk_overlap,
    }
  }

  pub fn chunk_code(&self, file_path: &str, language: &str, content: &str) -> Vec<CodeBlock> {
    let lines: Vec<&str> = content.lines().collect();
    let mut blocks = Vec::new();
    let mut current_chunk_lines = Vec::new();
    let mut current_start_line = 1;
    let mut chunk_index = 0;

    for (i, line) in lines.iter().enumerate() {
      let line_number = (i + 1) as u32;
      current_chunk_lines.push(*line);

      let current_content = current_chunk_lines.join("\n");
      let token_count = self.estimate_tokens(&current_content);

      if token_count >= self.max_tokens {
        blocks.push(CodeBlock {
          id: format!("{}_chunk_{}", file_path, chunk_index),
          file_path: file_path.to_string(),
          language: language.to_string(),
          content: current_content,
          start_line: current_start_line,
          end_line: line_number,
          symbol_id: None,
          chunk_index,
        });

        let overlap_count = (self.chunk_overlap as usize / 50).max(1);
        let keep_from = current_chunk_lines.len().saturating_sub(overlap_count);
        current_chunk_lines = current_chunk_lines[keep_from..].to_vec();
        current_start_line = line_number - current_chunk_lines.len() as u32 + 1;
        chunk_index += 1;
      }
    }

    if !current_chunk_lines.is_empty() {
      blocks.push(CodeBlock {
        id: format!("{}_chunk_{}", file_path, chunk_index),
        file_path: file_path.to_string(),
        language: language.to_string(),
        content: current_chunk_lines.join("\n"),
        start_line: current_start_line,
        end_line: lines.len() as u32,
        symbol_id: None,
        chunk_index,
      });
    }

    blocks
  }

  pub fn chunk_text(&self, text: &str) -> Vec<(String, u32, u32, u32)> {
    let mut chunks = Vec::new();
    let mut current_start = 0;
    let mut current_end = 0;

    while current_end < text.len() {
      let remaining = &text[current_start..];
      let target_end = current_start + (self.max_tokens as usize * 4);

      if target_end >= text.len() {
        let content = text[current_start..].to_string();
        let token_count = self.estimate_tokens(&content);
        chunks.push((
          content,
          current_start as u32,
          text.len() as u32,
          token_count,
        ));
        break;
      }

      let end_pos = remaining
        .char_indices()
        .take_while(|(i, _)| *i < target_end - current_start)
        .last()
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(remaining.len());

      let search_text = &remaining[..end_pos];
      let split_pos = search_text
        .rfind(['\n', '.', '!', '?'])
        .map(|p| p + 1)
        .unwrap_or(end_pos);

      let actual_end = current_start + split_pos;
      let content = text[current_start..actual_end].to_string();
      let token_count = self.estimate_tokens(&content);

      chunks.push((
        content,
        current_start as u32,
        actual_end as u32,
        token_count,
      ));

      let overlap_start = if actual_end > self.chunk_overlap as usize * 4 {
        actual_end - (self.chunk_overlap as usize * 4)
      } else {
        actual_end
      };
      current_start = overlap_start;
      current_end = actual_end;
    }

    chunks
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
