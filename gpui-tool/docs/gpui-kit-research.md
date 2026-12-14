# gpui-kit 调研报告

> 调研时间：2026-11-11
> 目的：为 gui_tool 从 iced → gpui-kit 迁移提供技术依据

## 一、项目概览

| 维度 | 信息 |
|:--|:--|
| 全称 | GPUI Kit（原名 GPUI Component） |
| 作者 | Longbridge（长桥证券） |
| 仓库 | github.com/longbridge/gpui-kit |
| 许可 | Apache-2.0 |
| Stars | ~20.1K（2026-11），Rust 生态 #5 |
| 当前版本 | 0.9.1（crates.io） |
| 启动时间 | 2024 年 6 月 |
| 定位 | Rust 桌面应用框架，基于 Zed 的 GPUI 渲染引擎 |

## 二、架构分层

```
gpui-kit          ← 应用唯一依赖，重导出所有子层
├── gpui-base     ← 无样式行为、状态管理、基础设施（类比 shadcn Base UI）
├── gpui-component ← 完整样式 UI 系统（类比 shadcn styled components）
└── gpui-shell    ← 可选 JS 扩展运行时（类比 VS Code Extension Host）
```

底层渲染引擎是 GPUI（Zed 编辑器团队开发），gpui-kit 通过 `gpui-pre` crate 固定 GPUI 快照版本。

## 三、核心能力矩阵

| 能力 | 成熟度 | 说明 |
|:--|:--|:--|
| 75+ 组件/原语 | 🟢 Stable | Button、Input、Table、Dialog、Menu、Tabs、Tooltip、ContextMenu 等 |
| GPU 加速渲染 | 🟢 Stable | Metal(macOS) / DirectX 11(Windows) / wgpu(Linux)，目标 120FPS |
| 跨平台 | 🟢 Stable | macOS / Windows / Linux 三端原生 |
| WebAssembly | 🟡 Experimental | 组件可在浏览器运行，但仅用于组件展示 |
| AccessKit 无障碍 | 🟢 Stable | 完整无障碍行为支持 |
| UI 集成测试 | 🟢 Stable | 内置测试框架 |
| 数据表格 | 🟢 Stable | 虚拟化表格/列表 |
| 图表 | 🟢 Stable | 内置图表组件 |
| 代码编辑器 | 🟢 Stable | 基于 tree-sitter 的高性能代码编辑 |
| JS 扩展 (gpui-shell) | 🟡 Beta | JS 脚本扩展 Rust 应用，热重载 |

## 四、设计哲学

1. **严格分层**：gpui-base（行为+状态）→ gpui-component（样式），禁止跨层依赖
2. **命名规范**：组件名即文件名，每个组件一个目录
3. **零样式原语**：base 层提供完整无障碍行为 + 100% 视觉所有权
4. **组合优于配置**：通过组合已有组件构建新组件
5. **类型安全**：所有交互通过强类型 API

## 五、与 Web 生态类比

| GPUI Kit 生态 | Web 生态 |
|:--|:--|
| GPUI | HTML + Tailwind CSS |
| gpui-base | Base UI (Radix) |
| gpui-component | shadcn/ui styled components |
| gpui-shell | VS Code Extension Host |

## 六、快速上手

```toml
[dependencies]
gpui-kit = "0.9.1"
```

```rust
use gpui_kit::prelude::*;

struct HelloWorld;
impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().v_flex().gap_2().items_center().child("Hello, World!")
    }
}

fn main() {
    App::new().run(|cx: &mut AppContext| {
        cx.open_window(WindowOptions::default(), |_, cx| cx.new_view(|_| HelloWorld)).unwrap();
    });
}
```

## 七、关键约束

1. GPUI 版本锁定：gpui-kit 固定 GPUI 快照，不可独立升级
2. crates.io GPUI 过期：官方 gpui crate 停在 0.2.2，必须通过 gpui-kit 使用
3. Windows 依赖：需安装 DirectX 11 运行时
4. Linux 依赖：需 libx11-dev、libwayland-dev 等系统库
5. WASM 非生产：浏览器运行仅用于组件展示

## 八、文档资源

| 资源 | 地址 | 状态 |
|:--|:--|:--|
| 官网 | gpui-kit.com | ✅ 可访问 |
| 中文文档 | gpui-kit.com/zh-CN/docs.md | ✅ 完整 |
| API 参考 | docs.rs/gpui-kit | ✅ 自动生成 |
| 编码指南 | gpui-kit.com/coding-guides.md | ✅ 完整 |
| 设计指南 | gpui-kit.com/design-guides.md | ✅ 完整 |
| Shell API | gpui-kit.com/zh-CN/shell/api.md | ✅ 完整 |
