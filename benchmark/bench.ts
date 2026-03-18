import { Bench } from 'tinybench';
import { writeFileSync, mkdirSync, rmSync, existsSync } from 'fs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';
import { chunkByFile, chunkByFiles, chunkByPath, chunkByText, chunkByFilesStream } from '../index.js';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);
const BENCH_DIR = join(__dirname, 'fixtures');

const LARGE_TS_CODE = `export interface User {
  id: number;
  name: string;
  email: string;
  createdAt: Date;
  updatedAt: Date;
  profile?: UserProfile;
  settings?: UserSettings;
  roles: Role[];
  permissions: Permission[];
}

export interface UserProfile {
  avatar: string;
  bio: string;
  location: string;
  website: string;
  social: SocialLinks;
}

export interface SocialLinks {
  twitter?: string;
  github?: string;
  linkedin?: string;
}

export interface UserSettings {
  theme: 'light' | 'dark' | 'auto';
  language: string;
  notifications: NotificationSettings;
  privacy: PrivacySettings;
}

export interface NotificationSettings {
  email: boolean;
  push: boolean;
  sms: boolean;
  frequency: 'instant' | 'daily' | 'weekly';
}

export interface PrivacySettings {
  profileVisibility: 'public' | 'private' | 'friends';
  showEmail: boolean;
  showLocation: boolean;
}

export interface Role {
  id: string;
  name: string;
  permissions: Permission[];
  createdAt: Date;
}

export interface Permission {
  id: string;
  name: string;
  resource: string;
  action: 'create' | 'read' | 'update' | 'delete' | 'manage';
}

export class UserService {
  private users: Map<string, User> = new Map();
  private roles: Map<string, Role> = new Map();
  private permissions: Map<string, Permission> = new Map();

  constructor() {
    this.initializeDefaultRoles();
    this.initializeDefaultPermissions();
  }

  private initializeDefaultRoles(): void {
    const adminRole: Role = {
      id: 'role-admin',
      name: 'Administrator',
      permissions: [],
      createdAt: new Date(),
    };
    const userRole: Role = {
      id: 'role-user',
      name: 'User',
      permissions: [],
      createdAt: new Date(),
    };
    this.roles.set(adminRole.id, adminRole);
    this.roles.set(userRole.id, userRole);
  }

  private initializeDefaultPermissions(): void {
    const permissions: Permission[] = [
      { id: 'perm-users-read', name: 'Read Users', resource: 'users', action: 'read' },
      { id: 'perm-users-create', name: 'Create Users', resource: 'users', action: 'create' },
      { id: 'perm-users-update', name: 'Update Users', resource: 'users', action: 'update' },
      { id: 'perm-users-delete', name: 'Delete Users', resource: 'users', action: 'delete' },
      { id: 'perm-users-manage', name: 'Manage Users', resource: 'users', action: 'manage' },
    ];
    permissions.forEach((p) => this.permissions.set(p.id, p));
  }

  async createUser(data: Omit<User, 'id' | 'createdAt' | 'updatedAt'>): Promise<User> {
    const id = crypto.randomUUID();
    const now = new Date();
    const user: User = {
      ...data,
      id,
      createdAt: now,
      updatedAt: now,
    };
    this.users.set(id, user);
    return user;
  }

  async getUser(id: string): Promise<User | undefined> {
    return this.users.get(id);
  }

  async updateUser(id: string, data: Partial<User>): Promise<User | undefined> {
    const user = this.users.get(id);
    if (!user) return undefined;
    const updated = { ...user, ...data, updatedAt: new Date() };
    this.users.set(id, updated);
    return updated;
  }

  async deleteUser(id: string): Promise<boolean> {
    return this.users.delete(id);
  }

  async listUsers(options?: { limit?: number; offset?: number }): Promise<User[]> {
    const all = Array.from(this.users.values());
    const offset = options?.offset ?? 0;
    const limit = options?.limit ?? all.length;
    return all.slice(offset, offset + limit);
  }

  async findByEmail(email: string): Promise<User | undefined> {
    return Array.from(this.users.values()).find((u) => u.email === email);
  }

  async assignRole(userId: string, roleId: string): Promise<boolean> {
    const user = this.users.get(userId);
    const role = this.roles.get(roleId);
    if (!user || !role) return false;
    if (!user.roles.find((r) => r.id === roleId)) {
      user.roles.push(role);
      user.updatedAt = new Date();
    }
    return true;
  }

  async revokeRole(userId: string, roleId: string): Promise<boolean> {
    const user = this.users.get(userId);
    if (!user) return false;
    const index = user.roles.findIndex((r) => r.id === roleId);
    if (index === -1) return false;
    user.roles.splice(index, 1);
    user.updatedAt = new Date();
    return true;
  }
}

export function validateEmail(email: string): boolean {
  return /^[^\\s@]+@[^\\s@]+\\.[^\\s@]+$/.test(email);
}

export function validatePassword(password: string): { valid: boolean; errors: string[] } {
  const errors: string[] = [];
  if (password.length < 8) errors.push('Password must be at least 8 characters');
  if (!/[A-Z]/.test(password)) errors.push('Password must contain an uppercase letter');
  if (!/[a-z]/.test(password)) errors.push('Password must contain a lowercase letter');
  if (!/[0-9]/.test(password)) errors.push('Password must contain a number');
  if (!/[!@#$%^&*]/.test(password)) errors.push('Password must contain a special character');
  return { valid: errors.length === 0, errors };
}

export function generateRandomUser(): Omit<User, 'id' | 'createdAt' | 'updatedAt'> {
  const names = ['Alice', 'Bob', 'Charlie', 'Diana', 'Eve', 'Frank', 'Grace', 'Henry'];
  const domains = ['example.com', 'test.org', 'demo.io', 'sample.net'];
  const name = names[Math.floor(Math.random() * names.length)];
  const domain = domains[Math.floor(Math.random() * domains.length)];
  return {
    name,
    email: \`\${name.toLowerCase()}@\${domain}\`,
    roles: [],
    permissions: [],
  };
}

export const DEFAULT_USER_SETTINGS: UserSettings = {
  theme: 'auto',
  language: 'en',
  notifications: {
    email: true,
    push: true,
    sms: false,
    frequency: 'instant',
  },
  privacy: {
    profileVisibility: 'public',
    showEmail: false,
    showLocation: true,
  },
};
`;

const LARGE_PY_CODE = `from dataclasses import dataclass, field
from typing import List, Optional, Dict, Any
from datetime import datetime
from enum import Enum
import uuid
import re

class Theme(str, Enum):
    LIGHT = "light"
    DARK = "dark"
    AUTO = "auto"

class Visibility(str, Enum):
    PUBLIC = "public"
    PRIVATE = "private"
    FRIENDS = "friends"

class Action(str, Enum):
    CREATE = "create"
    READ = "read"
    UPDATE = "update"
    DELETE = "delete"
    MANAGE = "manage"

@dataclass
class Permission:
    id: str
    name: str
    resource: str
    action: Action

@dataclass
class Role:
    id: str
    name: str
    permissions: List[Permission] = field(default_factory=list)
    created_at: datetime = field(default_factory=datetime.now)

@dataclass
class SocialLinks:
    twitter: Optional[str] = None
    github: Optional[str] = None
    linkedin: Optional[str] = None

@dataclass
class NotificationSettings:
    email: bool = True
    push: bool = True
    sms: bool = False
    frequency: str = "instant"

@dataclass
class PrivacySettings:
    profile_visibility: Visibility = Visibility.PUBLIC
    show_email: bool = False
    show_location: bool = True

@dataclass
class UserSettings:
    theme: Theme = Theme.AUTO
    language: str = "en"
    notifications: NotificationSettings = field(default_factory=NotificationSettings)
    privacy: PrivacySettings = field(default_factory=PrivacySettings)

@dataclass
class UserProfile:
    avatar: str = ""
    bio: str = ""
    location: str = ""
    website: str = ""
    social: SocialLinks = field(default_factory=SocialLinks)

@dataclass
class User:
    id: str = field(default_factory=lambda: str(uuid.uuid4()))
    name: str = ""
    email: str = ""
    created_at: datetime = field(default_factory=datetime.now)
    updated_at: datetime = field(default_factory=datetime.now)
    profile: Optional[UserProfile] = None
    settings: Optional[UserSettings] = None
    roles: List[Role] = field(default_factory=list)
    permissions: List[Permission] = field(default_factory=list)

class UserService:
    def __init__(self):
        self.users: Dict[str, User] = {}
        self.roles: Dict[str, Role] = {}
        self.permissions: Dict[str, Permission] = {}
        self._initialize_defaults()

    def _initialize_defaults(self) -> None:
        admin_role = Role(
            id="role-admin",
            name="Administrator",
            permissions=[],
        )
        user_role = Role(
            id="role-user",
            name="User",
            permissions=[],
        )
        self.roles[admin_role.id] = admin_role
        self.roles[user_role.id] = user_role

        default_permissions = [
            Permission(id="perm-users-read", name="Read Users", resource="users", action=Action.READ),
            Permission(id="perm-users-create", name="Create Users", resource="users", action=Action.CREATE),
            Permission(id="perm-users-update", name="Update Users", resource="users", action=Action.UPDATE),
            Permission(id="perm-users-delete", name="Delete Users", resource="users", action=Action.DELETE),
        ]
        for perm in default_permissions:
            self.permissions[perm.id] = perm

    async def create_user(self, name: str, email: str) -> User:
        user = User(name=name, email=email)
        self.users[user.id] = user
        return user

    async def get_user(self, user_id: str) -> Optional[User]:
        return self.users.get(user_id)

    async def update_user(self, user_id: str, **kwargs: Any) -> Optional[User]:
        user = self.users.get(user_id)
        if not user:
            return None
        for key, value in kwargs.items():
            if hasattr(user, key):
                setattr(user, key, value)
        user.updated_at = datetime.now()
        return user

    async def delete_user(self, user_id: str) -> bool:
        return self.users.pop(user_id, None) is not None

    async def list_users(self, limit: Optional[int] = None, offset: int = 0) -> List[User]:
        users = list(self.users.values())
        if limit:
            return users[offset:offset + limit]
        return users[offset:]

    async def find_by_email(self, email: str) -> Optional[User]:
        for user in self.users.values():
            if user.email == email:
                return user
        return None

    async def assign_role(self, user_id: str, role_id: str) -> bool:
        user = self.users.get(user_id)
        role = self.roles.get(role_id)
        if not user or not role:
            return False
        if role not in user.roles:
            user.roles.append(role)
            user.updated_at = datetime.now()
        return True

    async def revoke_role(self, user_id: str, role_id: str) -> bool:
        user = self.users.get(user_id)
        if not user:
            return False
        for i, role in enumerate(user.roles):
            if role.id == role_id:
                user.roles.pop(i)
                user.updated_at = datetime.now()
                return True
        return False

def validate_email(email: str) -> bool:
    pattern = r'^[^\\s@]+@[^\\s@]+\\.[^\\s@]+$'
    return bool(re.match(pattern, email))

def validate_password(password: str) -> dict:
    errors = []
    if len(password) < 8:
        errors.append("Password must be at least 8 characters")
    if not re.search(r'[A-Z]', password):
        errors.append("Password must contain an uppercase letter")
    if not re.search(r'[a-z]', password):
        errors.append("Password must contain a lowercase letter")
    if not re.search(r'[0-9]', password):
        errors.append("Password must contain a number")
    if not re.search(r'[!@#$%^&*]', password):
        errors.append("Password must contain a special character")
    return {"valid": len(errors) == 0, "errors": errors}

def generate_random_user() -> dict:
    import random
    names = ["Alice", "Bob", "Charlie", "Diana", "Eve", "Frank", "Grace", "Henry"]
    domains = ["example.com", "test.org", "demo.io", "sample.net"]
    name = random.choice(names)
    domain = random.choice(domains)
    return {
        "name": name,
        "email": f"{name.lower()}@{domain}",
    }

DEFAULT_USER_SETTINGS = UserSettings()
`;

const LARGE_MARKDOWN = `# API Documentation

## Overview

This document provides comprehensive documentation for the User Management API.

## Authentication

All API endpoints require authentication via Bearer token.

\`\`\`typescript
const response = await fetch('/api/users', {
  headers: {
    'Authorization': 'Bearer <token>',
    'Content-Type': 'application/json',
  },
});
\`\`\`

## Endpoints

### Users

#### List Users

\`\`\`http
GET /api/users
\`\`\`

Query Parameters:
- \`limit\` - Maximum number of results (default: 20)
- \`offset\` - Number of results to skip (default: 0)
- \`sort\` - Sort field (default: createdAt)
- \`order\` - Sort order (asc/desc, default: desc)

Response:
\`\`\`json
{
  "data": [
    {
      "id": "user-123",
      "name": "Alice",
      "email": "alice@example.com",
      "createdAt": "2024-01-01T00:00:00Z"
    }
  ],
  "pagination": {
    "total": 100,
    "limit": 20,
    "offset": 0
  }
}
\`\`\`

#### Create User

\`\`\`http
POST /api/users
\`\`\`

Request Body:
\`\`\`json
{
  "name": "Alice",
  "email": "alice@example.com",
  "password": "securepassword123"
}
\`\`\`

Response:
\`\`\`json
{
  "id": "user-123",
  "name": "Alice",
  "email": "alice@example.com",
  "createdAt": "2024-01-01T00:00:00Z"
}
\`\`\`

#### Get User

\`\`\`http
GET /api/users/:id
\`\`\`

Response:
\`\`\`json
{
  "id": "user-123",
  "name": "Alice",
  "email": "alice@example.com",
  "profile": {
    "avatar": "https://example.com/avatar.png",
    "bio": "Software developer",
    "location": "San Francisco"
  },
  "settings": {
    "theme": "dark",
    "language": "en"
  },
  "roles": [
    {
      "id": "role-admin",
      "name": "Administrator"
    }
  ]
}
\`\`\`

#### Update User

\`\`\`http
PATCH /api/users/:id
\`\`\`

Request Body:
\`\`\`json
{
  "name": "Alice Updated",
  "profile": {
    "bio": "Updated bio"
  }
}
\`\`\`

#### Delete User

\`\`\`http
DELETE /api/users/:id
\`\`\`

### Roles

#### List Roles

\`\`\`http
GET /api/roles
\`\`\`

#### Assign Role

\`\`\`http
POST /api/users/:userId/roles
\`\`\`

Request Body:
\`\`\`json
{
  "roleId": "role-admin"
}
\`\`\`

### Permissions

#### List Permissions

\`\`\`http
GET /api/permissions
\`\`\`

## Error Handling

All errors follow this format:

\`\`\`json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Invalid email format",
    "details": {
      "field": "email",
      "value": "invalid-email"
    }
  }
}
\`\`\`

## Rate Limiting

API requests are rate limited to 100 requests per minute per user.

Headers:
- \`X-RateLimit-Limit\` - Maximum requests per window
- \`X-RateLimit-Remaining\` - Remaining requests in current window
- \`X-RateLimit-Reset\` - Unix timestamp when the window resets

## Pagination

List endpoints support cursor-based pagination:

\`\`\`http
GET /api/users?cursor=abc123&limit=20
\`\`\`

Response includes:
\`\`\`json
{
  "nextCursor": "def456",
  "hasMore": true
}
\`\`\`

## Webhooks

### Events

- \`user.created\` - New user created
- \`user.updated\` - User profile updated
- \`user.deleted\` - User deleted
- \`role.assigned\` - Role assigned to user
- \`role.revoked\` - Role revoked from user

### Payload Format

\`\`\`json
{
  "event": "user.created",
  "timestamp": "2024-01-01T00:00:00Z",
  "data": {
    "id": "user-123",
    "name": "Alice"
  }
}
\`\`\`

## SDK Examples

### JavaScript/TypeScript

\`\`\`typescript
import { UserClient } from '@example/user-sdk';

const client = new UserClient({
  apiKey: 'your-api-key',
  baseUrl: 'https://api.example.com',
});

const user = await client.users.create({
  name: 'Alice',
  email: 'alice@example.com',
});
\`\`\`

### Python

\`\`\`python
from user_sdk import UserClient

client = UserClient(
    api_key='your-api-key',
    base_url='https://api.example.com'
)

user = client.users.create(
    name='Alice',
    email='alice@example.com'
)
\`\`\`

## Changelog

### v2.0.0 (2024-01-01)

- Added role-based access control
- Added webhook support
- Improved pagination with cursor-based approach
- Breaking: Removed legacy \`/v1\` endpoints

### v1.5.0 (2023-06-01)

- Added user settings API
- Added profile management
- Performance improvements

### v1.0.0 (2023-01-01)

- Initial release
- Basic user CRUD operations
- Email/password authentication
`;

const LARGE_TEXT = `Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.

Sed ut perspiciatis unde omnis iste natus error sit voluptatem accusantium doloremque laudantium, totam rem aperiam, eaque ipsa quae ab illo inventore veritatis et quasi architecto beatae vitae dicta sunt explicabo. Nemo enim ipsam voluptatem quia voluptas sit aspernatur aut odit aut fugit, sed quia consequuntur magni dolores eos qui ratione voluptatem sequi nesciunt.

Neque porro quisquam est, qui dolorem ipsum quia dolor sit amet, consectetur, adipisci velit, sed quia non numquam eius modi tempora incidunt ut labore et dolore magnam aliquam quaerat voluptatem. Ut enim ad minima veniam, quis nostrum exercitationem ullam corporis suscipit laboriosam, nisi ut aliquid ex ea commodi consequatur.

Quis autem vel eum iure reprehenderit qui in ea voluptate velit esse quam nihil molestiae consequatur, vel illum qui dolorem eum fugiat quo voluptas nulla pariatur? At vero eos et accusamus et iusto odio dignissimos ducimus qui blanditiis praesentium voluptatum deleniti atque corrupti quos dolores et quas molestias excepturi sint occaecati cupiditate non provident.

这是一段中文测试文本，用于测试中文文本的分块性能。中文文本的处理与英文文本有所不同，因为中文没有空格分隔单词。通常需要使用分词算法来识别词语边界。中英文混合文本也是常见的情况，比如技术文档中经常包含英文术语和代码片段。

这种情况下，需要考虑不同语言的 token 估算方式。对于中文文本，我们使用字符级别的处理方式，每个汉字大约相当于 1.5 个 token。对于英文文本，我们使用单词级别的处理方式，每个单词大约相当于 0.25 个 token。

混合文本的处理需要同时考虑中英文的特点，确保分块结果的一致性和准确性。在实际应用中，还需要考虑标点符号、数字、特殊字符等因素对 token 计算的影响。

性能测试的目的是评估系统在不同负载下的响应时间和吞吐量。通过基准测试，我们可以识别系统的性能瓶颈，并采取相应的优化措施。常见的性能指标包括：响应时间、吞吐量、并发用户数、错误率等。

响应时间是指从发送请求到收到响应的时间间隔。吞吐量是指单位时间内处理的请求数量。并发用户数是指同时访问系统的用户数量。错误率是指请求失败的比例。

在进行性能测试时，需要考虑测试环境的配置、测试数据的准备、测试场景的设计等因素。测试环境应该尽可能接近生产环境，以确保测试结果的准确性。测试数据应该具有代表性，能够反映真实的使用场景。测试场景应该覆盖常见的使用模式，包括正常情况和异常情况。
`;

function setupBenchmarkFiles() {
  if (!existsSync(BENCH_DIR)) {
    mkdirSync(BENCH_DIR, { recursive: true });
  }

  writeFileSync(join(BENCH_DIR, 'large.ts'), LARGE_TS_CODE);
  writeFileSync(join(BENCH_DIR, 'large.py'), LARGE_PY_CODE);
  writeFileSync(join(BENCH_DIR, 'large.md'), LARGE_MARKDOWN);
  writeFileSync(join(BENCH_DIR, 'large.txt'), LARGE_TEXT);

  for (let i = 0; i < 10; i++) {
    writeFileSync(join(BENCH_DIR, `file_${i}.ts`), LARGE_TS_CODE.slice(0, 2000));
    writeFileSync(join(BENCH_DIR, `file_${i}.py`), LARGE_PY_CODE.slice(0, 2000));
  }
}

function cleanupBenchmarkFiles() {
  if (existsSync(BENCH_DIR)) {
    rmSync(BENCH_DIR, { recursive: true, force: true });
  }
}

console.log('Setting up benchmark fixtures...');
setupBenchmarkFiles();

const bench = new Bench({
  time: 1000,
  iterations: 100
});

bench
  .add('chunkByFile - TypeScript (large)', () => {
    chunkByFile(join(BENCH_DIR, 'large.ts'), { maxTokens: 1024, extractSymbols: true });
  })
  .add('chunkByFile - Python (large)', () => {
    chunkByFile(join(BENCH_DIR, 'large.py'), { maxTokens: 1024, extractSymbols: true });
  })
  .add('chunkByFile - Markdown (large)', () => {
    chunkByFile(join(BENCH_DIR, 'large.md'), { maxTokens: 1024 });
  })
  .add('chunkByFile - Text (large)', () => {
    chunkByFile(join(BENCH_DIR, 'large.txt'), { maxTokens: 1024 });
  })
  .add('chunkByFile - TypeScript (no symbols)', () => {
    chunkByFile(join(BENCH_DIR, 'large.ts'), { maxTokens: 1024, extractSymbols: false });
  })
  .add('chunkByText - Large text', () => {
    chunkByText(LARGE_TEXT, { maxTokens: 512 });
  })
  .add('chunkByText - Small text', () => {
    chunkByText('Hello, world! This is a test.', { maxTokens: 1024 });
  });

const parallelBench = new Bench({
  time: 2000,
  iterations: 50
});

parallelBench
  .add('chunkByFiles - 10 files', () => {
    const files: string[] = [];
    for (let i = 0; i < 10; i++) {
      files.push(join(BENCH_DIR, `file_${i}.ts`));
    }
    chunkByFiles(files, { maxTokens: 1024, extractSymbols: true });
  })
  .add('chunkByFiles - 20 files', () => {
    const files: string[] = [];
    for (let i = 0; i < 10; i++) {
      files.push(join(BENCH_DIR, `file_${i}.ts`));
      files.push(join(BENCH_DIR, `file_${i}.py`));
    }
    chunkByFiles(files, { maxTokens: 1024, extractSymbols: true });
  })
  .add('chunkByPath - Benchmark directory', () => {
    chunkByPath(BENCH_DIR, { maxTokens: 1024, extractSymbols: true });
  });

const streamBench = new Bench({
  time: 2000,
  iterations: 50
});

streamBench
  .add('chunkByFilesStream - 10 files', () => {
    const files: string[] = [];
    for (let i = 0; i < 10; i++) {
      files.push(join(BENCH_DIR, `file_${i}.ts`));
    }
    chunkByFilesStream(files, { maxTokens: 1024 }, () => {});
  })
  .add('chunkByFilesStream - 20 files', () => {
    const files: string[] = [];
    for (let i = 0; i < 10; i++) {
      files.push(join(BENCH_DIR, `file_${i}.ts`));
      files.push(join(BENCH_DIR, `file_${i}.py`));
    }
    chunkByFilesStream(files, { maxTokens: 1024 }, () => {});
  });

console.log('\n=== Single File Processing ===\n');
await bench.run();
console.table(bench.table());

console.log('\n=== Parallel Processing ===\n');
await parallelBench.run();
console.table(parallelBench.table());

console.log('\n=== Stream Processing ===\n');
await streamBench.run();
console.table(streamBench.table());

console.log('\nCleaning up benchmark fixtures...');
cleanupBenchmarkFiles();
console.log('Done!');
