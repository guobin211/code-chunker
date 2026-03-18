use napi_derive::napi;
use serde::{Deserialize, Serialize};

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkOptions {
  pub max_tokens: Option<u32>,
  pub chunk_overlap: Option<u32>,
  pub extract_symbols: Option<bool>,
  pub extract_edges: Option<bool>,
}

impl Default for ChunkOptions {
  fn default() -> Self {
    Self {
      max_tokens: Some(1024),
      chunk_overlap: Some(200),
      extract_symbols: Some(true),
      extract_edges: Some(true),
    }
  }
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextOptions {
  pub max_tokens: Option<u32>,
  pub chunk_overlap: Option<u32>,
}

impl Default for TextOptions {
  fn default() -> Self {
    Self {
      max_tokens: Some(1024),
      chunk_overlap: Some(200),
    }
  }
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkResult {
  pub file_type: String,
  pub file_path: String,
  pub language: Option<String>,
  pub chunks: Vec<CodeBlock>,
  pub symbols: Option<Vec<CodeSymbol>>,
  pub edges: Option<Vec<Edge>>,
  pub sections: Option<Vec<MarkdownSection>>,
  pub metadata: ChunkMetadata,
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkMetadata {
  pub total_chunks: u32,
  pub total_tokens: u32,
  pub processing_time: u32,
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeBlock {
  pub id: String,
  pub file_path: String,
  pub language: String,
  pub content: String,
  pub start_line: u32,
  pub end_line: u32,
  pub symbol_id: Option<String>,
  pub chunk_index: u32,
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeSymbol {
  pub id: String,
  pub file_path: String,
  pub name: String,
  pub full_name: String,
  pub symbol_type: SymbolType,
  pub language: String,
  pub start_line: u32,
  pub start_column: u32,
  pub end_line: u32,
  pub end_column: u32,
  pub signature: Option<String>,
  pub doc_comment: Option<String>,
  pub modifiers: Vec<String>,
  pub parent_id: Option<String>,
  pub checksum: String,
}

#[napi(string_enum)]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SymbolType {
  Function,
  Class,
  Interface,
  Struct,
  Enum,
  Method,
  Constructor,
  Module,
  Variable,
  Constant,
  Property,
  TypeAlias,
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
  pub id: String,
  pub source_id: String,
  pub target_id: String,
  pub edge_type: EdgeType,
  pub data: Option<String>,
}

#[napi(string_enum)]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum EdgeType {
  Defines,
  Calls,
  Extends,
  Implements,
  Imports,
  References,
  Contains,
  Exports,
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentBlock {
  pub id: String,
  pub file_path: String,
  pub language: String,
  pub content: String,
  pub start_line: u32,
  pub end_line: u32,
  pub comment_type: String,
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkdownSection {
  pub id: String,
  pub file_path: String,
  pub section_type: String,
  pub level: Option<u32>,
  pub title: Option<String>,
  pub content: String,
  pub start_line: u32,
  pub end_line: u32,
  pub language: Option<String>,
  pub parent_id: Option<String>,
  pub token_count: u32,
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextBlock {
  pub id: String,
  pub file_path: String,
  pub content: String,
  pub start_line: u32,
  pub end_line: u32,
  pub token_count: u32,
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextChunk {
  pub id: String,
  pub content: String,
  pub start_offset: u32,
  pub end_offset: u32,
  pub token_count: u32,
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextChunkResult {
  pub chunks: Vec<TextChunk>,
  pub metadata: ChunkMetadata,
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamProgress {
  pub total: u32,
  pub processed: u32,
  pub failed: u32,
  pub percentage: f64,
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamSummary {
  pub total_files: u32,
  pub successful: u32,
  pub failed: u32,
  pub total_chunks: u32,
  pub total_tokens: u32,
  pub processing_time: u32,
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkError {
  pub file_path: String,
  pub error: String,
}
