use crate::types::MarkdownSection;
use std::fs;

pub struct MarkdownIndexer {
  max_tokens: u32,
  chunk_overlap: u32,
}

impl MarkdownIndexer {
  pub fn new(max_tokens: u32, chunk_overlap: u32) -> Self {
    Self {
      max_tokens,
      chunk_overlap,
    }
  }

  pub fn index_file(&self, file_path: &str) -> anyhow::Result<Vec<MarkdownSection>> {
    let content = fs::read_to_string(file_path)?;
    let mut sections = Vec::new();
    let mut heading_stack: Vec<(u32, String)> = Vec::new();
    let mut current_section_start = 1;
    let mut current_section_lines: Vec<String> = Vec::new();
    let mut current_section_type = "paragraph".to_string();
    let mut current_heading_level: Option<u32> = None;
    let mut current_heading_title: Option<String> = None;
    let mut in_code_block = false;
    let mut code_block_language: Option<String> = None;

    let flush_current_section = |sections: &mut Vec<MarkdownSection>,
                                 current_section_lines: &mut Vec<String>,
                                 current_section_start: &mut u32,
                                 current_section_type: &str,
                                 current_heading_level: Option<u32>,
                                 current_heading_title: Option<String>,
                                 file_path: &str,
                                 max_tokens: u32,
                                 chunk_overlap: u32,
                                 heading_stack: &Vec<(u32, String)>|
     -> Vec<(u32, String)> {
      if current_section_lines.is_empty() {
        return vec![];
      }

      let section_content = current_section_lines.join("\n");
      let token_count = Self::estimate_tokens_static(&section_content);
      let parent_id = heading_stack.last().map(|(_, id)| id.clone());

      if token_count <= max_tokens {
        sections.push(MarkdownSection {
          id: format!("{}_section_{}", file_path, sections.len()),
          file_path: file_path.to_string(),
          section_type: current_section_type.to_string(),
          level: current_heading_level,
          title: current_heading_title.clone(),
          content: section_content.clone(),
          start_line: *current_section_start,
          end_line: *current_section_start + current_section_lines.len() as u32 - 1,
          language: None,
          parent_id,
          token_count,
        });
        current_section_lines.clear();
        return vec![];
      }

      let mut chunks: Vec<(String, u32, u32, u32)> = Vec::new();
      let mut chunk_lines: Vec<String> = Vec::new();
      let mut chunk_start_line = *current_section_start;
      let mut chunk_token_count = 0u32;

      for (idx, line) in current_section_lines.iter().enumerate() {
        let line_token_count = Self::estimate_tokens_static(line);
        chunk_token_count += line_token_count;
        chunk_lines.push(line.clone());

        if chunk_token_count >= max_tokens {
          let chunk_content = chunk_lines.join("\n");
          chunks.push((
            chunk_content.clone(),
            chunk_start_line,
            *current_section_start + idx as u32,
            chunk_token_count,
          ));

          let overlap_count = (chunk_overlap as usize / 20).max(1);
          let keep_from = chunk_lines.len().saturating_sub(overlap_count);
          chunk_lines = chunk_lines[keep_from..].to_vec();
          chunk_start_line = *current_section_start + idx as u32 - chunk_lines.len() as u32 + 1;
          chunk_token_count = Self::estimate_tokens_static(&chunk_lines.join("\n"));
        }
      }

      if !chunk_lines.is_empty() {
        let chunk_content = chunk_lines.join("\n");
        chunks.push((
          chunk_content.clone(),
          chunk_start_line,
          *current_section_start + current_section_lines.len() as u32 - 1,
          Self::estimate_tokens_static(&chunk_content),
        ));
      }

      let chunk_id_prefix = format!("{}_section_{}", file_path, sections.len());
      let total_chunks = chunks.len();
      for (chunk_idx, (chunk_content, start_line, end_line, token_count)) in
        chunks.into_iter().enumerate()
      {
        let chunk_id = if total_chunks == 1 {
          chunk_id_prefix.clone()
        } else {
          format!("{}_chunk_{}", chunk_id_prefix, chunk_idx)
        };

        sections.push(MarkdownSection {
          id: chunk_id,
          file_path: file_path.to_string(),
          section_type: current_section_type.to_string(),
          level: current_heading_level,
          title: if chunk_idx == 0 {
            current_heading_title.clone()
          } else {
            None
          },
          content: chunk_content,
          start_line,
          end_line,
          language: None,
          parent_id: parent_id.clone(),
          token_count,
        });
      }

      current_section_lines.clear();
      vec![]
    };

    for (i, line) in content.lines().enumerate() {
      let line_number = (i + 1) as u32;

      if line.starts_with("```") {
        if in_code_block {
          let section_content = current_section_lines.join("\n");
          let token_count = Self::estimate_tokens_static(&section_content);
          let parent_id = heading_stack.last().map(|(_, id)| id.clone());

          sections.push(MarkdownSection {
            id: format!("{}_section_{}", file_path, sections.len()),
            file_path: file_path.to_string(),
            section_type: "code-block".to_string(),
            level: None,
            title: None,
            content: section_content,
            start_line: current_section_start,
            end_line: line_number,
            language: code_block_language.clone(),
            parent_id,
            token_count,
          });

          current_section_lines.clear();
          in_code_block = false;
          code_block_language = None;
          current_section_type = "paragraph".to_string();
        } else {
          flush_current_section(
            &mut sections,
            &mut current_section_lines,
            &mut current_section_start,
            &current_section_type,
            current_heading_level,
            current_heading_title.clone(),
            file_path,
            self.max_tokens,
            self.chunk_overlap,
            &heading_stack,
          );

          in_code_block = true;
          code_block_language = line.strip_prefix("```").map(|s| s.to_string());
          current_section_start = line_number;
          current_section_type = "code-block".to_string();
        }
        continue;
      }

      if in_code_block {
        current_section_lines.push(line.to_string());
        continue;
      }

      if line.starts_with('#') {
        flush_current_section(
          &mut sections,
          &mut current_section_lines,
          &mut current_section_start,
          &current_section_type,
          current_heading_level,
          current_heading_title.clone(),
          file_path,
          self.max_tokens,
          self.chunk_overlap,
          &heading_stack,
        );

        let parts: Vec<&str> = line.splitn(2, ' ').collect();
        if parts.len() == 2 && parts[0].chars().all(|c| c == '#') {
          let level = parts[0].len() as u32;
          let text = parts[1].trim().to_string();
          let id = format!("{}_h{}", file_path, i);

          while let Some((last_level, _)) = heading_stack.last() {
            if *last_level >= level {
              heading_stack.pop();
            } else {
              break;
            }
          }

          let parent_id = heading_stack.last().map(|(_, id)| id.clone());
          let token_count = Self::estimate_tokens_static(&text);

          sections.push(MarkdownSection {
            id: id.clone(),
            file_path: file_path.to_string(),
            section_type: "heading".to_string(),
            level: Some(level),
            title: Some(text.clone()),
            content: text.clone(),
            start_line: line_number,
            end_line: line_number,
            language: None,
            parent_id,
            token_count,
          });

          heading_stack.push((level, id));

          current_heading_level = Some(level);
          current_heading_title = Some(text);
          current_section_start = line_number + 1;
          current_section_type = "paragraph".to_string();
        }
        continue;
      }

      if line.starts_with("- ") || line.starts_with("* ") || line.starts_with("+ ") {
        if current_section_type != "list" && !current_section_lines.is_empty() {
          flush_current_section(
            &mut sections,
            &mut current_section_lines,
            &mut current_section_start,
            &current_section_type,
            current_heading_level,
            current_heading_title.clone(),
            file_path,
            self.max_tokens,
            self.chunk_overlap,
            &heading_stack,
          );
        }

        current_section_type = "list".to_string();
        if current_section_lines.is_empty() {
          current_section_start = line_number;
        }
        current_section_lines.push(line.to_string());
        continue;
      }

      if line.starts_with("> ") {
        if current_section_type != "blockquote" && !current_section_lines.is_empty() {
          flush_current_section(
            &mut sections,
            &mut current_section_lines,
            &mut current_section_start,
            &current_section_type,
            current_heading_level,
            current_heading_title.clone(),
            file_path,
            self.max_tokens,
            self.chunk_overlap,
            &heading_stack,
          );
        }
        current_section_type = "blockquote".to_string();
        if current_section_lines.is_empty() {
          current_section_start = line_number;
        }
        current_section_lines.push(line.strip_prefix("> ").unwrap_or(line).to_string());
        continue;
      }

      if current_section_type != "paragraph" && !current_section_lines.is_empty() {
        flush_current_section(
          &mut sections,
          &mut current_section_lines,
          &mut current_section_start,
          &current_section_type,
          current_heading_level,
          current_heading_title.clone(),
          file_path,
          self.max_tokens,
          self.chunk_overlap,
          &heading_stack,
        );
      }

      current_section_type = "paragraph".to_string();
      if current_section_lines.is_empty() {
        current_section_start = line_number;
      }
      current_section_lines.push(line.to_string());
    }

    if !current_section_lines.is_empty() {
      flush_current_section(
        &mut sections,
        &mut current_section_lines,
        &mut current_section_start,
        &current_section_type,
        current_heading_level,
        current_heading_title,
        file_path,
        self.max_tokens,
        self.chunk_overlap,
        &heading_stack,
      );
    }

    Ok(sections)
  }

  fn estimate_tokens_static(text: &str) -> u32 {
    let chinese_chars = text
      .chars()
      .filter(|c| ('\u{4e00}'..='\u{9fa5}').contains(c))
      .count();
    let other_chars = text.chars().count() - chinese_chars;
    (chinese_chars as f64 / 1.5 + other_chars as f64 / 4.0).ceil() as u32
  }
}
