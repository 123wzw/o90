## 1. 架构设计

```mermaid
graph TD
    A["Svelte 前端 UI"] -->|Tauri IPC| B["Rust 后端核心"]
    B --> C["命令处理模块"]
    C --> D["Docker API 调用"]
    C --> E["Node.js 版本管理"]
    C --> F["Python 版本管理"]
    C --> G["系统资源监控"]
    D --> H["Docker Engine"]
    E --> I["nvm / fnm"]
    F --> J["pyenv / conda"]
    G --> K["sysinfo crate"]
```

## 2. 技术描述

### 整体架构
- **前端**：Svelte 4 + TypeScript + Vite + TailwindCSS 3
- **后端**：Rust 1.75+ + Tauri 2.0
- **包管理**：npm 作为前端包管理器，cargo 作为 Rust 包管理器

### 核心依赖
- **Tauri**：桌面应用框架，提供安全的 IPC 通信
- **bollard**：Rust Docker SDK，用于容器管理
- **sysinfo**：系统信息采集库，用于资源监控
- **tokio**：异步运行时，处理并发命令执行
- **serde**：序列化框架，用于前后端数据传输
- **Chart.js**：前端图表库，用于资源监控可视化
- **lucide-svelte**：Svelte 图标库

## 3. 目录结构

```
├── src/                    # Svelte 前端源码
│   ├── components/         # 可复用组件
│   ├── pages/              # 页面组件
│   ├── stores/             # Svelte 状态管理
│   ├── types/              # TypeScript 类型定义
│   ├── utils/              # 工具函数
│   ├── App.svelte          # 根组件
│   └── main.ts             # 入口文件
├── src-tauri/              # Rust 后端源码
│   ├── Cargo.toml          # Rust 依赖配置
│   ├── tauri.conf.json     # Tauri 配置
│   └── src/
│       ├── commands/       # Tauri 命令处理模块
│       │   ├── docker.rs   # Docker 相关命令
│       │   ├── node.rs     # Node.js 版本管理
│       │   ├── python.rs   # Python 版本管理
│       │   └── system.rs   # 系统资源监控
│       ├── models/         # 数据模型定义
│       ├── services/       # 业务逻辑层
│       └── main.rs         # Rust 入口
├── tests/                  # 自动化测试脚本
│   ├── e2e/                # 端到端测试
│   └── shell/              # Shell 测试脚本
├── package.json            # 前端依赖配置
├── tsconfig.json           # TypeScript 配置
├── vite.config.ts          # Vite 配置
└── tailwind.config.js      # TailwindCSS 配置
```

## 4. IPC 命令定义

### 4.1 Docker 相关命令
```typescript
// 获取容器列表
declare function list_containers(): Promise<Container[]>;
// 启动容器
declare function start_container(id: string): Promise<boolean>;
// 停止容器
declare function stop_container(id: string): Promise<boolean>;
// 重启容器
declare function restart_container(id: string): Promise<boolean>;
// 删除容器
declare function remove_container(id: string): Promise<boolean>;
// 获取容器日志
declare function get_container_logs(id: string, tail?: number): Promise<string[]>;
// 获取容器统计信息
declare function get_container_stats(id: string): Promise<ContainerStats>;

interface Container {
  id: string;
  name: string;
  image: string;
  state: 'running' | 'stopped' | 'paused' | 'exited';
  ports: PortMapping[];
  created: number;
}

interface ContainerStats {
  cpu_percent: number;
  memory_usage: number;
  memory_limit: number;
  network_rx: number;
  network_tx: number;
}
```

### 4.2 Node.js 版本管理
```typescript
// 获取已安装 Node 版本列表
declare function list_node_versions(): Promise<NodeVersion[]>;
// 获取当前全局 Node 版本
declare function get_current_node_version(): Promise<string>;
// 切换 Node 版本
declare function switch_node_version(version: string): Promise<boolean>;
// 安装 Node 版本
declare function install_node_version(version: string): Promise<boolean>;

interface NodeVersion {
  version: string;
  is_default: boolean;
  is_current: boolean;
  path: string;
}
```

### 4.3 Python 版本管理
```typescript
// 获取已安装 Python 版本列表
declare function list_python_versions(): Promise<PythonVersion[]>;
// 获取当前全局 Python 版本
declare function get_current_python_version(): Promise<string>;
// 切换 Python 版本
declare function switch_python_version(version: string): Promise<boolean>;
// 安装 Python 版本
declare function install_python_version(version: string): Promise<boolean>;

interface PythonVersion {
  version: string;
  is_default: boolean;
  is_current: boolean;
  path: string;
}
```

### 4.4 系统资源监控
```typescript
// 获取系统资源使用情况
declare function get_system_stats(): Promise<SystemStats>;

interface SystemStats {
  cpu_usage: number;
  memory_total: number;
  memory_used: number;
  memory_free: number;
  disk_total: number;
  disk_used: number;
  disk_free: number;
  load_average: [number, number, number];
}
```

## 5. 数据模型

### 5.1 Rust 数据模型
```rust
// src-tauri/src/models/container.rs
#[derive(Debug, Serialize, Deserialize)]
pub struct Container {
    pub id: String,
    pub name: String,
    pub image: String,
    pub state: String,
    pub ports: Vec<PortMapping>,
    pub created: i64,
}

// src-tauri/src/models/system.rs
#[derive(Debug, Serialize, Deserialize)]
pub struct SystemStats {
    pub cpu_usage: f32,
    pub memory_total: u64,
    pub memory_used: u64,
    pub memory_free: u64,
    pub disk_total: u64,
    pub disk_used: u64,
    pub disk_free: u64,
    pub load_average: [f32; 3],
}
```

## 6. 路由定义
| 路由 | 页面 | 功能 |
|------|------|------|
| / | 仪表盘 | 概览状态、快捷操作 |
| /containers | 容器管理 | 容器列表、操作管理 |
| /versions/node | Node 版本管理 | Node 版本切换 |
| /versions/python | Python 版本管理 | Python 版本切换 |
| /monitor | 资源监控 | 实时资源图表 |

## 7. 测试策略

### 7.1 Rust 后端测试
- 单元测试：命令处理模块、数据模型序列化
- 集成测试：Docker API 调用、版本管理命令执行

### 7.2 前端测试
- 组件测试：使用 Vitest 测试 Svelte 组件
- E2E 测试：使用 Playwright 测试完整流程

### 7.3 Shell 自动化测试
- 环境检测脚本：验证 Docker、Node、Python 是否安装
- 命令执行脚本：测试各项功能命令的执行结果
- 回归测试脚本：一键运行所有测试用例
