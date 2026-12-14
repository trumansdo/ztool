# gpui-tool 开发经验文档

> 记录 iced → gpui-kit 迁移过程中的踩坑与经验

## 坑位清单

| # | 日期 | 类别 | 描述 | 解决方案 | 状态 |
|:--|:--|:--|:--|:--|:--|
| - | - | - | 暂无 | - | - |

---

## 架构差异备忘

### iced TEA vs gpui-kit Entity/Component

| 维度 | iced (TEA) | gpui-kit |
|:--|:--|:--|
| 状态管理 | 集中式 App 状态 | 分布式 View 自持状态 |
| 事件流 | Message 枚举 → update() | 回调闭包 / cx.notify() |
| 视图声明 | 纯函数 view(&State) → Element | Render trait → impl IntoElement |
| 异步 | Task<Message> | async/await + cx.spawn() |
| 订阅 | Subscription | cx.on_frame() / cx.observe() |
| 主题 | iced::Theme | gpui-kit 内置主题系统 |

### 组件映射速查

| iced 组件 | gpui-kit 组件 | 备注 |
|:--|:--|:--|
| `button` | `Button` | API 差异大，gpui-kit 用 builder 模式 |
| `text` | `Label` 或 `div().child("text")` | |
| `text_input` | `Input` | |
| `text_editor` | `TextArea` 或 `CodeEditor` | 多行用 TextArea |
| `column!` | `div().v_flex()` | |
| `row!` / `Row` | `div().flex()` / `h_flex()` | |
| `container` | `div()` | |
| `scrollable` | `ScrollArea` | |
| `pick_list` | `Select` / `DropdownMenu` | |
| `toggler` | `Switch` | |
| `checkbox` | `Checkbox` | |
| `slider` | `Slider` | |
| `progress_bar` | `Progress` | |
| `rule` (分割线) | `Separator` | |
| `canvas` / `shader` | `canvas()` 或自定义绘制 | |
| `text_editor` | `CodeEditor` (tree-sitter) | |
| `clipboard` | `cx.write_to_clipboard()` | |
| `Command` / `Task` | `Task` / `cx.spawn()` | |

---

## 编码规范（来自 Rust项目重构可行性方案.md）

- 禁止 mod.rs，使用 foo.rs + foo/ 目录结构
- 禁止 utils/common/misc 命名
- 按领域/功能组织目录
- pub(crate) 替代不必要的 pub
- unsafe 块必须配 // SAFETY: 注释
- 优先 cargo check 替代 cargo build
