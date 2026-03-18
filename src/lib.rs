#![deny(clippy::all)]

pub mod ast;
pub mod chunking;
pub mod detector;
pub mod markdown;
pub mod oxc;
pub mod text;
pub mod types;

use crate::ast::AstIndexer;
use crate::chunking::CodeChunker;
use crate::detector::{FileType, detect_file_type};
use crate::markdown::MarkdownIndexer;
use crate::text::TextIndexer;
use crate::types::{
  ChunkMetadata, ChunkOptions, ChunkResult, CodeBlock, StreamProgress, StreamSummary, TextChunk,
  TextChunkResult, TextOptions,
};
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
use napi_derive::napi;
use rayon::prelude::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;
use walkdir::WalkDir;

#[napi]
pub fn chunk_by_file(file_path: String, options: Option<ChunkOptions>) -> ChunkResult {
  let start = Instant::now();
  let opts = options.unwrap_or_default();
  let max_tokens = opts.max_tokens.unwrap_or(1024);
  let chunk_overlap = opts.chunk_overlap.unwrap_or(200);
  let extract_symbols = opts.extract_symbols.unwrap_or(true);
  let extract_edges = opts.extract_edges.unwrap_or(true);

  let file_type = detect_file_type(&file_path);

  match file_type {
    FileType::Code(lang) => {
      let ast_indexer = AstIndexer::new(max_tokens, chunk_overlap);
      match ast_indexer.index_file(&file_path, &lang) {
        Ok((symbols, edges, code_blocks, _comments_blocks)) => {
          let total_tokens: u32 = code_blocks
            .iter()
            .map(|b| estimate_tokens(&b.content))
            .sum();
          ChunkResult {
            file_type: "code".to_string(),
            file_path: file_path.clone(),
            language: Some(lang),
            chunks: code_blocks,
            symbols: if extract_symbols { Some(symbols) } else { None },
            edges: if extract_edges { Some(edges) } else { None },
            sections: None,
            metadata: ChunkMetadata {
              total_chunks: 0,
              total_tokens,
              processing_time: start.elapsed().as_millis() as u32,
            },
          }
        }
        Err(_) => ChunkResult {
          file_type: "error".to_string(),
          file_path,
          language: Some(lang),
          chunks: Vec::new(),
          symbols: None,
          edges: None,
          sections: None,
          metadata: ChunkMetadata {
            total_chunks: 0,
            total_tokens: 0,
            processing_time: start.elapsed().as_millis() as u32,
          },
        },
      }
    }
    FileType::Markdown => {
      let markdown_indexer = MarkdownIndexer::new(max_tokens, chunk_overlap);
      match markdown_indexer.index_file(&file_path) {
        Ok(sections) => {
          let total_tokens: u32 = sections.iter().map(|s| s.token_count).sum();
          let code_blocks: Vec<CodeBlock> = sections
            .iter()
            .filter(|s| s.section_type == "code-block")
            .enumerate()
            .map(|(i, s)| CodeBlock {
              id: format!("{}_chunk_{}", file_path, i),
              file_path: file_path.clone(),
              language: s.language.clone().unwrap_or_else(|| "text".to_string()),
              content: s.content.clone(),
              start_line: s.start_line,
              end_line: s.end_line,
              symbol_id: None,
              chunk_index: i as u32,
            })
            .collect();
          ChunkResult {
            file_type: "markdown".to_string(),
            file_path: file_path.clone(),
            language: Some("markdown".to_string()),
            chunks: code_blocks,
            symbols: None,
            edges: None,
            sections: Some(sections),
            metadata: ChunkMetadata {
              total_chunks: 0,
              total_tokens,
              processing_time: start.elapsed().as_millis() as u32,
            },
          }
        }
        Err(_) => ChunkResult {
          file_type: "error".to_string(),
          file_path,
          language: Some("markdown".to_string()),
          chunks: Vec::new(),
          symbols: None,
          edges: None,
          sections: None,
          metadata: ChunkMetadata {
            total_chunks: 0,
            total_tokens: 0,
            processing_time: start.elapsed().as_millis() as u32,
          },
        },
      }
    }
    FileType::Text => {
      let text_indexer = TextIndexer::new(max_tokens, chunk_overlap);
      match text_indexer.index_file(&file_path) {
        Ok(blocks) => {
          let total_tokens: u32 = blocks.iter().map(|b| b.token_count).sum();
          let code_blocks: Vec<CodeBlock> = blocks
            .into_iter()
            .enumerate()
            .map(|(i, b)| CodeBlock {
              id: b.id,
              file_path: b.file_path,
              language: "text".to_string(),
              content: b.content,
              start_line: b.start_line,
              end_line: b.end_line,
              symbol_id: None,
              chunk_index: i as u32,
            })
            .collect();
          ChunkResult {
            file_type: "text".to_string(),
            file_path: file_path.clone(),
            language: None,
            chunks: code_blocks,
            symbols: None,
            edges: None,
            sections: None,
            metadata: ChunkMetadata {
              total_chunks: 0,
              total_tokens,
              processing_time: start.elapsed().as_millis() as u32,
            },
          }
        }
        Err(_) => ChunkResult {
          file_type: "error".to_string(),
          file_path,
          language: None,
          chunks: Vec::new(),
          symbols: None,
          edges: None,
          sections: None,
          metadata: ChunkMetadata {
            total_chunks: 0,
            total_tokens: 0,
            processing_time: start.elapsed().as_millis() as u32,
          },
        },
      }
    }
  }
}

#[napi]
pub fn chunk_by_files(file_paths: Vec<String>, options: Option<ChunkOptions>) -> Vec<ChunkResult> {
  let opts = Arc::new(options.unwrap_or_default());
  file_paths
    .into_par_iter()
    .map(|path| chunk_by_file(path, Some((*opts).clone())))
    .collect()
}

#[napi]
pub fn chunk_by_path(dir_path: String, options: Option<ChunkOptions>) -> Vec<ChunkResult> {
  let opts = Arc::new(options.unwrap_or_default());
  let file_paths: Vec<String> = WalkDir::new(&dir_path)
    .into_iter()
    .filter_map(|e| e.ok())
    .filter(|e| e.file_type().is_file())
    .map(|e| e.path().to_string_lossy().to_string())
    .collect();

  file_paths
    .into_par_iter()
    .map(|path| chunk_by_file(path, Some((*opts).clone())))
    .collect()
}

#[napi]
pub fn chunk_by_text(text: String, options: Option<TextOptions>) -> TextChunkResult {
  let start = Instant::now();
  let opts = options.unwrap_or_default();
  let max_tokens = opts.max_tokens.unwrap_or(1024);
  let chunk_overlap = opts.chunk_overlap.unwrap_or(200);

  let chunker = CodeChunker::new(max_tokens, chunk_overlap);
  let chunks: Vec<TextChunk> = chunker
    .chunk_text(&text)
    .into_iter()
    .enumerate()
    .map(
      |(i, (content, start_offset, end_offset, token_count))| TextChunk {
        id: format!("text_chunk_{}", i),
        content,
        start_offset,
        end_offset,
        token_count,
      },
    )
    .collect();

  let total_tokens: u32 = chunks.iter().map(|c| c.token_count).sum();

  TextChunkResult {
    chunks,
    metadata: ChunkMetadata {
      total_chunks: 0,
      total_tokens,
      processing_time: start.elapsed().as_millis() as u32,
    },
  }
}

#[napi(
  ts_args_type = "filePaths: string[], options: ChunkOptions | null, onProgress: (progress: StreamProgress) => void"
)]
pub fn chunk_by_files_stream(
  file_paths: Vec<String>,
  options: Option<ChunkOptions>,
  on_progress: ThreadsafeFunction<StreamProgress>,
) -> StreamSummary {
  let start = Instant::now();
  let total = file_paths.len() as u32;
  let processed = Arc::new(AtomicU32::new(0));
  let failed = Arc::new(AtomicU32::new(0));
  let total_chunks = Arc::new(AtomicU32::new(0));
  let total_tokens = Arc::new(AtomicU32::new(0));
  let opts = Arc::new(options.unwrap_or_default());

  file_paths.into_par_iter().for_each(|path| {
    let result = chunk_by_file(path, Some((*opts).clone()));
    let p = processed.fetch_add(1, Ordering::SeqCst) + 1;

    if result.file_type == "error" {
      failed.fetch_add(1, Ordering::SeqCst);
    } else {
      total_chunks.fetch_add(result.chunks.len() as u32, Ordering::SeqCst);
      total_tokens.fetch_add(result.metadata.total_tokens, Ordering::SeqCst);
    }

    let percentage = (p as f64 / total as f64) * 100.0;
    let progress = StreamProgress {
      total,
      processed: p,
      failed: failed.load(Ordering::SeqCst),
      percentage,
    };

    on_progress.call(Ok(progress), ThreadsafeFunctionCallMode::NonBlocking);
  });

  StreamSummary {
    total_files: total,
    successful: total - failed.load(Ordering::SeqCst),
    failed: failed.load(Ordering::SeqCst),
    total_chunks: total_chunks.load(Ordering::SeqCst),
    total_tokens: total_tokens.load(Ordering::SeqCst),
    processing_time: start.elapsed().as_millis() as u32,
  }
}

#[napi(
  ts_args_type = "dirPath: string, options: ChunkOptions | null, onProgress: (progress: StreamProgress) => void"
)]
pub fn chunk_by_path_stream(
  dir_path: String,
  options: Option<ChunkOptions>,
  on_progress: ThreadsafeFunction<StreamProgress>,
) -> StreamSummary {
  let file_paths: Vec<String> = WalkDir::new(&dir_path)
    .into_iter()
    .filter_map(|e| e.ok())
    .filter(|e| e.file_type().is_file())
    .map(|e| e.path().to_string_lossy().to_string())
    .collect();

  chunk_by_files_stream(file_paths, options, on_progress)
}

fn estimate_tokens(text: &str) -> u32 {
  let chinese_chars = text
    .chars()
    .filter(|c| ('\u{4e00}'..='\u{9fa5}').contains(c))
    .count();
  let other_chars = text.chars().count() - chinese_chars;
  (chinese_chars as f64 / 1.5 + other_chars as f64 / 4.0).ceil() as u32
}
