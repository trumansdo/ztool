//! bge-m3 的 ColBERT 投影层。
//!
//! GGUF 里没有 `colbert_linear`，但它在 `BAAI/bge-m3` 仓库的 `colbert_linear.pt`
//! 里（PyTorch zip 格式，fp16）。本项目把它提取成两个裸 f16 文件：
//!
//! - `weights/colbert_weight.f16`：`(1024, 1024)` row-major
//! - `weights/colbert_bias.f16`：`(1024,)`
//!
//! 用法：`y = W @ x + b`，再 L2 归一化，得到 1024 维的 ColBERT token 向量。

use anyhow::{bail, Context, Result};
use half::f16;
use std::path::Path;

pub struct ColbertLinear {
    weight: Vec<f32>,
    bias: Vec<f32>,
    dim_out: usize,
    dim_in: usize,
}

impl ColbertLinear {
    pub fn load(dir: &Path) -> Result<Self> {
        let w_raw = std::fs::read(dir.join("colbert_weight.f16"))
            .with_context(|| format!("read {}/colbert_weight.f16", dir.display()))?;
        let b_raw = std::fs::read(dir.join("colbert_bias.f16"))
            .with_context(|| format!("read {}/colbert_bias.f16", dir.display()))?;

        if w_raw.len() % 2 != 0 || b_raw.len() % 2 != 0 {
            bail!("f16 文件字节数必须是偶数");
        }

        let dim_out = b_raw.len() / 2;
        let total = w_raw.len() / 2;
        if total % dim_out != 0 {
            bail!("weight 元素数 {total} 不能被 dim_out {dim_out} 整除");
        }
        let dim_in = total / dim_out;

        let weight = w_raw
            .chunks_exact(2)
            .map(|c| f16::from_bits(u16::from_le_bytes([c[0], c[1]])).to_f32())
            .collect();
        let bias = b_raw
            .chunks_exact(2)
            .map(|c| f16::from_bits(u16::from_le_bytes([c[0], c[1]])).to_f32())
            .collect();

        Ok(Self {
            weight,
            bias,
            dim_out,
            dim_in,
        })
    }

    pub fn dim_in(&self) -> usize {
        self.dim_in
    }

    pub fn dim_out(&self) -> usize {
        self.dim_out
    }

    /// `y = W @ x + b`，`W` 是 `(dim_out, dim_in)` row-major。
    pub fn apply(&self, x: &[f32]) -> Result<Vec<f32>> {
        if x.len() != self.dim_in {
            bail!("输入维度 {} != dim_in {}", x.len(), self.dim_in);
        }
        let mut out = Vec::with_capacity(self.dim_out);
        for i in 0..self.dim_out {
            let row = &self.weight[i * self.dim_in..(i + 1) * self.dim_in];
            let dot: f32 = row.iter().zip(x).map(|(a, b)| a * b).sum();
            out.push(dot + self.bias[i]);
        }
        Ok(out)
    }
}

/// L2 归一化（原地）。
pub fn l2_normalize(v: &mut [f32]) {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 1e-12 {
        v.iter_mut().for_each(|x| *x /= norm);
    }
}
