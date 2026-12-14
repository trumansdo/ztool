# iced → gpui-kit 组件映射表

> 基于 gui_tool 实际使用的 iced 组件，逐一映射到 gpui-kit 对等实现

## 一、核心框架映射

| iced 概念 | gpui-kit 对等 | 迁移策略 |
|:--|:--|:--|
| `iced::application(new, update, view)` | `App::new().run(|cx| { ... })` | 重写启动流程 |
| `iced::Element<'a, Message>` | `impl IntoElement` | 所有 view 函数改为 Render trait |
| `iced::Task<Message>` | `Task<()>` / `cx.spawn()` | 异步模式重写 |
| `iced::Subscription` | `cx.on_frame()` / `cx.observe()` | 订阅改为帧回调 |
| `iced::window::frames()` | `cx.on_frame()` | 直接映射 |
| `iced::Font` | gpui-kit 内置字体系统 | 使用 gpui-kit 字体 API |
| `iced::Color` | gpui-kit 内置颜色类型 | 直接映射 |
| `iced::Theme` | gpui-kit 内置主题 | 使用 gpui-kit 主题系统 |

## 二、布局组件

| iced | gpui-kit | 说明 |
|:--|:--|:--|
| `column![]` / `Column` | `div().v_flex()` | 垂直布局 |
| `row![]` / `Row` | `div().flex()` / `h_flex()` | 水平布局 |
| `container(widget)` | `div().child(widget)` | 通用容器 |
| `scrollable(widget)` | `ScrollArea::new(widget)` | 滚动容器 |
| `Length::Fill` | `w_full()` / `h_full()` | 填充尺寸 |
| `Length::Fixed(n)` | `w(n)` / `h(n)` / `size(n)` | 固定尺寸 |
| `padding(p)` | `p(p)` | 内边距 |
| `spacing(s)` | `gap(s)` | 间距 |
| `width(Length)` | `w(长度)` | 宽度 |
| `height(Length)` | `h(长度)` | 高度 |
| `center_x()` / `align_items(Center)` | `items_center()` / `justify_center()` | 居中 |

## 三、基础控件

| iced | gpui-kit | 说明 |
|:--|:--|:--|
| `button("文本")` | `Button::new("文本")` | 按钮 |
| `button::primary` 样式 | `Button::new("...").primary()` | 主按钮 |
| `button::secondary` 样式 | `Button::new("...").secondary()` | 次按钮 |
| `button::text` 样式 | `Button::new("...").ghost()` | 文本按钮 |
| `button::danger` 样式 | `Button::new("...").destructive()` | 危险按钮 |
| `text("文本")` | `Label::new("文本")` 或 `div().child("文本")` | 文本标签 |
| `text_input("placeholder", &value)` | `Input::new("placeholder")` | 单行输入 |
| `text_editor(&content)` | `TextArea::new()` 或 `CodeEditor` | 多行编辑 |
| `checkbox("label", is_checked)` | `Checkbox::new("label")` | 复选框 |
| `toggler(is_active)` | `Switch::new()` | 开关 |
| `pick_list(options, selected, on_select)` | `Select::new(options)` / `DropdownMenu` | 下拉选择 |
| `slider(range, value, on_change)` | `Slider::new()` | 滑块 |
| `progress_bar(0.0..=1.0, value)` | `Progress::new()` | 进度条 |
| `rule::horizontal(s)` | `Separator::horizontal()` | 分割线 |

## 四、高级组件

| iced / iced_aw | gpui-kit | 说明 |
|:--|:--|:--|
| `iced_aw::Card` | `Card` | 卡片 |
| `iced_aw::Badge` | `Badge` | 徽章 |
| `iced_aw::NumberInput` | `Input::number()` 或自定义 | 数字输入 |
| `iced_aw::DatePicker` | `DatePicker` | 日期选择 |
| `iced_aw::Menu` / `MenuTree` | `Menu` / `DropdownMenu` / `ContextMenu` | 菜单 |
| `iced_aw::TabBar` / `TabLabel` | `Tabs` | 标签页 |
| `iced_aw::Modal` | `Dialog` / `Modal` | 模态框 |
| `iced_aw::Toast` | `Toast` / `Notification` | 通知 |
| `iced_aw::Split` | `Resizable` / `SplitPane` | 分割面板 |
| `iced_aw::Grid` | `Grid` | 网格 |
| `iced_aw::Breadcrumb` | `Breadcrumb` | 面包屑 |
| `iced_aw::Spinner` | `Spinner` | 加载动画 |
| `iced_aw::Tooltip` | `Tooltip` | 提示 |
| `iced_aw::SelectionList` | `List` / `Table` | 选择列表 |
| `iced_aw::FloatingButton` | `Button` + 绝对定位 | 浮动按钮 |
| `iced_aw::ColorPicker` | `ColorPicker` | 颜色选择器 |
| `iced_aw::Wrap` | `div().flex().flex_wrap()` | 自动换行 |
| `iced_aw::IconText` | `Icon` + `Label` 组合 | 图标文字 |

## 五、自定义绘制

| iced | gpui-kit | 说明 |
|:--|:--|:--|
| `iced::widget::canvas` | `canvas()` 或 `gpui::Canvas` | 2D 画布 |
| `iced::widget::shader` | 自定义 `gpui::Element` + wgpu | Shader 程序 |
| `iced::advanced::graphics` | gpui 内置绘制 API | 底层图形 |

## 六、平台交互

| iced | gpui-kit | 说明 |
|:--|:--|:--|
| `iced::clipboard::write(text)` | `cx.write_to_clipboard(text)` | 写剪贴板 |
| `iced::clipboard::read()` | `cx.read_from_clipboard()` | 读剪贴板 |
| `iced::window::resize()` | `cx.resize_window()` | 调整窗口 |
| `iced::window::close()` | `cx.remove_window()` | 关闭窗口 |
| `iced::keyboard::on_key_press` | `cx.on_key_event()` | 键盘事件 |
| `iced::Event::Mouse` | 组件内置事件处理 | 鼠标事件 |

## 七、iced-kit 特有依赖（gui_tool 已使用）

| iced-kit 组件 | gpui-kit 替代 | 说明 |
|:--|:--|:--|
| `iced_kit::Theme` | gpui-kit 内置主题 | 直接替换 |
| `iced_kit::Tokens` | gpui-kit 设计令牌 | 概念一致，API 不同 |
| `iced_kit::Spacing` | gpui-kit 间距系统 | 直接替换 |
| `iced_kit::Radius` | gpui-kit 圆角系统 | 直接替换 |
| `iced_kit::Typography` | gpui-kit 字体系统 | 直接替换 |

## 八、不需要迁移的依赖

| 原依赖 | 原因 |
|:--|:--|
| `iced_aw` | gpui-kit 内置替代组件 |
| `native-theme-iced` | gpui-kit 内置主题系统 |
| `iced_modifier` | gpui-kit 内置修饰器系统 |
| `iced_plot` | gpui-kit 内置图表 |
| `iced_navigation` | gpui-kit 内置导航 |
| `iced_split` | gpui-kit 内置分割面板 |
| `iced_futures` | 使用 tokio + cx.spawn() |
| `iced-shadcn` | gpui-kit 本身就是 shadcn 风格 |
| `iced-kit` | 被 gpui-kit 替代 |
