# gpui-tool 开发进度

> 目标：用 gpui-kit 重写 gui_tool，替换 iced
> 开始时间：2026-11-11
> 难度：极难（EXTREME）
> 执行模式：全自动 — 自拆解、自完成、自验证

## 总体进度

- [x] Phase 0：项目初始化与文档 ✅
- [ ] Phase 1：核心基础设施迁移（theme、settings、services）
- [ ] Phase 2：简单功能迁移（json_fmt）
- [ ] Phase 3：网络功能迁移（net_port_scan、net_capture）
- [ ] Phase 4：UI 组件库迁移（ui_libs）
- [ ] Phase 5：Shader 功能迁移（pyramid_3d、music_wave）
- [ ] Phase 6：AI 工具迁移（prompt_gen）
- [ ] Phase 7：菜单与导航系统
- [ ] Phase 8：最终验证与清理

---

## Phase 0：项目初始化与文档

| # | 子任务 | 状态 | 备注 |
|:--|:--|:--|:--|
| 0a | 创建 gpui-tool 项目 | ✅ 完成 | cargo new |
| 0b | 配置 Cargo.toml（gpui-kit 依赖） | ✅ 完成 | |
| 0c | 创建 docs/ 目录 | ✅ 完成 | |
| 0d | 写入 gpui-kit 调研文档 | ✅ 完成 | gpui-kit-research.md |
| 0e | 写入开发经验文档 | ✅ 完成 | DEV-EXPERIENCE.md |
| 0f | 写入 iced→gpui-kit 映射表 | ✅ 完成 | iced-to-gpui-kit-mapping.md |
| 0g | 拆解 gui_tool 模块结构 | ✅ 完成 | DESIGN.md |

---

## Phase 1：核心基础设施迁移

| # | 子任务 | 状态 | 备注 |
|:--|:--|:--|:--|
| 1a | 迁移 theme 模块（ThemeId、Tokens、ThemeStyles） | ⏳ 待执行 | |
| 1b | 迁移 settings 模块（SettingsStore） | ⏳ 待执行 | |
| 1c | 迁移 service 模块（DocumentService） | ⏳ 待执行 | |
| 1d | 建立 gpui-kit 主题适配层 | ⏳ 待执行 | |

---

## Phase 2：简单功能迁移（json_fmt）

| # | 子任务 | 状态 | 备注 |
|:--|:--|:--|:--|
| 2a | 迁移 JsonFormatter 状态 | ⏳ 待执行 | |
| 2b | 迁移 JSON 格式化视图 | ⏳ 待执行 | |
| 2c | 迁移 Toast 通知组件 | ⏳ 待执行 | |

---

## Phase 3：网络功能迁移

| # | 子任务 | 状态 | 备注 |
|:--|:--|:--|:--|
| 3a | 迁移 net_port_scan | ⏳ 待执行 | |
| 3b | 迁移 net_capture | ⏳ 待执行 | |

---

## Phase 4：UI 组件库迁移

| # | 子任务 | 状态 | 备注 |
|:--|:--|:--|:--|
| 4a | 迁移 ui_libs 组件展示 | ⏳ 待执行 | |

---

## Phase 5：Shader 功能迁移

| # | 子任务 | 状态 | 备注 |
|:--|:--|:--|:--|
| 5a | 迁移 pyramid_3d | ⏳ 待执行 | |
| 5b | 迁移 music_wave | 🟡 视图完成 | 动画/波形/键盘条/滑块已接；编译验证受依赖拉取阻塞 |

---

## Phase 6：AI 工具迁移

| # | 子任务 | 状态 | 备注 |
|:--|:--|:--|:--|
| 6a | 迁移 prompt_gen | ⏳ 待执行 | |

---

## Phase 7：菜单与导航系统

| # | 子任务 | 状态 | 备注 |
|:--|:--|:--|:--|
| 7a | 实现菜单栏（gpui-kit Menu/DropdownMenu） | ⏳ 待执行 | |
| 7b | 实现标签页导航 | ⏳ 待执行 | |

---

## Phase 8：最终验证

| # | 子任务 | 状态 | 备注 |
|:--|:--|:--|:--|
| 8a | cargo check 通过 | ⏳ 待执行 | |
| 8b | cargo test 通过 | ⏳ 待执行 | |
| 8c | 功能手动验证 | ⏳ 待执行 | |

---

## 变更日志

| 日期 | 内容 |
|:--|:--|
| 2026-12-13 | music_wave 视图补齐：60fps 动画、真实单音/组合波形绘制、底部键盘指示条、和弦根音标注、滑块量程、修复绘制原点未加元素偏移的问题；cargo check 受 crates 依赖拉取（SEC_E_NO_CREDENTIALS）阻塞 |
| 2026-11-11 | Phase 0 完成：项目骨架 + 5 份文档（调研/映射/设计/进度/经验） |
| 2026-11-11 | 项目初始化，完成 gui_tool 源码通读与架构分析 |
