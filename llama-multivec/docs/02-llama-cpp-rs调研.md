# llama-cpp-rs 调研

> 基于用户 2026-11-18 提供的检索结果（均为实际抓取过的页面）

## 项目定位

`utilityai/llama-cpp-rs` —— **"very close to raw bindings, does not follow semver"**。
不是高层封装，是 llama.cpp 的近乎裸绑定。API 会随 llama.cpp 上游变动。

## 版本

| 项 | 值 |
|:--|:--|
| crate | `llama-cpp-2` |
| 最新版 | **0.1.161**（2026-11-03 发布） |
| 发布数 | 161 个 release |
| sys crate | `llama-cpp-sys-2` |
| 上游 llama.cpp | 当前 submodule 指向 **v0.9.0**（2026-11-11 更新） |

## 构建机制（关键）

`llama-cpp-sys-2/build.rs` 的行为：

| 项 | 说明 |
|:--|:--|
| 源码来源 | **cmake 构建 vendored 源码**（submodule 里的 llama.cpp） |
| 环境变量透传 | `GGML_*` / `CMAKE_*` 前缀的环境变量会传给 cmake |
| `LLAMA_BUILD_SHARED_LIBS` | 控制动态/静态链接 |
| `target-cpu=native` | 映射到 `GGML_NATIVE` |
| CUDA/ROCm/Vulkan | 通过 feature 开关，链接细节在 build.rs |

**这意味着：`git clone --recursive` 或 crates.io 的 `.crate` 包必须自带 llama.cpp 源码。**
crates.io 上的 `.crate` 是打包好的（含 vendored 源码），不需要额外 clone。

## bindgen 变化（重要）

| 时间 | 变更 |
|:--|:--|
| 2026-11-04 | **"Run bindgen when updating llama.cpp instead of at build time."** —— 绑定改为**预生成**，构建时不再跑 bindgen |
| 2026-11-11 | submodule 升级到 v0.9.0，CONTRIBUTING 加了升级指南（release tag → `cargo run --bin generate-bindings` → 映射安全封装） |

**结论：0.1.161 理论上不需要 clang/libclang**（预生成绑定在 `llama-cpp-sys-2/src/llama.rs`）。
但 crate README 仍声明 bindgen/clang 依赖 —— 需实测确认。

## Feature 全景

`llama-cpp-2/Cargo.toml` 默认 features：

| feature | 说明 |
|:--|:--|
| `openmp` | 默认开 |
| `common` | 默认开 |
| `android-shared-stdcxx` | 默认开（Android 用） |
| `metal` | **macOS ARM 自动启用** |

可选：`sampler` / `mtmd`（多模态）/ `llguidance`（结构化输出）/ `dynamic-backends`

`llama-cpp-sys-2` features：`dynamic-link` / `system-ggml` / `cuda-no-vmm` / `opencl` / `webgpu`

## 模块结构（docs.rs）

| 模块 | 用途 |
|:--|:--|
| `gguf` | GGUF 元数据读取 |
| `session` | 会话管理 |
| `speculative` | 投机解码 |
| `timing` | 计时 |
| `vocab` | 词表 |
| 顶层函数 | `json_schema_to_grammar`、`send_logs_to_tracing` |

## 需要的 API（本项目）

| 目标 | API |
|:--|:--|
| 初始化后端 | `LlamaBackend::init()` |
| 加载模型 | `LlamaModel::load_from_file(&backend, path, &LlamaModelParams)` |
| 建 context | `model.new_context(&backend, ctx_params)` |
| 开 embedding | `LlamaContextParams::with_embeddings(true)` |
| **关 pooling** | **`with_pooling_type(LlamaPoolingType::None)`** ← 多向量的关键 |
| 取全部向量 | `ctx.embeddings()` → `&[f32]`（`n_tokens × n_embd`） |
| 取第 i 个 | `ctx.embeddings_ith(i)` |

## 其他路线（明确排除）

| 项目 | 排除原因 |
|:--|:--|
| `eugenehp/llama-cpp-rs` → crate `llama-cpp-4` | 默认动态链接、Ninja 加速；用户指定只用 utilityai |
| `llama-cpp-v3` | 运行时动态加载 + 自动下载后端；非 utilityai |

## 参考链接

- 仓库：https://github.com/utilityai/llama-cpp-rs
- crates.io：https://crates.io/crates/llama-cpp-2
- docs.rs：https://docs.rs/llama-cpp-2/latest/llama_cpp_2/
- sys build.rs：https://github.com/utilityai/llama-cpp-rs/blob/main/llama-cpp-sys-2/build.rs
- 示例：https://github.com/utilityai/llama-cpp-rs/tree/main/examples
- 预生成绑定：https://github.com/utilityai/llama-cpp-rs/blob/main/llama-cpp-sys-2/src/llama.rs
