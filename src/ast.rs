use crate::chunking::CodeChunker;
use crate::oxc::{OxcIndexer, get_source_type};
use crate::types::{CodeBlock, CodeSymbol, CommentBlock, Edge};
use std::fs;
use tree_sitter::{Language, Node, Parser};

pub type IndexResult = (
  Vec<CodeSymbol>,
  Vec<Edge>,
  Vec<CodeBlock>,
  Vec<CommentBlock>,
);

struct ExtractionContext<'a> {
  file_path: &'a str,
  language: &'a str,
  symbols: &'a mut Vec<CodeSymbol>,
  edges: &'a mut Vec<Edge>,
  comments_blocks: &'a mut Vec<CommentBlock>,
}

pub struct AstIndexer {
  chunker: CodeChunker,
  oxc_indexer: OxcIndexer,
}

impl AstIndexer {
  pub fn new(max_tokens: u32, chunk_overlap: u32) -> Self {
    Self {
      chunker: CodeChunker::new(max_tokens, chunk_overlap),
      oxc_indexer: OxcIndexer::new(),
    }
  }

  pub fn index_file(&self, file_path: &str, language_name: &str) -> anyhow::Result<IndexResult> {
    if let Some(source_type) = get_source_type(file_path) {
      return self.index_with_oxc(file_path, source_type);
    }
    self.index_with_tree_sitter(file_path, language_name)
  }

  fn index_with_oxc(
    &self,
    file_path: &str,
    source_type: oxc_span::SourceType,
  ) -> anyhow::Result<IndexResult> {
    let content = fs::read_to_string(file_path)?;
    let (symbols, edges, comments_blocks) =
      self
        .oxc_indexer
        .index_source(file_path, &content, source_type)?;

    let language = if source_type.is_typescript() {
      "typescript"
    } else {
      "javascript"
    };
    let code_blocks = self.chunker.chunk_code(file_path, language, &content);

    Ok((symbols, edges, code_blocks, comments_blocks))
  }

  fn index_with_tree_sitter(
    &self,
    file_path: &str,
    language_name: &str,
  ) -> anyhow::Result<IndexResult> {
    let content = fs::read_to_string(file_path)?;
    let language = self.get_language(language_name)?;

    let mut parser = Parser::new();
    parser.set_language(&language)?;

    let tree = parser
      .parse(&content, None)
      .ok_or_else(|| anyhow::anyhow!("Failed to parse AST"))?;
    let root_node = tree.root_node();

    let mut symbols = Vec::new();
    let mut edges = Vec::new();
    let mut comments_blocks = Vec::new();

    let mut ctx = ExtractionContext {
      file_path,
      language: language_name,
      symbols: &mut symbols,
      edges: &mut edges,
      comments_blocks: &mut comments_blocks,
    };

    self.extract_recursive(root_node, &content, None, &mut ctx);

    let code_blocks = self.chunker.chunk_code(file_path, language_name, &content);

    Ok((symbols, edges, code_blocks, comments_blocks))
  }

  fn get_language(&self, name: &str) -> anyhow::Result<Language> {
    match name {
      "python" => Ok(tree_sitter_python::LANGUAGE.into()),
      "go" => Ok(tree_sitter_go::LANGUAGE.into()),
      "java" => Ok(tree_sitter_java::LANGUAGE.into()),
      "rust" => Ok(tree_sitter_rust::LANGUAGE.into()),
      "cpp" => Ok(tree_sitter_cpp::LANGUAGE.into()),
      "c" => Ok(tree_sitter_c::LANGUAGE.into()),
      "css" => Ok(tree_sitter_css::LANGUAGE.into()),
      "html" => Ok(tree_sitter_html::LANGUAGE.into()),
      _ => Err(anyhow::anyhow!("Unsupported language: {}", name)),
    }
  }

  fn extract_recursive(
    &self,
    node: Node,
    content: &str,
    parent_id: Option<String>,
    ctx: &mut ExtractionContext,
  ) {
    let kind = node.kind();
    let mut current_parent_id = parent_id;

    if self.is_symbol(kind, ctx.language) {
      let name = self
        .get_node_name(node, content, ctx.language)
        .unwrap_or_else(|| "anonymous".to_string());
      let symbol_id = format!("{}_{}_{}", ctx.file_path, name, node.start_byte());

      let symbol = CodeSymbol {
        id: symbol_id.clone(),
        file_path: ctx.file_path.to_string(),
        name: name.clone(),
        full_name: name.clone(),
        symbol_type: self.map_kind_to_symbol_type(kind, ctx.language),
        language: ctx.language.to_string(),
        start_line: (node.start_position().row + 1) as u32,
        start_column: node.start_position().column as u32,
        end_line: (node.end_position().row + 1) as u32,
        end_column: node.end_position().column as u32,
        signature: None,
        doc_comment: None,
        modifiers: Vec::new(),
        parent_id: current_parent_id.clone(),
        checksum: "".to_string(),
      };

      if let Some(pid) = &current_parent_id {
        ctx.edges.push(Edge {
          id: format!("{}_{}_defines", pid, symbol_id),
          source_id: pid.clone(),
          target_id: symbol_id.clone(),
          edge_type: crate::types::EdgeType::Defines,
          data: None,
        });
      }

      ctx.symbols.push(symbol);
      current_parent_id = Some(symbol_id);
    } else if self.is_comment(kind, ctx.language) {
      ctx.comments_blocks.push(CommentBlock {
        id: format!("{}_comment_{}", ctx.file_path, node.start_byte()),
        file_path: ctx.file_path.to_string(),
        language: ctx.language.to_string(),
        content: content[node.byte_range()].to_string(),
        start_line: (node.start_position().row + 1) as u32,
        end_line: (node.end_position().row + 1) as u32,
        comment_type: if kind.contains("doc") {
          "doc".to_string()
        } else {
          "block".to_string()
        },
      });
    } else if self.is_call(kind, ctx.language)
      && let Some(symbol_id) = &current_parent_id
      && let Some(called_name) = self.get_called_name(node, content, ctx.language)
    {
      ctx.edges.push(Edge {
        id: format!("{}_{}_calls_{}", symbol_id, called_name, node.start_byte()),
        source_id: symbol_id.clone(),
        target_id: called_name,
        edge_type: crate::types::EdgeType::Calls,
        data: None,
      });
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
      self.extract_recursive(child, content, current_parent_id.clone(), ctx);
    }
  }

  fn is_symbol(&self, kind: &str, language: &str) -> bool {
    match language {
      "rust" => matches!(
        kind,
        "function_item"
          | "struct_item"
          | "enum_item"
          | "trait_item"
          | "mod_item"
          | "type_item"
          | "const_item"
          | "impl_item"
      ),
      "python" => matches!(kind, "function_definition" | "class_definition"),
      "go" => matches!(
        kind,
        "function_declaration" | "method_declaration" | "type_declaration" | "type_spec"
      ),
      "java" => matches!(
        kind,
        "method_declaration" | "class_declaration" | "interface_declaration" | "enum_declaration"
      ),
      _ => matches!(
        kind,
        "class_definition" | "function_definition" | "method_definition"
      ),
    }
  }

  fn is_comment(&self, kind: &str, _language: &str) -> bool {
    kind.contains("comment")
  }

  fn is_call(&self, kind: &str, language: &str) -> bool {
    match language {
      "rust" | "python" | "go" | "java" => kind == "call_expression",
      _ => kind.contains("call"),
    }
  }

  fn map_kind_to_symbol_type(&self, kind: &str, _language: &str) -> crate::types::SymbolType {
    match kind {
      "function_item" | "function_definition" | "function_declaration" => {
        crate::types::SymbolType::Function
      }
      "struct_item" => crate::types::SymbolType::Struct,
      "class_definition" | "class_declaration" => crate::types::SymbolType::Class,
      "enum_item" | "enum_declaration" => crate::types::SymbolType::Enum,
      "trait_item" | "interface_declaration" => crate::types::SymbolType::Interface,
      "mod_item" => crate::types::SymbolType::Module,
      "method_definition" | "method_declaration" => crate::types::SymbolType::Method,
      "type_item" | "type_spec" => crate::types::SymbolType::TypeAlias,
      "const_item" => crate::types::SymbolType::Constant,
      _ => {
        if kind.contains("function") {
          crate::types::SymbolType::Function
        } else if kind.contains("class") {
          crate::types::SymbolType::Class
        } else if kind.contains("method") {
          crate::types::SymbolType::Method
        } else if kind.contains("interface") {
          crate::types::SymbolType::Interface
        } else if kind.contains("enum") {
          crate::types::SymbolType::Enum
        } else if kind.contains("struct") {
          crate::types::SymbolType::Struct
        } else if kind.contains("module") || kind.contains("mod") {
          crate::types::SymbolType::Module
        } else if kind.contains("const") {
          crate::types::SymbolType::Constant
        } else if kind.contains("type") {
          crate::types::SymbolType::TypeAlias
        } else {
          crate::types::SymbolType::Variable
        }
      }
    }
  }

  fn get_node_name(&self, node: Node, content: &str, _language: &str) -> Option<String> {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
      if child.kind().contains("identifier") || child.kind() == "name" {
        return Some(content[child.byte_range()].to_string());
      }
    }
    None
  }

  fn get_called_name(&self, node: Node, content: &str, _language: &str) -> Option<String> {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
      if child.kind().contains("identifier") || child.kind() == "function" {
        return Some(content[child.byte_range()].to_string());
      }
    }
    None
  }
}
