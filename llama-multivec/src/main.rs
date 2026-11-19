//! 验证 llama-cpp-2 能否从 bge-m3 GGUF 取出逐 token 向量，
//! 补上 GGUF 缺失的 `colbert_linear` 投影层，并用 C-MTEB/STSB 评测语义相似度。
//!
//! 用法：
//!   llama-multivec                       # 单组 demo
//!   llama-multivec --stat                # 40 组自建评测
//!   llama-multivec --stsb <path.jsonl>   # C-MTEB/STSB 评测（Spearman）

mod cases;
mod colbert;

use anyhow::{bail, Context, Result};
use colbert::{l2_normalize, ColbertLinear};
use llama_cpp_2::context::params::{LlamaContextParams, LlamaPoolingType};
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::model::LlamaModel;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

const DEFAULT_MODEL: &str = r"E:\data\.lmstudio\gpustack\bge-m3-GGUF\bge-m3-FP16.gguf";

/// bge-m3 的 special token id：`<s>`=0, `<pad>`=1, `</s>`=2, `<unk>`=3
const SPECIAL_MAX_ID: i32 = 3;

/// 每批最多多少句。
const BATCH_SIZE: usize = 16;

// ---------------------------------------------------------------- 编码

/// 批量逐 token 编码。返回每句的 `(token 向量, token id)`。
fn encode_batch_multi(
    model: &LlamaModel,
    backend: &LlamaBackend,
    texts: &[&str],
) -> Result<Vec<(Vec<Vec<f32>>, Vec<i32>)>> {
    let tokenized: Vec<Vec<i32>> = texts
        .iter()
        .map(|t| {
            model
                .vocab()
                .tokenize(t.as_bytes(), true, false)
                .iter()
                .map(|x| x.0)
                .collect()
        })
        .collect();

    let total: usize = tokenized.iter().map(Vec::len).sum();
    if total == 0 {
        bail!("批量输入为空");
    }

    let params = LlamaContextParams::default()
        .with_n_ctx(NonZeroU32::new(8192))
        .with_n_ubatch(total as u32)
        .with_n_seq_max(texts.len() as u32)
        .with_n_batch(total as u32)
        .with_embeddings(true)
        .with_pooling_type(LlamaPoolingType::None);
    let mut ctx = model
        .new_context(backend, params)
        .context("new_context(None, batch)")?;

    let mut batch = LlamaBatch::new(total, texts.len() as i32);
    let mut spans = Vec::with_capacity(texts.len());
    let mut pos = 0i32;
    for (seq, ids) in tokenized.iter().enumerate() {
        for &id in ids {
            batch
                .add(
                    llama_cpp_2::token::LlamaToken(id),
                    pos,
                    &[seq as i32],
                    true,
                )
                .context("batch.add")?;
            pos += 1;
        }
        spans.push((pos - ids.len() as i32, ids.len()));
    }
    ctx.encode(&mut batch).context("ctx.encode")?;

    let mut out = Vec::with_capacity(texts.len());
    for (seq, ids) in tokenized.iter().enumerate() {
        let (start, len) = spans[seq];
        let mut vecs = Vec::with_capacity(len);
        for k in 0..len {
            let v = ctx
                .embeddings_ith(start + k as i32)
                .with_context(|| format!("embeddings_ith({})", start + k as i32))?;
            vecs.push(v.to_vec());
        }
        out.push((vecs, ids.clone()));
    }
    Ok(out)
}

/// 批量整序列编码（Cls pooling）。
fn encode_batch_single(
    model: &LlamaModel,
    backend: &LlamaBackend,
    texts: &[&str],
) -> Result<Vec<Vec<f32>>> {
    let tokenized: Vec<Vec<i32>> = texts
        .iter()
        .map(|t| {
            model
                .vocab()
                .tokenize(t.as_bytes(), true, false)
                .iter()
                .map(|x| x.0)
                .collect()
        })
        .collect();

    let total: usize = tokenized.iter().map(Vec::len).sum();
    if total == 0 {
        bail!("批量输入为空");
    }

    let params = LlamaContextParams::default()
        .with_n_ctx(NonZeroU32::new(8192))
        .with_n_ubatch(total as u32)
        .with_n_seq_max(texts.len() as u32)
        .with_n_batch(total as u32)
        .with_embeddings(true)
        .with_pooling_type(LlamaPoolingType::Cls);
    let mut ctx = model
        .new_context(backend, params)
        .context("new_context(Cls, batch)")?;

    let mut batch = LlamaBatch::new(total, texts.len() as i32);
    let mut pos = 0i32;
    for (seq, ids) in tokenized.iter().enumerate() {
        for &id in ids {
            batch
                .add(
                    llama_cpp_2::token::LlamaToken(id),
                    pos,
                    &[seq as i32],
                    true,
                )
                .context("batch.add")?;
            pos += 1;
        }
    }
    ctx.encode(&mut batch).context("ctx.encode")?;

    let mut out = Vec::with_capacity(texts.len());
    for seq in 0..texts.len() {
        let v = ctx
            .embeddings_seq_ith(seq as i32)
            .with_context(|| format!("embeddings_seq_ith({seq})"))?;
        out.push(v.to_vec());
    }
    Ok(out)
}

/// 逐 token hidden state → colbert_linear 投影 → 跳过特殊 token → L2 归一化。
fn to_colbert(lin: &ColbertLinear, hidden: &[Vec<f32>], ids: &[i32]) -> Result<Vec<Vec<f32>>> {
    let mut out = Vec::new();
    for (h, &id) in hidden.iter().zip(ids) {
        if id <= SPECIAL_MAX_ID {
            continue;
        }
        let mut v = lin.apply(h)?;
        l2_normalize(&mut v);
        out.push(v);
    }
    Ok(out)
}

// ---------------------------------------------------------------- 度量

fn cos(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let nb: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    dot / (na * nb)
}

fn maxsim(a: &[Vec<f32>], b: &[Vec<f32>]) -> f32 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let total: f32 = a
        .iter()
        .map(|va| b.iter().map(|vb| cos(va, vb)).fold(f32::MIN, f32::max))
        .sum();
    total / a.len() as f32
}

fn mean(v: &[f32]) -> f32 {
    v.iter().sum::<f32>() / v.len() as f32
}

fn std_dev(v: &[f32]) -> f32 {
    let m = mean(v);
    (v.iter().map(|x| (x - m).powi(2)).sum::<f32>() / v.len() as f32).sqrt()
}

/// 平均排名（处理并列）。
fn rank(v: &[f32]) -> Vec<f32> {
    let n = v.len();
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|&a, &b| v[a].partial_cmp(&v[b]).unwrap_or(std::cmp::Ordering::Equal));
    let mut r = vec![0.0f32; n];
    let mut i = 0;
    while i < n {
        let mut j = i;
        while j + 1 < n && (v[idx[j + 1]] - v[idx[i]]).abs() < 1e-9 {
            j += 1;
        }
        let avg = (i + j) as f32 / 2.0 + 1.0;
        for k in i..=j {
            r[idx[k]] = avg;
        }
        i = j + 1;
    }
    r
}

fn pearson(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len() as f32;
    let ma = a.iter().sum::<f32>() / n;
    let mb = b.iter().sum::<f32>() / n;
    let mut num = 0.0;
    let mut da = 0.0;
    let mut db = 0.0;
    for (x, y) in a.iter().zip(b) {
        num += (x - ma) * (y - mb);
        da += (x - ma).powi(2);
        db += (y - mb).powi(2);
    }
    num / (da.sqrt() * db.sqrt())
}

fn spearman(a: &[f32], b: &[f32]) -> f32 {
    pearson(&rank(a), &rank(b))
}

fn truncate(s: &str, n: usize) -> String {
    let mut out: String = s.chars().take(n).collect();
    if s.chars().count() > n {
        out.push('…');
    }
    out
}

// ---------------------------------------------------------------- 主流程

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let stat_mode = args.iter().any(|a| a == "--stat");
    let stsb_path = args
        .iter()
        .position(|a| a == "--stsb")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);

    let model_path = PathBuf::from(DEFAULT_MODEL);
    let weights_dir = PathBuf::from("weights");

    let backend = LlamaBackend::init().context("LlamaBackend::init")?;
    let model = LlamaModel::load_from_file(&backend, &model_path, &LlamaModelParams::default())
        .context("LlamaModel::load_from_file")?;
    let lin = ColbertLinear::load(Path::new(&weights_dir))?;

    println!(
        "[model] n_embd={} n_layer={} | colbert_linear {} -> {}",
        model.n_embd(),
        model.n_layer(),
        lin.dim_in(),
        lin.dim_out()
    );

    if let Some(p) = stsb_path {
        run_stsb(&model, &backend, &lin, &p)
    } else if stat_mode {
        run_stat(&model, &backend, &lin)
    } else {
        run_demo(&model, &backend, &lin)
    }
}

fn run_demo(model: &LlamaModel, backend: &LlamaBackend, lin: &ColbertLinear) -> Result<()> {
    let query = "记忆系统的语义召回";
    let related = "向量检索可以提升语义匹配的准确率";
    let unrelated = "记忆宫殿是一种古老的记忆术";

    let multi = encode_batch_multi(model, backend, &[query, related, unrelated])?;
    let single = encode_batch_single(model, backend, &[query, related, unrelated])?;

    let cq = to_colbert(lin, &multi[0].0, &multi[0].1)?;
    let cr = to_colbert(lin, &multi[1].0, &multi[1].1)?;
    let cu = to_colbert(lin, &multi[2].0, &multi[2].1)?;

    println!("\n[token 数] query={} related={} unrelated={}", cq.len(), cr.len(), cu.len());
    println!("\n=== ColBERT MaxSim ===");
    let ms_rel = maxsim(&cq, &cr);
    let ms_unrel = maxsim(&cq, &cu);
    println!("  query vs related   = {ms_rel:.4}");
    println!("  query vs unrelated = {ms_unrel:.4}");
    println!("  gap = {:.4}", ms_rel - ms_unrel);

    println!("\n=== 单向量余弦（Cls）===");
    let cs_rel = cos(&single[0], &single[1]);
    let cs_unrel = cos(&single[0], &single[2]);
    println!("  query vs related   = {cs_rel:.4}");
    println!("  query vs unrelated = {cs_unrel:.4}");
    println!("  gap = {:.4}", cs_rel - cs_unrel);
    Ok(())
}

fn run_stat(model: &LlamaModel, backend: &LlamaBackend, lin: &ColbertLinear) -> Result<()> {
    let n = cases::CASES.len();
    let mut cos_gaps = Vec::with_capacity(n);
    let mut cb_gaps = Vec::with_capacity(n);
    let mut wins = 0usize;

    println!("\n{:<8} {:<26} {:>8} {:>8} {:>4}", "领域", "query", "cos", "colbert", "胜");
    println!("{}", "-".repeat(60));

    for case in cases::CASES.iter() {
        let multi = encode_batch_multi(model, backend, &[case.query, case.related, case.unrelated])?;
        let single = encode_batch_single(model, backend, &[case.query, case.related, case.unrelated])?;

        let cq = to_colbert(lin, &multi[0].0, &multi[0].1)?;
        let cr = to_colbert(lin, &multi[1].0, &multi[1].1)?;
        let cu = to_colbert(lin, &multi[2].0, &multi[2].1)?;

        let cs = cos(&single[0], &single[1]) - cos(&single[0], &single[2]);
        let cb = maxsim(&cq, &cr) - maxsim(&cq, &cu);
        let win = cb > cs;
        if win {
            wins += 1;
        }
        println!(
            "{:<8} {:<26} {:>8.4} {:>8.4} {:>4}",
            case.domain,
            truncate(case.query, 12),
            cs,
            cb,
            if win { "✓" } else { "✗" }
        );
        cos_gaps.push(cs);
        cb_gaps.push(cb);
    }

    let min_of = |v: &[f32]| v.iter().copied().fold(f32::INFINITY, f32::min);
    let max_of = |v: &[f32]| v.iter().copied().fold(f32::NEG_INFINITY, f32::max);

    println!("\n=== 汇总（{} 组）===", n);
    println!("{:<12} {:>10} {:>10}", "", "cos", "colbert");
    println!("{:<12} {:>10.4} {:>10.4}", "mean gap", mean(&cos_gaps), mean(&cb_gaps));
    println!("{:<12} {:>10.4} {:>10.4}", "std", std_dev(&cos_gaps), std_dev(&cb_gaps));
    println!("{:<12} {:>10.4} {:>10.4}", "min", min_of(&cos_gaps), min_of(&cb_gaps));
    println!("{:<12} {:>10.4} {:>10.4}", "max", max_of(&cos_gaps), max_of(&cb_gaps));
    println!(
        "\nColBERT 胜率：{}/{} = {:.1}%",
        wins,
        n,
        wins as f32 / n as f32 * 100.0
    );
    Ok(())
}

/// C-MTEB/STSB：每行 `{"s1": "...", "s2": "...", "score": 0-5}`。
fn run_stsb(
    model: &LlamaModel,
    backend: &LlamaBackend,
    lin: &ColbertLinear,
    path: &Path,
) -> Result<()> {
    let raw = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut s1s: Vec<String> = Vec::new();
    let mut s2s: Vec<String> = Vec::new();
    let mut gold: Vec<f32> = Vec::new();
    for line in raw.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let v: serde_json::Value = serde_json::from_str(line).context("parse jsonl")?;
        s1s.push(v["s1"].as_str().unwrap_or_default().to_string());
        s2s.push(v["s2"].as_str().unwrap_or_default().to_string());
        gold.push(v["score"].as_f64().unwrap_or(0.0) as f32);
    }
    println!("[stsb] {} 对", gold.len());

    let mut cos_scores: Vec<f32> = Vec::with_capacity(gold.len());
    let mut cb_scores: Vec<f32> = Vec::with_capacity(gold.len());

    for chunk_start in (0..gold.len()).step_by(BATCH_SIZE) {
        let end = (chunk_start + BATCH_SIZE).min(gold.len());
        let mut texts: Vec<&str> = Vec::with_capacity((end - chunk_start) * 2);
        for i in chunk_start..end {
            texts.push(&s1s[i]);
            texts.push(&s2s[i]);
        }

        let multi = encode_batch_multi(model, backend, &texts)?;
        let single = encode_batch_single(model, backend, &texts)?;

        for i in chunk_start..end {
            let k = (i - chunk_start) * 2;
            cos_scores.push(cos(&single[k], &single[k + 1]));

            let ca = to_colbert(lin, &multi[k].0, &multi[k].1)?;
            let cb = to_colbert(lin, &multi[k + 1].0, &multi[k + 1].1)?;
            cb_scores.push(maxsim(&ca, &cb));
        }
        if chunk_start % (BATCH_SIZE * 10) == 0 {
            println!("  ... {}/{}", end, gold.len());
        }
    }

    let rho_cos = spearman(&cos_scores, &gold);
    let rho_cb = spearman(&cb_scores, &gold);

    println!("\n=== C-MTEB/STSB 结果（Spearman ρ）===");
    println!("  单向量 Cls   : {:.4}  ({:.2})", rho_cos, rho_cos * 100.0);
    println!("  ColBERT 投影 : {:.4}  ({:.2})", rho_cb, rho_cb * 100.0);
    println!("\n官方 bge-m3 参考：C-MTEB/STSB ≈ 81.0（sentence-transformers 单向量）");
    Ok(())
}
