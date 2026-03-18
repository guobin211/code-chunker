use crate::types::{CodeSymbol, CommentBlock, Edge, EdgeType, SymbolType};
use oxc_allocator::Allocator;
use oxc_ast::ast::{MethodDefinitionKind, Statement};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};

struct ExtractionContext<'a> {
  file_path: &'a str,
  language: &'a str,
  source_text: &'a str,
  symbols: &'a mut Vec<CodeSymbol>,
  edges: &'a mut Vec<Edge>,
}

pub struct OxcIndexer;

impl OxcIndexer {
  pub fn new() -> Self {
    Self
  }

  pub fn index_file(
    &self,
    file_path: &str,
    source_type: SourceType,
  ) -> anyhow::Result<(Vec<CodeSymbol>, Vec<Edge>, Vec<CommentBlock>)> {
    let source_text = std::fs::read_to_string(file_path)?;
    self.index_source(file_path, &source_text, source_type)
  }

  pub fn index_source(
    &self,
    file_path: &str,
    source_text: &str,
    source_type: SourceType,
  ) -> anyhow::Result<(Vec<CodeSymbol>, Vec<Edge>, Vec<CommentBlock>)> {
    let allocator = Allocator::default();
    let parser = Parser::new(&allocator, source_text, source_type);
    let result = parser.parse();

    let mut symbols = Vec::new();
    let mut edges = Vec::new();
    let mut comments = Vec::new();

    if !result.errors.is_empty() {
      for error in &result.errors {
        eprintln!("Parse error in {}: {:?}", file_path, error);
      }
    }

    let program = result.program;
    let language = if source_type.is_typescript() {
      "typescript"
    } else {
      "javascript"
    };

    for comment in program.comments {
      let start_line = source_text[..comment.span.start as usize]
        .chars()
        .filter(|&c| c == '\n')
        .count()
        + 1;
      let end_line = source_text[..comment.span.end as usize]
        .chars()
        .filter(|&c| c == '\n')
        .count()
        + 1;

      comments.push(CommentBlock {
        id: format!("{}_comment_{}", file_path, comment.span.start),
        file_path: file_path.to_string(),
        language: language.to_string(),
        content: comment.span.source_text(source_text).to_string(),
        start_line: start_line as u32,
        end_line: end_line as u32,
        comment_type: if comment.is_jsdoc() {
          "doc".to_string()
        } else {
          "line".to_string()
        },
      });
    }

    let mut ctx = ExtractionContext {
      file_path,
      language,
      source_text,
      symbols: &mut symbols,
      edges: &mut edges,
    };

    for stmt in program.body {
      self.extract_from_statement(stmt, None, &mut ctx);
    }

    Ok((symbols, edges, comments))
  }

  fn extract_from_statement<'a>(
    &self,
    stmt: Statement<'a>,
    parent_id: Option<String>,
    ctx: &mut ExtractionContext,
  ) {
    match stmt {
      Statement::FunctionDeclaration(func) => {
        if let Some(ident) = &func.id {
          self.add_binding_identifier(ident, SymbolType::Function, parent_id.clone(), ctx);
        }
      }
      Statement::ClassDeclaration(class) => {
        if let Some(ident) = &class.id {
          let class_id =
            self.add_binding_identifier(ident, SymbolType::Class, parent_id.clone(), ctx);

          if let Some(super_class) = &class.super_class
            && let Some(name) = Self::get_expression_name(super_class)
          {
            self.add_edge(&class_id, &name, EdgeType::Extends, ctx);
          }

          for impl_elem in &class.implements {
            if let Some(name) = Self::get_ts_type_name(&impl_elem.expression) {
              self.add_edge(&class_id, &name, EdgeType::Implements, ctx);
            }
          }

          for elem in &class.body.body {
            use oxc_ast::ast::ClassElement;
            match elem {
              ClassElement::MethodDefinition(method) => {
                if let Some(name) = Self::get_property_key_name(&method.key) {
                  let symbol_type = if method.kind == MethodDefinitionKind::Constructor {
                    SymbolType::Constructor
                  } else {
                    SymbolType::Method
                  };
                  self.add_symbol_by_name(
                    &name,
                    method.key.span(),
                    symbol_type,
                    Some(class_id.clone()),
                    ctx,
                  );
                }
              }
              ClassElement::PropertyDefinition(prop) => {
                if let Some(name) = Self::get_property_key_name(&prop.key) {
                  self.add_symbol_by_name(
                    &name,
                    prop.key.span(),
                    SymbolType::Property,
                    Some(class_id.clone()),
                    ctx,
                  );
                }
              }
              _ => {}
            }
          }
        }
      }
      Statement::VariableDeclaration(var_decl) => {
        for decl in &var_decl.declarations {
          if let Some(init) = &decl.init {
            use oxc_ast::ast::Expression;
            if let Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_) = init
              && let Some(name) = decl.id.get_identifier_name()
            {
              self.add_symbol_by_name(
                &name,
                decl.id.span(),
                SymbolType::Function,
                parent_id.clone(),
                ctx,
              );
            }
          }
        }
      }
      Statement::ImportDeclaration(import) => {
        let source = import.source.value.as_str();
        if let Some(specifiers) = &import.specifiers {
          for specifier in specifiers {
            use oxc_ast::ast::ImportDeclarationSpecifier as IDS;
            match specifier {
              IDS::ImportDefaultSpecifier(spec) => {
                let name = spec.local.name.as_str();
                self.add_symbol_by_name(
                  name,
                  spec.local.span,
                  SymbolType::Variable,
                  parent_id.clone(),
                  ctx,
                );
                self.add_edge_with_data(
                  name,
                  source,
                  EdgeType::Imports,
                  Some("default".to_string()),
                  ctx,
                );
              }
              IDS::ImportNamespaceSpecifier(spec) => {
                let name = spec.local.name.as_str();
                self.add_symbol_by_name(
                  name,
                  spec.local.span,
                  SymbolType::Variable,
                  parent_id.clone(),
                  ctx,
                );
                self.add_edge_with_data(
                  name,
                  source,
                  EdgeType::Imports,
                  Some("*".to_string()),
                  ctx,
                );
              }
              IDS::ImportSpecifier(spec) => {
                let name = spec.local.name.as_str();
                self.add_symbol_by_name(
                  name,
                  spec.local.span,
                  SymbolType::Variable,
                  parent_id.clone(),
                  ctx,
                );
                let imported = spec.imported.name();
                self.add_edge_with_data(
                  name,
                  source,
                  EdgeType::Imports,
                  Some(imported.to_string()),
                  ctx,
                );
              }
            }
          }
        }
      }
      Statement::ExportNamedDeclaration(export) => {
        if let Some(decl) = &export.declaration {
          let symbol_id = self.extract_from_declaration(decl, parent_id.clone(), ctx);
          if let Some(sid) = symbol_id {
            self.add_edge(&sid, &sid, EdgeType::Exports, ctx);
          }
        }
      }
      Statement::ExportDefaultDeclaration(export) => {
        use oxc_ast::ast::ExportDefaultDeclarationKind;
        match &export.declaration {
          ExportDefaultDeclarationKind::FunctionDeclaration(func) => {
            if let Some(ident) = &func.id {
              let symbol_id =
                self.add_binding_identifier(ident, SymbolType::Function, parent_id.clone(), ctx);
              self.add_edge(&symbol_id, &symbol_id, EdgeType::Exports, ctx);
            }
          }
          ExportDefaultDeclarationKind::ClassDeclaration(class) => {
            if let Some(ident) = &class.id {
              let symbol_id =
                self.add_binding_identifier(ident, SymbolType::Class, parent_id.clone(), ctx);
              self.add_edge(&symbol_id, &symbol_id, EdgeType::Exports, ctx);
            }
          }
          _ => {}
        }
      }
      Statement::TSInterfaceDeclaration(interface) => {
        let interface_id =
          self.add_binding_identifier(&interface.id, SymbolType::Interface, parent_id.clone(), ctx);

        for ext in &interface.extends {
          if let Some(name) = Self::get_expression_name(&ext.expression) {
            self.add_edge(&interface_id, &name, EdgeType::Extends, ctx);
          }
        }
      }
      Statement::TSEnumDeclaration(enum_decl) => {
        self.add_binding_identifier(&enum_decl.id, SymbolType::Enum, parent_id.clone(), ctx);
      }
      Statement::TSTypeAliasDeclaration(type_alias) => {
        self.add_binding_identifier(
          &type_alias.id,
          SymbolType::TypeAlias,
          parent_id.clone(),
          ctx,
        );
      }
      _ => {}
    }
  }

  fn extract_from_declaration<'a>(
    &self,
    decl: &oxc_ast::ast::Declaration<'a>,
    parent_id: Option<String>,
    ctx: &mut ExtractionContext,
  ) -> Option<String> {
    use oxc_ast::ast::Declaration;

    match decl {
      Declaration::FunctionDeclaration(func) => func
        .id
        .as_ref()
        .map(|ident| self.add_binding_identifier(ident, SymbolType::Function, parent_id, ctx)),
      Declaration::ClassDeclaration(class) => class
        .id
        .as_ref()
        .map(|ident| self.add_binding_identifier(ident, SymbolType::Class, parent_id, ctx)),
      Declaration::VariableDeclaration(var_decl) => {
        let mut last_id = None;
        for d in &var_decl.declarations {
          if let Some(init) = &d.init {
            use oxc_ast::ast::Expression;
            if let Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_) = init
              && let Some(name) = d.id.get_identifier_name()
            {
              last_id = Some(self.add_symbol_by_name(
                &name,
                d.id.span(),
                SymbolType::Function,
                parent_id.clone(),
                ctx,
              ));
            }
          }
        }
        last_id
      }
      Declaration::TSInterfaceDeclaration(interface) => {
        Some(self.add_binding_identifier(&interface.id, SymbolType::Interface, parent_id, ctx))
      }
      Declaration::TSEnumDeclaration(enum_decl) => {
        Some(self.add_binding_identifier(&enum_decl.id, SymbolType::Enum, parent_id, ctx))
      }
      _ => None,
    }
  }

  fn get_property_key_name(key: &oxc_ast::ast::PropertyKey) -> Option<String> {
    use oxc_ast::ast::PropertyKey;
    match key {
      PropertyKey::Identifier(ident) => Some(ident.name.to_string()),
      PropertyKey::PrivateIdentifier(ident) => Some(format!("#{}", ident.name)),
      PropertyKey::StringLiteral(lit) => Some(lit.value.to_string()),
      _ => None,
    }
  }

  fn get_expression_name(expr: &oxc_ast::ast::Expression) -> Option<String> {
    use oxc_ast::ast::Expression;
    match expr {
      Expression::Identifier(ident) => Some(ident.name.to_string()),
      Expression::ComputedMemberExpression(member) => Self::get_expression_name(&member.object),
      Expression::StaticMemberExpression(member) => Self::get_expression_name(&member.object),
      _ => None,
    }
  }

  fn get_ts_type_name(type_name: &oxc_ast::ast::TSTypeName) -> Option<String> {
    use oxc_ast::ast::TSTypeName;
    match type_name {
      TSTypeName::IdentifierReference(ident) => Some(ident.name.to_string()),
      TSTypeName::QualifiedName(qualified) => Self::get_ts_type_name(&qualified.left),
      TSTypeName::ThisExpression(_) => Some("this".to_string()),
    }
  }

  fn add_binding_identifier(
    &self,
    ident: &oxc_ast::ast::BindingIdentifier,
    symbol_type: SymbolType,
    parent_id: Option<String>,
    ctx: &mut ExtractionContext,
  ) -> String {
    let name = ident.name.as_str();
    let span = ident.span;

    self.add_symbol_by_name(name, span, symbol_type, parent_id, ctx)
  }

  fn add_symbol_by_name(
    &self,
    name: &str,
    span: oxc_span::Span,
    symbol_type: SymbolType,
    parent_id: Option<String>,
    ctx: &mut ExtractionContext,
  ) -> String {
    let start_line = ctx.source_text[..span.start as usize]
      .chars()
      .filter(|&c| c == '\n')
      .count()
      + 1;
    let start_column = ctx.source_text[..span.start as usize]
      .chars()
      .rev()
      .take_while(|&c| c != '\n')
      .count();
    let end_line = ctx.source_text[..span.end as usize]
      .chars()
      .filter(|&c| c == '\n')
      .count()
      + 1;
    let end_column = ctx.source_text[..span.end as usize]
      .chars()
      .rev()
      .take_while(|&c| c != '\n')
      .count();

    let symbol_id = format!("{}_{}_{}", ctx.file_path, name, span.start);

    let symbol = CodeSymbol {
      id: symbol_id.clone(),
      file_path: ctx.file_path.to_string(),
      name: name.to_string(),
      full_name: name.to_string(),
      symbol_type,
      language: ctx.language.to_string(),
      start_line: start_line as u32,
      start_column: start_column as u32,
      end_line: end_line as u32,
      end_column: end_column as u32,
      signature: None,
      doc_comment: None,
      modifiers: Vec::new(),
      parent_id: parent_id.clone(),
      checksum: "".to_string(),
    };

    if let Some(pid) = &parent_id {
      ctx.edges.push(Edge {
        id: format!("{}_{}_defines", pid, symbol_id),
        source_id: pid.clone(),
        target_id: symbol_id.clone(),
        edge_type: EdgeType::Defines,
        data: None,
      });
    }

    ctx.symbols.push(symbol);
    symbol_id
  }

  fn add_edge(
    &self,
    source_id: &str,
    target: &str,
    edge_type: EdgeType,
    ctx: &mut ExtractionContext,
  ) {
    ctx.edges.push(Edge {
      id: format!("{}_{}_{:?}", source_id, target, edge_type),
      source_id: source_id.to_string(),
      target_id: target.to_string(),
      edge_type,
      data: None,
    });
  }

  fn add_edge_with_data(
    &self,
    source_id: &str,
    target: &str,
    edge_type: EdgeType,
    data: Option<String>,
    ctx: &mut ExtractionContext,
  ) {
    ctx.edges.push(Edge {
      id: format!("{}_{}_{:?}", source_id, target, edge_type),
      source_id: source_id.to_string(),
      target_id: target.to_string(),
      edge_type,
      data,
    });
  }
}

impl Default for OxcIndexer {
  fn default() -> Self {
    Self::new()
  }
}

pub fn get_source_type(file_path: &str) -> Option<SourceType> {
  let ext = std::path::Path::new(file_path)
    .extension()
    .and_then(|e| e.to_str())
    .unwrap_or("");

  match ext {
    "js" | "mjs" | "cjs" => Some(SourceType::default()),
    "jsx" => Some(SourceType::default().with_jsx(true)),
    "ts" => Some(SourceType::default().with_typescript(true)),
    "tsx" => Some(SourceType::default().with_typescript(true).with_jsx(true)),
    "mts" | "cts" => Some(SourceType::default().with_typescript(true)),
    _ => None,
  }
}
