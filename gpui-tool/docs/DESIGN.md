# gui_tool 模块拆解与迁移方案

> 设计日期：2026-11-11
> 目标：将 gui_tool 从 iced 迁移到 gpui-kit，保持功能完整

## 一、gui_tool 模块全景

```
gui_tool/src/
├── main.rs              # 入口：调用 ui::run()
├── ui.rs                # UI 层入口：iced application 定义
├── features.rs          # 功能模块注册
├── settings.rs          # 设置持久化
├── service/
│   └── document.rs      # 文档服务
├── theme/
│   ├── theme_id.rs      # 主题标识
│   ├── styles.rs        # ThemeStyles trait
│   ├── tokens.rs        # 设计令牌
│   ├── kit.rs           # iced-kit 适配器
│   ├── native.rs        # 兼容层
│   ├── source.rs        # ThemeSource trait
│   └── adapters.rs      # iced_aw 适配
├── ui/
│   ├── app.rs           # App 状态 + update/view
│   ├── state.rs         # UiState
│   └── widgets/
│       ├── menu.rs      # 菜单入口
│       ├── menu/        # 菜单实现
│       ├── toast.rs     # Toast 通知
│       └── ...
└── features/
    ├── theme.rs         # 主题工具函数
    ├── json_fmt/        # JSON 格式化
    ├── net_port_scan/   # 端口扫描
    ├── net_capture/     # 网络抓包
    ├── ui_libs/         # 组件库展示
    ├── pyramid_3d/      # 3D 金字塔
    ├── music_wave/      # 音乐波形
    └── prompt_gen/      # 提示词生成
```

## 二、gpui-tool 目标目录结构

```
gpui-tool/src/
├── main.rs              # 入口：启动 gpui-kit 应用
├── app.rs               # 应用根组件（Render trait）
├── theme/               # 主题系统（适配 gpui-kit）
│   ├── theme_id.rs      # 主题标识（保留，解耦 iced）
│   ├── tokens.rs        # 设计令牌（重写，使用 gpui-kit 类型）
│   └── styles.rs        # 样式策略（重写，基于 gpui-kit）
├── settings.rs          # 设置持久化（保留，移除 iced 依赖）
├── service/
│   └── document.rs      # 文档服务（保留，无 UI 依赖）
├── features/
│   ├── json_fmt/        # JSON 格式化
│   │   ├── mod.rs
│   │   ├── state.rs     # 状态（原 update.rs）
│   │   └── view.rs      # 视图（重写为 Render）
│   ├── net_port_scan/   # 端口扫描
│   ├── net_capture/     # 网络抓包
│   ├── ui_libs/         # 组件库展示
│   ├── pyramid_3d/      # 3D 金字塔
│   ├── music_wave/      # 音乐波形
│   └── prompt_gen/      # 提示词生成
└── widgets/              # 自定义组件
    ├── menu.rs           # 菜单（使用 gpui-kit Menu）
    ├── toast.rs          # Toast（使用 gpui-kit Toast）
    └── layout.rs         # 布局辅助
```

## 三、迁移策略：按依赖深度分层

### 第 0 层：零 UI 依赖模块（直接复制）
- `settings.rs` — 纯数据 + 文件 IO
- `service/document.rs` — 纯 trait + 文件 IO
- `features/prompt_gen/model.rs` — 纯数据结构
- `features/prompt_gen/storage.rs` — 纯文件 IO
- `features/prompt_gen/template.rs` — 纯字符串处理

### 第 1 层：主题抽象层（重写适配 gpui-kit）
- `theme/theme_id.rs` — 保留结构，移除 iced::Theme 映射
- `theme/tokens.rs` — 重写，使用 gpui-kit 颜色/间距/字体类型
- `theme/styles.rs` — 重写 ThemeStyles trait，基于 gpui-kit

### 第 2 层：简单 UI 功能（逐个重写 view）
- `features/json_fmt` — 按钮 + 文本编辑 + Toast
- `features/prompt_gen` — 表单 + 列表 + 预览

### 第 3 层：网络功能（保留业务逻辑，重写 UI）
- `features/net_port_scan` — 表格 + 进度 + 输入
- `features/net_capture` — 日志列表 + 控制按钮

### 第 4 层：复杂 UI 功能
- `features/ui_libs` — 组件展示（大量组件映射）
- `widgets/menu` — 菜单系统（使用 gpui-kit Menu）

### 第 5 层：Shader/Canvas 功能
- `features/pyramid_3d` — 3D 渲染（gpui canvas/wgpu）
- `features/music_wave` — 音频可视化（gpui canvas/wgpu）

## 四、实施路径

```
Phase 0: 项目初始化 ✅
  └── 创建项目、写入文档

Phase 1: 第 0 层迁移
  ├── 1a: 复制 settings.rs
  ├── 1b: 复制 service/document.rs
  └── 1c: 复制 prompt_gen 数据模型

Phase 2: 第 1 层迁移
  ├── 2a: 重写 theme_id.rs
  ├── 2b: 重写 tokens.rs
  └── 2c: 重写 styles.rs

Phase 3: 应用骨架
  ├── 3a: 编写 main.rs（gpui-kit 启动）
  ├── 3b: 编写 app.rs（根组件 + 标签页切换）
  └── 3c: 实现菜单导航

Phase 4: 第 2 层迁移
  ├── 4a: 迁移 json_fmt
  └── 4b: 迁移 prompt_gen

Phase 5: 第 3 层迁移
  ├── 5a: 迁移 net_port_scan
  └── 5b: 迁移 net_capture

Phase 6: 第 4 层迁移
  └── 6a: 迁移 ui_libs

Phase 7: 第 5 层迁移
  ├── 7a: 迁移 pyramid_3d
  └── 7b: 迁移 music_wave

Phase 8: 验证与清理
  ├── 8a: cargo check
  ├── 8b: cargo test
  └── 8c: 功能验证
```

## 五、风险点

| 风险 | 等级 | 缓解措施 |
|:--|:--|:--|
| gpui-kit API 不稳定 | 中 | 锁定 0.9.1 版本 |
| Shader 迁移复杂 | 高 | 最后处理，必要时降级为纯色 |
| iced_aw 组件无直接替代 | 中 | 使用 gpui-kit 组合实现 |
| 编译时间长 | 低 | 增量编译，优先 cargo check |
| Windows DirectX 依赖 | 低 | 文档记录环境要求 |
