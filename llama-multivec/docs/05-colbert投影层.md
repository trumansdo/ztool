# colbert_linear 投影层

## 它是什么

bge-m3 的 ColBERT 输出需要经过一个线性投影：`y = W·x + b`，把 BERT 最后一层的 1024 维 hidden state 映射到 ColBERT 空间。

**没有它，MaxSim 的质量会明显下降**（见 `03-实验记录.md` 实验 6）。

## 它在哪里

`BAAI/bge-m3` 仓库根目录，**独立文件**：

| 文件 | 格式 | 大小 | 内容 |
|:--|:--|--:|:--|
| **`colbert_linear.pt`** | PyTorch zip | **2.1 MB** | `weight` (1024,1024) **fp16** + `bias` (1024,) **fp16** |
| `pytorch_model.bin` | PyTorch | 2.2 GB | 主权重（可能也含，但太大） |
| `onnx/model.onnx` | ONNX | — | 需确认是否含此层 |

**GGUF 里没有** —— llama.cpp 的转换脚本只导出 transformer 主体，丢弃了 ColBERT 头。

## 怎么提取（不需要 torch）

`.pt` 是 zip 容器，直接读 `data/0` 和 `data/1` 的裸 fp16 字节：

```python
import zipfile
z = zipfile.ZipFile('colbert_linear.pt')
open('colbert_weight.f16','wb').write(z.read('colbert_linear/data/0'))  # 2097152 B = 1024×1024 fp16
open('colbert_bias.f16','wb').write(z.read('colbert_linear/data/1'))    # 2048 B = 1024 fp16
```

**已验证**：解出的前 8 个 weight 值在 ±0.03 量级，bias 在 ±0.015 量级，符合初始化分布。

## 怎么在 Rust 里补

`src/colbert.rs`：

```rust
pub struct ColbertLinear { weight: Vec<f32>, bias: Vec<f32>, dim_out: usize, dim_in: usize }

pub fn apply(&self, x: &[f32]) -> Result<Vec<f32>> {
    // y = W @ x + b，W 是 (dim_out, dim_in) row-major
}
```

加载时把 fp16 转 f32（`half::f16::from_bits(u16::from_le_bytes([lo, hi])).to_f32()`）。

## 使用要点

| 要点 | 说明 |
|:--|:--|
| **跳过特殊 token** | `<s>`=0 / `<pad>`=1 / `</s>`=2 / `<unk>`=3，不参与 MaxSim |
| **L2 归一化** | 投影后必须归一化，否则 MaxSim 被向量模长干扰 |
| **tokenize 加 special** | `tokenize(text, add_special=true, ...)`，否则 `[CLS]`/`[SEP]` 缺失，Cls pooling 拿错位置 |

## 实测效果（单组样本）

| 配置 | related | unrelated | gap |
|:--|--:|--:|--:|
| 无投影（1024 维 hidden 直接 MaxSim） | — | — | 0.1673 |
| **有投影（colbert_linear）** | 0.5511 | 0.3109 | **0.2401** |
| 单向量 Cls（对照） | 0.5289 | 0.3373 | 0.1916 |

**投影让 gap 从 0.1673 提到 0.2401（+43%），并且压低了无关项（0.3373 → 0.3109）。**

## 其他模型的 colbert_linear

| 模型 | 文件 | 维度 |
|:--|:--|:--|
| `BAAI/bge-m3` | `colbert_linear.pt` | 1024 → 1024 |
| `jinaai/jina-colbert-v2` | 在 `model.safetensors` 里（无独立文件） | 1024 → 128 |
| ColBERTv2 | 在 checkpoint 里 | 768 → 128 |

**注意**：ColBERT 原版是 128 维，bge-m3 保持 1024 维（更贵但更准）。

## 待验证

- [ ] 20-50 组样本统计，确认 gap 提升不是个例
- [ ] 投影层的 fp16 精度是否足够（vs fp32）
- [ ] 长文本（>100 token）时 MaxSim 的 O(n·m) 成本
