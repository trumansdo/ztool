# llama-multivec

从 bge-m3 GGUF 里取出**逐 token 向量**，补上 GGUF 缺失的 `colbert_linear` 投影层，用 C-MTEB/STSB 评测语义相似度。

目的：验证「同一段文本的多向量表示」是否比单一池化向量更有判别力。

**只用 GGUF 一种后端**。依赖 `llama-cpp-2`（vendored 编译 llama.cpp），因此需要 C++ 工具链。

---

## 快速开始

### 1. 安装 Visual Studio Build Tools

Windows 上**只能用 MSVC**（原因见下节）。

1. 下载 [Build Tools for Visual Studio 2022](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022)
2. 勾选 **「使用 C++ 的桌面开发」**
3. 在「单个组件」里**额外勾选「C++ Clang tools for Windows」**（提供 `libclang.dll`，`bindgen` 需要）
4. 体积约 **2–4 GB**

装完确认三个文件：

```
C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat
C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.40.*\bin\Hostx64\x64\cl.exe
C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\Llvm\x64\bin\libclang.dll
```

### 2. 编译

**必须在 `cmd` 或 PowerShell 里。git-bash / cygwin / MSYS2 会失败。**

```bat
@echo off
chcp 65001 >nul

call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" -vcvars_ver=14.40

set CMAKE_UNITY_BUILD=OFF
set CMAKE_BUILD_PARALLEL_LEVEL=4

cargo build --release
```

实测：**1 分 32 秒**，130 个目标文件，产物 `target\release\llama-multivec.exe` 4.3 MB。

### 3. 准备模型和权重

**模型**：bge-m3 的 GGUF 版本（FP16 约 1.1 GB）。

路径写死在 `src/main.rs:22` 的 `DEFAULT_MODEL` 常量：

```rust
const DEFAULT_MODEL: &str = r"E:\data\.lmstudio\gpustack\bge-m3-GGUF\bge-m3-FP16.gguf";
```

改成你自己的路径，或把模型放到该位置。

**权重**：`weights/` 目录下两个 f16 文件，从 HuggingFace 的 `BAAI/bge-m3` 的 `colbert_linear` 转换而来：

```
weights/
├── colbert_weight.f16   2,097,152 B（1024 × 1024，f16）
└── colbert_bias.f16         2,048 B（1024，f16）
```

读取入口：`src/main.rs:264` 的 `weights_dir`，`ColbertLinear::load(Path::new(&weights_dir))`。

### 4. 运行

```bash
./target/release/llama-multivec                       # 单组 demo
./target/release/llama-multivec --stat                # 40 组自建评测
./target/release/llama-multivec --stsb path/to.jsonl  # C-MTEB/STSB（Spearman）
```

---

## 三个设置项，缺一编译失败

| 设置 | 不加的后果 |
|:--|:--|
| `-vcvars_ver=14.40` | `vcvars64.bat` 默认选 14.32.31326 → `src/llama-arch.cpp` 报 `C1060: 编译器的堆空间不足` |
| `CMAKE_UNITY_BUILD=OFF` | llama.cpp 默认把几十个 `.cpp` 合成一个 `unity_N_cxx.cxx` → 单编译单元过大 → `C1060` |
| `CMAKE_BUILD_PARALLEL_LEVEL=4` | 默认取逻辑核数（如 20）→ 并发 `cl.exe` 打爆提交内存 → `MSB6003` / `OutOfMemoryException`。实测 2/4/8 分别 1m46s/1m26s/1m24s，4 已接近饱和 |

### 内存要求

`cl.exe` 单进程峰值约 **300 MB**，但并发和 MSBuild 会推高提交内存。

实测：提交内存余量 **3.3 GB 时全部失败，6.4 GB 时一次成功**。

```powershell
$os = Get-CimInstance Win32_OperatingSystem
"提交可用: {0:N1} GB / 上限: {1:N1} GB" -f ($os.FreeVirtualMemory/1MB), ($os.TotalVirtualMemorySize/1MB)
```

不足就关掉占用大的程序，或加大页面文件：

```powershell
$pf = Get-CimInstance Win32_PageFileSetting -Filter "Name='C:\\pagefile.sys'"
Set-CimInstance -InputObject $pf -Property @{InitialSize=32768; MaximumSize=32768}
# 重启生效
```

---

## 平台支持

| 平台 | 支持 | 说明 |
|:--|:--|:--|
| Windows x64 | ✅ **仅 MSVC** | MinGW / cygwin / MSYS2 **不可用** |
| Linux | ✅ GCC / Clang | 标准 cmake 流程 |
| macOS | ✅ Clang | 标准 cmake 流程 |

### Windows 上为什么不能用 MinGW / cygwin / MSYS2

| 原因 | 说明 |
|:--|:--|
| `bindgen` 需要 `libclang.dll` | MinGW 不自带。补的话要下 1 GB 的 LLVM Windows release |
| CUDA 的 `nvcc` 只认 MSVC | 要保留 CUDA 能力就必须用 `cl.exe` 作 host compiler |
| cygwin 的 POSIX 路径层 | cmake 处理 `D:/a/b` 这类 Windows 路径会出错 |
| 全局 `rustflags` 污染 | 若 `~/.cargo/config.toml` 里有 `-C linker=rust-lld.exe`，在 bash 里跑会让 cmake 探测到 `clang++.exe` 而不是 `cl.exe` |

### 为什么不能用 llama.cpp 的预编译 DLL

llama.cpp 官方 release（`llama-bNNNN-bin-win-*.zip`）只提供 **exe + dll**，没有 `.lib` 导入库、没有头文件、没有 CMake config。

`llama-cpp-sys-2` 的设计是**编译 vendored 源码**，没有「链接外部二进制」的模式。`system-ggml` feature 走 `find_package(ggml)` 也需要 CMake config，官方 release 同样不提供。

---

## 常见问题

### `C1060: 编译器的堆空间不足`

**先查内存余量**，不要先怀疑编译器堆上限。`cl.exe` 峰值只有 300 MB 就报这个错，说明是**虚拟地址预留失败**。

```powershell
(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory / 1MB
```

低于 5 GB 就关程序或加页面文件。

### `C1356: 无法找到 mspdbcore.dll`

不要改 VS 安装目录下的 `Microsoft.VCToolsVersion.*.props`。正确做法是用 `-vcvars_ver=14.40` 参数，让 `PATH` 和 `VCToolsVersion` 一起切。

### `clang++.exe: No such file or directory`

在 git-bash / cygwin 里直接跑 `cargo build` 会导致。改用 `cmd` 或 PowerShell。

### `CMAKE_GENERATOR_TOOLSET does not match the toolset used previously`

`build.rs` 硬编码了 `-Thost=x64`。不要从外部设 `CMAKE_GENERATOR_TOOLSET`。删掉缓存重来：

```bash
rm -rf target/release/build/llama-cpp-sys-2-*
```

### 编译成功但运行找不到模型

模型路径写死在 `src/main.rs` 的 `DEFAULT_MODEL` 常量，改成你自己的路径。

---

## 文档

| 文件 | 内容 |
|:--|:--|
| `docs/00-项目说明.md` | 项目定位、能力边界 |
| `docs/01-环境与依赖.md` | 工具链、模型、镜像 |
| `docs/02-llama-cpp-rs调研.md` | 为什么选 `llama-cpp-2` |
| `docs/03-实验记录.md` | 8 个算法实验 |
| `docs/04-踩坑记录.md` | 9 个坑的现象、原因、解法 |
| `docs/05-colbert投影层.md` | ColBERT 式投影层的设计 |
| `docs/06-三后端上手实测.md` | 三后端的实测数据 |

---

## License

MIT
