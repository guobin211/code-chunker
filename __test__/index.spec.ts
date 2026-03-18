import test from 'ava';
import { existsSync, mkdirSync, writeFileSync, rmSync } from 'fs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';
import {
  chunkByFile,
  chunkByFiles,
  chunkByPath,
  chunkByText,
  chunkByFilesStream,
  chunkByPathStream,
  SymbolType
} from '../index';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);
const FIXTURES_DIR = join(__dirname, 'fixtures');

const TS_CODE = `export interface User {
  id: number;
  name: string;
  email: string;
}

export class UserService {
  private users: User[] = [];

  addUser(user: User): void {
    this.users.push(user);
  }

  getUser(id: number): User | undefined {
    return this.users.find(u => u.id === id);
  }

  async fetchUser(id: number): Promise<User> {
    const response = await fetch(\`/api/users/\${id}\`);
    return response.json();
  }
}

export function validateEmail(email: string): boolean {
  return /^[^\\s@]+@[^\\s@]+\\.[^\\s@]+$/.test(email);
}

export const DEFAULT_USER: User = {
  id: 0,
  name: 'Guest',
  email: 'guest@example.com'
};
`;

const PY_CODE = `from typing import List, Optional
from dataclasses import dataclass

@dataclass
class User:
    id: int
    name: str
    email: str

class UserService:
    def __init__(self):
        self.users: List[User] = []

    def add_user(self, user: User) -> None:
        self.users.append(user)

    def get_user(self, user_id: int) -> Optional[User]:
        for user in self.users:
            if user.id == user_id:
                return user
        return None

def validate_email(email: str) -> bool:
    import re
    pattern = r'^[^\\s@]+@[^\\s@]+\\.[^\\s@]+$'
    return bool(re.match(pattern, email))

DEFAULT_USER = User(id=0, name='Guest', email='guest@example.com')
`;

const MARKDOWN_CONTENT = `# Project Documentation

This is a sample project documentation file.

## Installation

\`\`\`bash
pnpm install
\`\`\`

## Usage

\`\`\`typescript
import { chunkByFile } from '@tencent/node-chunker';

const result = chunkByFile('/path/to/file.ts');
console.log(result.chunks);
\`\`\`

### Configuration

You can configure the chunker with options:

- \`maxTokens\`: Maximum tokens per chunk
- \`chunkOverlap\`: Overlap between chunks
- \`extractSymbols\`: Whether to extract symbols

## API Reference

### chunkByFile

Process a single file and return structured chunks.

### chunkByFiles

Process multiple files in parallel.

## License

MIT
`;

const TEXT_CONTENT = `This is a long text content that will be split into multiple chunks based on the token limit. The text chunker uses a simple algorithm to split text while maintaining some overlap between chunks for context preservation.

The quick brown fox jumps over the lazy dog. This is a classic pangram that contains every letter of the English alphabet at least once. Pangrams are often used to test fonts, keyboards, and other text-related systems.

In natural language processing, tokenization is the process of breaking down text into smaller units called tokens. These tokens can be words, subwords, or characters, depending on the tokenization strategy used.

Machine learning models often use tokenization as a preprocessing step. The choice of tokenization strategy can significantly impact model performance, especially for tasks like text classification, sentiment analysis, and machine translation.

For Chinese text, tokenization is more complex because Chinese doesn't use spaces to separate words. Instead, segmentation algorithms are used to identify word boundaries. Common approaches include dictionary-based methods, statistical models, and neural network-based segmenters.

这是一段中文文本，用于测试中文分词和 token 估算功能。中文文本的处理与英文文本有所不同，因为中文没有空格分隔单词。通常需要使用分词算法来识别词语边界。

中英文混合文本也是常见的情况，比如技术文档中经常包含英文术语和代码片段。这种情况下，需要考虑不同语言的 token 估算方式。
`;

function setupFixtures() {
  if (!existsSync(FIXTURES_DIR)) {
    mkdirSync(FIXTURES_DIR, { recursive: true });
  }

  writeFileSync(join(FIXTURES_DIR, 'sample.ts'), TS_CODE);
  writeFileSync(join(FIXTURES_DIR, 'sample.py'), PY_CODE);
  writeFileSync(join(FIXTURES_DIR, 'README.md'), MARKDOWN_CONTENT);
  writeFileSync(join(FIXTURES_DIR, 'sample.txt'), TEXT_CONTENT);
}

function cleanupFixtures() {
  if (existsSync(FIXTURES_DIR)) {
    rmSync(FIXTURES_DIR, { recursive: true, force: true });
  }
}

test.before(() => {
  setupFixtures();
});

test.after(() => {
  cleanupFixtures();
});

test('chunkByFile - TypeScript file', (t) => {
  const result = chunkByFile(join(FIXTURES_DIR, 'sample.ts'), {
    maxTokens: 1024,
    extractSymbols: true,
    extractEdges: true
  });

  t.is(result.fileType, 'code');
  t.is(result.language, 'typescript');
  t.true(result.chunks.length > 0);
  t.true(result.symbols !== undefined);
  t.true(result.symbols!.length > 0);
  t.true(result.metadata.totalTokens > 0);
  t.true(result.metadata.processingTime >= 0);

  const symbolNames = result.symbols!.map((s) => s.name);
  t.true(symbolNames.includes('User'));
  t.true(symbolNames.includes('UserService'));
  t.true(symbolNames.includes('validateEmail'));
});

test('chunkByFile - Python file', (t) => {
  const result = chunkByFile(join(FIXTURES_DIR, 'sample.py'), {
    maxTokens: 1024,
    extractSymbols: true
  });

  t.is(result.fileType, 'code');
  t.is(result.language, 'python');
  t.true(result.chunks.length > 0);
  t.true(result.symbols !== undefined);

  const symbolNames = result.symbols!.map((s) => s.name);
  t.true(symbolNames.includes('User'));
  t.true(symbolNames.includes('UserService'));
  t.true(symbolNames.includes('add_user'));
  t.true(symbolNames.includes('get_user'));
  t.true(symbolNames.includes('validate_email'));
});

test('chunkByFile - Markdown file', (t) => {
  const result = chunkByFile(join(FIXTURES_DIR, 'README.md'), {
    maxTokens: 1024
  });

  t.is(result.fileType, 'markdown');
  t.is(result.language, 'markdown');
  t.true(result.sections !== undefined);
  t.true(result.sections!.length > 0);

  const headingSections = result.sections!.filter((s) => s.sectionType === 'heading');
  t.true(headingSections.length > 0);

  const codeSections = result.sections!.filter((s) => s.sectionType === 'code-block');
  t.true(codeSections.length > 0);

  const firstCodeBlock = codeSections[0];
  t.true(firstCodeBlock.language !== undefined);
});

test('chunkByFile - Text file', (t) => {
  const result = chunkByFile(join(FIXTURES_DIR, 'sample.txt'), {
    maxTokens: 512,
    chunkOverlap: 50
  });

  t.is(result.fileType, 'text');
  t.true(result.chunks.length > 0);
  t.true(result.metadata.totalTokens > 0);
});

test('chunkByFile - Non-existent file', (t) => {
  const result = chunkByFile('/non/existent/file.ts');

  t.is(result.fileType, 'error');
  t.is(result.chunks.length, 0);
});

test('chunkByFiles - Multiple files', (t) => {
  const results = chunkByFiles(
    [join(FIXTURES_DIR, 'sample.ts'), join(FIXTURES_DIR, 'sample.py'), join(FIXTURES_DIR, 'README.md')],
    { maxTokens: 1024 }
  );

  t.is(results.length, 3);

  const tsResult = results.find((r) => r.language === 'typescript');
  const pyResult = results.find((r) => r.language === 'python');
  const mdResult = results.find((r) => r.language === 'markdown');

  t.truthy(tsResult);
  t.truthy(pyResult);
  t.truthy(mdResult);

  t.true(tsResult!.chunks.length > 0);
  t.true(pyResult!.chunks.length > 0);
  t.true(mdResult!.sections !== undefined);
});

test('chunkByPath - Directory processing', (t) => {
  const results = chunkByPath(FIXTURES_DIR, {
    maxTokens: 1024
  });

  t.true(results.length >= 4);

  const fileTypes = results.map((r) => r.fileType);
  t.true(fileTypes.includes('code'));
  t.true(fileTypes.includes('markdown'));
  t.true(fileTypes.includes('text'));
});

test('chunkByText - Basic text chunking', (t) => {
  const result = chunkByText(TEXT_CONTENT, {
    maxTokens: 256,
    chunkOverlap: 50
  });

  t.true(result.chunks.length > 0);
  t.true(result.metadata.totalTokens > 0);

  result.chunks.forEach((chunk) => {
    t.true(chunk.content.length > 0);
    t.true(chunk.tokenCount > 0);
    t.true(chunk.startOffset <= chunk.endOffset);
  });
});

test('chunkByText - Small text', (t) => {
  const smallText = 'Hello, world!';
  const result = chunkByText(smallText, {
    maxTokens: 1024
  });

  t.is(result.chunks.length, 1);
  t.is(result.chunks[0].content, smallText);
});

test('chunkByFilesStream - Progress callback', (t) => {
  const summary = chunkByFilesStream(
    [join(FIXTURES_DIR, 'sample.ts'), join(FIXTURES_DIR, 'sample.py'), join(FIXTURES_DIR, 'README.md')],
    { maxTokens: 1024 },
    () => {}
  );

  t.is(summary.totalFiles, 3);
  t.true(summary.successful >= 0);
  t.is(summary.failed + summary.successful, summary.totalFiles);
  t.true(summary.processingTime >= 0);
});

test('chunkByPathStream - Directory stream processing', (t) => {
  const summary = chunkByPathStream(FIXTURES_DIR, { maxTokens: 1024 }, () => {});

  t.true(summary.totalFiles >= 4);
  t.true(summary.successful >= 0);
});

test('Symbol types are correct', (t) => {
  const result = chunkByFile(join(FIXTURES_DIR, 'sample.ts'), {
    extractSymbols: true
  });

  const symbols = result.symbols!;
  const userSymbol = symbols.find((s) => s.name === 'User');
  const userServiceSymbol = symbols.find((s) => s.name === 'UserService');
  const validateEmailSymbol = symbols.find((s) => s.name === 'validateEmail');

  t.is(userSymbol?.symbolType, 'Interface' as SymbolType);
  t.is(userServiceSymbol?.symbolType, 'Class' as SymbolType);
  t.is(validateEmailSymbol?.symbolType, 'Function' as SymbolType);
});

test('Symbol has correct location info', (t) => {
  const result = chunkByFile(join(FIXTURES_DIR, 'sample.ts'), {
    extractSymbols: true
  });

  const symbols = result.symbols!;
  const userSymbol = symbols.find((s) => s.name === 'User');

  t.truthy(userSymbol);
  t.true(userSymbol!.startLine > 0);
  t.true(userSymbol!.endLine >= userSymbol!.startLine);
  t.true(userSymbol!.startColumn >= 0);
  t.true(userSymbol!.endColumn >= 0);
});

test('Edges are extracted correctly', (t) => {
  const result = chunkByFile(join(FIXTURES_DIR, 'sample.ts'), {
    extractSymbols: true,
    extractEdges: true
  });

  t.true(result.edges !== undefined);
});

test('Options default values', (t) => {
  const result = chunkByFile(join(FIXTURES_DIR, 'sample.ts'));

  t.true(result.chunks.length > 0);
  t.true(result.symbols !== undefined);
  t.true(result.edges !== undefined);
});

test('extractSymbols option disabled', (t) => {
  const result = chunkByFile(join(FIXTURES_DIR, 'sample.ts'), {
    extractSymbols: false
  });

  t.true(result.symbols === undefined);
});

test('extractEdges option disabled', (t) => {
  const result = chunkByFile(join(FIXTURES_DIR, 'sample.ts'), {
    extractEdges: false
  });

  t.true(result.edges === undefined);
});

test('Token estimation for Chinese text', (t) => {
  const chineseText = '这是一段中文文本用于测试 token 估算功能';
  const result = chunkByText(chineseText, { maxTokens: 100 });

  t.true(result.chunks.length > 0);
  t.true(result.metadata.totalTokens > 0);
});

test('Token estimation for mixed Chinese-English text', (t) => {
  const mixedText = 'This is English text. 这是中文文本。 More English here.';
  const result = chunkByText(mixedText, { maxTokens: 50 });

  t.true(result.chunks.length > 0);
  t.true(result.metadata.totalTokens > 0);
});

test('Markdown code block language detection', (t) => {
  const result = chunkByFile(join(FIXTURES_DIR, 'README.md'));

  const codeSections = result.sections!.filter((s) => s.sectionType === 'code-block');

  const bashBlock = codeSections.find((s) => s.language === 'bash');
  const tsBlock = codeSections.find((s) => s.language === 'typescript');

  t.truthy(bashBlock);
  t.truthy(tsBlock);
});
