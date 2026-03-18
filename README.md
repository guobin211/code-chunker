# `code-chunker`

高性能文档分块库，支持代码符号提取、文本分块、Markdown 解析，输出文本块、代码块、符号数据、关系边数据，不做存储和向量化。

## 概述

`code-chunker` 是一个基于 Rust 实现的高性能文档分块原生扩展，使用 napi-rs 构建，为 Node.js 提供代码分析、符号提取、依赖关系解析等功能。该库专注于分块和提取，不涉及存储和向量化操作。

## 核心特性

- **多语言支持**：支持 JavaScript、TypeScript、Python、Go、Java、Rust、C、C++、CSS、HTML、JSON 等主流编程语言
- **符号提取**：自动识别函数、类、接口、枚举、模块等代码符号
- **依赖分析**：提取代码间的调用、继承、引用等关系边
- **智能分块**：支持代码块、文本块的智能拆分，保留上下文重叠
- **Markdown 解析**：提取 Markdown 文件的段落结构（标题、段落、代码块、列表、表格、引用）
- **高性能**：基于 Rust + tree-sitter + rayon 实现，支持并行处理

## 安装

```bash
pnpm add code-chunker
```

## API 文档

### `chunkByFile(filePath: string, options?: ChunkOptions): ChunkResult`

分块指定文件，返回结构化的分块结果。

**参数：**

- `filePath` - 文件的绝对路径
- `options` - 可选配置项

```typescript
interface ChunkOptions {
  maxTokens?: number; // 分块最大 token 数，默认 1024
  chunkOverlap?: number; // 分块重叠，默认 200
  extractSymbols?: boolean; // 是否提取符号，默认 true
  extractEdges?: boolean; // 是否提取关系边，默认 true
}
```

**返回值：** `ChunkResult` 对象

```typescript
interface ChunkResult {
  fileType: string; // 'code' | 'markdown' | 'text' | 'error'
  filePath: string;
  language?: string;
  chunks: CodeBlock[];
  symbols?: CodeSymbol[];
  edges?: Edge[];
  sections?: MarkdownSection[];
  metadata: ChunkMetadata;
}
```

### `chunkByFiles(filePaths: string[], options?: ChunkOptions): ChunkResult[]`

批量分块多个文件，使用 rayon 并行处理。

**参数：**

- `filePaths` - 文件绝对路径数组
- `options` - 可选配置项（同 `chunkByFile`）

**返回值：** `ChunkResult[]` 数组

### `chunkByFilesStream(filePaths: string[], options: ChunkOptions | null, onProgress: (progress: StreamProgress) => void): StreamSummary`

流式分块多个文件，通过回调函数实时返回进度，适合处理大量文件。

**参数：**

- `filePaths` - 文件绝对路径数组
- `options` - 可选配置项（同 `chunkByFile`）
- `onProgress` - 进度回调函数

**返回值：** `StreamSummary` 对象

```typescript
interface StreamProgress {
  total: number; // 总文件数
  processed: number; // 已处理数
  failed: number; // 失败数
  percentage: number; // 完成百分比
}

interface StreamSummary {
  totalFiles: number; // 总文件数
  successful: number; // 成功数
  failed: number; // 失败数
  totalChunks: number; // 总分块数
  totalTokens: number; // 总 Token 数
  processingTime: number; // 总处理时间 (ms)
}
```

### `chunkByPath(dirPath: string, options?: ChunkOptions): ChunkResult[]`

分块指定目录下的所有文件，使用 rayon 并行处理。

**参数：**

- `dirPath` - 目录绝对路径
- `options` - 可选配置项（同 `chunkByFile`）

**返回值：** `ChunkResult[]` 数组

### `chunkByPathStream(dirPath: string, options: ChunkOptions | null, onProgress: (progress: StreamProgress) => void): StreamSummary`

流式分块指定目录下的所有文件，适合处理大型项目。

**参数：**

- `dirPath` - 目录绝对路径
- `options` - 可选配置项（同 `chunkByFile`）
- `onProgress` - 进度回调函数

**返回值：** `StreamSummary` 对象

### `chunkByText(text: string, options?: TextOptions): TextChunkResult`

分块纯文本内容，不进行文件解析。

**参数：**

- `text` - 待分块的文本内容
- `options` - 可选配置项

```typescript
interface TextOptions {
  maxTokens?: number; // 分块最大 token 数，默认 1024
  chunkOverlap?: number; // 分块重叠，默认 200
}
```

**返回值：** `TextChunkResult` 对象

```typescript
interface TextChunkResult {
  chunks: TextChunk[];
  metadata: ChunkMetadata;
}

interface TextChunk {
  id: string;
  content: string;
  startOffset: number;
  endOffset: number;
  tokenCount: number;
}
```

## 数据类型

### CodeSymbol（代码符号）

```typescript
interface CodeSymbol {
  id: string; // 符号唯一标识
  filePath: string; // 文件路径
  name: string; // 符号名称
  fullName: string; // 完整名称
  symbolType: SymbolType; // 符号类型
  language: string; // 编程语言
  startLine: number; // 起始行号
  startColumn: number; // 起始列号
  endLine: number; // 结束行号
  endColumn: number; // 结束列号
  signature?: string; // 函数签名
  docComment?: string; // 文档注释
  modifiers: string[]; // 修饰符列表
  parentId?: string; // 父符号 ID
  checksum: string; // 校验和
}
```

### SymbolType（符号类型）

node-chunker 实现的符号类型，专为代码检索和 LLM 查询优化：

```typescript
enum SymbolType {
  Function = 'Function', // 函数
  Class = 'Class', // 类
  Interface = 'Interface', // 接口
  Struct = 'Struct', // 结构体 (Rust/Go/C++)
  Enum = 'Enum', // 枚举
  Method = 'Method', // 方法
  Constructor = 'Constructor', // 构造函数
  Module = 'Module', // 模块/命名空间
  Variable = 'Variable', // 变量
  Constant = 'Constant', // 常量
  Property = 'Property', // 属性
  TypeAlias = 'TypeAlias' // 类型别名
}
```

> **说明**：数据库设计支持更完整的符号类型（35 种），node-chunker 专注于代码检索和 LLM 查询的核心需求。

### Edge（关系边）

```typescript
interface Edge {
  id: string; // 边唯一标识
  sourceId: string; // 源符号 ID
  targetId: string; // 目标符号 ID
  edgeType: EdgeType; // 边类型
  data?: string; // 附加数据
}
```

### EdgeType（边类型）

node-chunker 实现的边类型，专为代码检索和 LLM 查询优化：

```typescript
enum EdgeType {
  Defines = 'Defines', // 定义关系 - 声明/定义某个符号
  Calls = 'Calls', // 调用关系 - 函数/方法调用
  Extends = 'Extends', // 继承关系 - 类/接口继承
  Implements = 'Implements', // 实现关系 - 类实现接口
  Imports = 'Imports', // 导入关系 - 模块导入
  References = 'References', // 引用关系 - 符号引用
  Contains = 'Contains', // 包含关系 - 模块包含符号
  Exports = 'Exports' // 导出关系 - 模块导出符号
}
```

> **说明**：数据库设计支持更完整的边类型（30 种），node-chunker 专注于代码检索和 LLM 查询的核心需求。

### CodeBlock（代码块）

```typescript
interface CodeBlock {
  id: string; // 块唯一标识
  filePath: string; // 文件路径
  language: string; // 编程语言
  content: string; // 代码内容
  startLine: number; // 起始行号
  endLine: number; // 结束行号
  symbolId?: string; // 关联符号 ID
  chunkIndex: number; // 分块索引
}
```

### MarkdownSection（Markdown 段落）

```typescript
interface MarkdownSection {
  id: string; // 段落唯一标识
  filePath: string; // 文件路径
  sectionType: string; // 段落类型：heading | paragraph | code-block | list | table | blockquote
  level?: number; // 标题级别 (1-6)，仅 heading 类型
  title?: string; // 标题文本，仅 heading 类型
  content: string; // 段落内容
  startLine: number; // 起始行号
  endLine: number; // 结束行号
  language?: string; // 代码块语言，仅 code-block 类型
  parentId?: string; // 父标题 ID
  tokenCount: number; // Token 数量估算
}
```

### ChunkMetadata（元数据）

```typescript
interface ChunkMetadata {
  totalChunks: number; // 总分块数
  totalTokens: number; // 总 Token 数
  processingTime: number; // 处理时间 (ms)
}
```

## 使用示例

### 分块单个文件

```typescript
import { chunkByFile } from 'code-chunker';

const result = chunkByFile('/path/to/file.ts', {
  maxTokens: 1024,
  extractSymbols: true
});

console.log('文件类型:', result.fileType);
console.log('分块数量:', result.chunks.length);
console.log('符号数量:', result.symbols?.length);
console.log('总 Token 数:', result.metadata.totalTokens);
```

### 批量分块文件

```typescript
import { chunkByFiles } from 'code-chunker';

const results = chunkByFiles(['/path/to/file1.ts', '/path/to/file2.py', '/path/to/README.md'], { maxTokens: 1024 });

results.forEach((result) => {
  console.log(`${result.filePath}: ${result.chunks.length} chunks`);
});
```

### 分块目录

```typescript
import { chunkByPath } from 'code-chunker';

const results = chunkByPath('/path/to/project/src', { maxTokens: 1024 });
console.log(`处理了 ${results.length} 个文件`);
```

### 流式处理大量文件

```typescript
import { chunkByFilesStream } from 'code-chunker';

const filePaths = ['/path/to/file1.ts', '/path/to/file2.py'];

const summary = chunkByFilesStream(filePaths, { maxTokens: 1024 }, (progress) => {
  console.log(`进度: ${progress.percentage.toFixed(1)}% (${progress.processed}/${progress.total})`);
});

console.log(`处理完成: 成功 ${summary.successful}, 失败 ${summary.failed}`);
console.log(`总 Token 数: ${summary.totalTokens}`);
```

### 流式处理目录

```typescript
import { chunkByPathStream } from 'code-chunker';

const summary = chunkByPathStream('/path/to/large-project', { maxTokens: 1024 }, (progress) => {
  process.stdout.write(`\r进度: ${progress.percentage.toFixed(1)}%`);
});

console.log(`\n处理完成，共 ${summary.totalChunks} 个分块`);
```

### 分块纯文本

```typescript
import { chunkByText } from 'code-chunker';

const text = '这是一段很长的文本内容...';
const result = chunkByText(text, { maxTokens: 512 });

result.chunks.forEach((chunk) => {
  console.log(`Chunk ${chunk.id}: ${chunk.tokenCount} tokens`);
});
```

### 处理 Markdown 文件

```typescript
import { chunkByFile } from 'code-chunker';

const result = chunkByFile('/path/to/README.md', { maxTokens: 1024 });

console.log('文件类型:', result.fileType); // 'markdown'
console.log('段落数量:', result.sections?.length);

result.sections?.forEach((section) => {
  console.log(`[${section.sectionType}] lines ${section.startLine}-${section.endLine}`);
  if (section.sectionType === 'heading') {
    console.log(`  标题: ${section.title} (level ${section.level})`);
  } else if (section.sectionType === 'code-block') {
    console.log(`  语言: ${section.language}`);
  }
});
```

## 支持的文件类型

### 代码文件

| 语言       | 扩展名                                            |
| ---------- | ------------------------------------------------- |
| JavaScript | `.js`, `.jsx`, `.mjs`, `.cjs`                     |
| TypeScript | `.ts`, `.tsx`, `.mts`, `.cts`                     |
| Python     | `.py`, `.pyi`, `.pyw`                             |
| Go         | `.go`                                             |
| Java       | `.java`                                           |
| Rust       | `.rs`                                             |
| C/C++      | `.c`, `.h`, `.cpp`, `.cc`, `.cxx`, `.hpp`, `.hxx` |
| CSS        | `.css`, `.scss`, `.sass`, `.less`                 |
| HTML       | `.html`, `.htm`                                   |
| JSON       | `.json`                                           |

### Markdown 文件

| 类型     | 扩展名             |
| -------- | ------------------ |
| Markdown | `.md`, `.markdown` |

### 纯文本文件

其他所有未被识别为代码或 Markdown 的文件将被作为纯文本处理。

## 性能基准测试

以下基准测试基于 Apple M4 Pro 芯片，使用 tinybench 框架运行。

### 单文件处理性能

| 测试场景                     | 平均延迟 | 中位数延迟 | 吞吐量 (ops/s) |
| ---------------------------- | -------- | ---------- | -------------- |
| TypeScript (large + symbols) | 1.48ms   | 1.42ms     | 675            |
| Python (large + symbols)     | 1.19ms   | 1.15ms     | 840            |
| Markdown (large)             | 0.83ms   | 0.79ms     | 1204           |
| Text (large)                 | 0.24ms   | 0.23ms     | 4179           |
| TypeScript (no symbols)      | 0.32ms   | 0.31ms     | 3186           |
| Text chunking (large)        | 0.013ms  | 0.012ms    | 79075          |
| Text chunking (small)        | 0.0016ms | 0.0015ms   | 638061         |

### 并行处理性能

| 测试场景                | 平均延迟 | 中位数延迟 | 吞吐量 (ops/s) |
| ----------------------- | -------- | ---------- | -------------- |
| chunkByFiles - 10 files | 0.54ms   | 0.54ms     | 1855           |
| chunkByFiles - 20 files | 1.24ms   | 1.22ms     | 809            |
| chunkByPath - directory | 2.11ms   | 2.07ms     | 486            |

### 流式处理性能

| 测试场景                      | 平均延迟 | 中位数延迟 | 吞吐量 (ops/s) |
| ----------------------------- | -------- | ---------- | -------------- |
| chunkByFilesStream - 10 files | 0.53ms   | 0.51ms     | 1941           |
| chunkByFilesStream - 20 files | 1.08ms   | 1.04ms     | 942            |

### 性能说明

- **符号提取开销**：启用符号提取会增加约 4-5 倍的处理时间，建议仅在需要代码分析时启用
- **语言差异**：TypeScript 解析比 Python 稍慢，主要是因为 oxc 解析器更严格
- **并行加速**：使用 rayon 并行处理可获得接近线性的性能提升
- **流式处理**：流式 API 与批量 API 性能相当，但内存占用更稳定

## 技术实现

### 目录结构

```
node-chunker/
├── src/                    # Rust 源码
│   ├── lib.rs              # 入口文件，导出分块函数
│   ├── types.rs            # 数据类型定义
│   ├── detector.rs         # 文件类型检测
│   ├── ast.rs              # AST 解析 (tree-sitter)
│   ├── oxc.rs              # JS/TS 解析 (oxc)
│   ├── markdown.rs         # Markdown 文件解析
│   ├── text.rs             # 纯文本文件分块
│   └── chunking.rs         # 代码分块逻辑
├── __test__/               # 测试文件
│   └── index.spec.ts       # 单元测试
├── benchmark/              # 性能测试
│   └── bench.ts            # 基准测试脚本
├── Cargo.toml              # Rust 包配置
├── package.json            # Node.js 包配置
├── index.js                # 自动生成的入口文件
├── index.d.ts              # 自动生成的类型定义
└── README.md               # 说明文档
```

### 解析器选择

| 语言                  | 解析器                          | 说明                           |
| --------------------- | ------------------------------- | ------------------------------ |
| JavaScript/TypeScript | oxc                             | 高性能 JS/TS 解析器            |
| Python                | tree-sitter-python              | tree-sitter 官方 Python 解析器 |
| Go                    | tree-sitter-go                  | tree-sitter 官方 Go 解析器     |
| Java                  | tree-sitter-java                | tree-sitter 官方 Java 解析器   |
| Rust                  | tree-sitter-rust                | tree-sitter 官方 Rust 解析器   |
| C/C++                 | tree-sitter-c / tree-sitter-cpp | tree-sitter 官方 C/C++ 解析器  |

## 注意事项

1. **自动生成文件**：`index.js` 和 `index.d.ts` 由 napi-rs 自动生成，请勿手动修改
2. **跨平台支持**：支持 x86_64 Windows、x86_64 macOS、x86_64 Linux、aarch64 macOS
3. **错误处理**：当文件解析失败时，`fileType` 字段返回 `"error"`
4. **Token 估算**：中文字符按 1.5 tokens/字符计算，其他字符按 4 tokens/字符计算
5. **并行处理**：`chunkByFiles` 和 `chunkByPath` 使用 rayon 自动并行处理

## 许可证

MIT
