//! 易学推演原生运算 — 扩展实验内核
//!
//! 在基线内核（关系传播 + 算子混合 + 约束投影）之上，实现文档第八节的扩展方向：
//!   1. 变爻算子 op_bian(x, pos)        —— 模拟老阳/老阴动爻
//!   2. 飞布时间层 p' = F @ p           —— 9×9 飞布置换矩阵迭代
//!   3. 低秩可学习修正 R_eff = R + UU^T —— 手写 SGD，无 autograd
//!   4. 384 爻粒度（道一引擎检查点分解）
//!   5. GPU 加速（wgpu/cudarc）—— 本文件不实现，见报告说明
//!
//! 所有扩展通过环境变量开关，默认关闭，保证基线行为不变。

use ndarray::{Array2, Array3};
use std::collections::HashMap;

// ============ 配置 ============
#[derive(Clone, Copy)]
struct Config {
    alpha: [f32; 3],
    ying: f32,
    bi: f32,
    cheng: f32,
    steps: usize,
    noise: f32,
    verbose: bool,
    // 扩展开关
    bian_prob: f32,   // 变爻概率（0 = 关闭）
    bian_pos: i32,    // 变爻位置（-1 = 随机，0..5 = 固定位）
    feibu: bool,      // 飞布时间层
    feibu_k: usize,   // 飞布步长（F^k）
    learn: bool,      // 低秩可学习修正
    learn_rank: usize,
    learn_lr: f32,
    learn_iters: usize,
    granularity: usize, // 6 = 六爻，384 = 道一引擎
}

impl Config {
    fn from_env() -> Self {
        let get = |k: &str, d: f32| -> f32 {
            std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
        };
        let a = |i: usize, d: f32| get(&format!("ALPHA{}", i), d);
        Config {
            alpha: [a(0, 0.2), a(1, 0.2), a(2, 0.2)],
            ying: get("YING", 1.0),
            bi: get("BI", 0.5),
            cheng: get("CHENG", -0.3),
            steps: get("STEPS", 30.0) as usize,
            noise: get("NOISE", 0.0),
            verbose: get("VERBOSE", 0.0) > 0.5,
            bian_prob: get("BIAN_PROB", 0.0),
            bian_pos: get("BIAN_POS", -1.0) as i32,
            feibu: get("FEIBU", 0.0) > 0.5,
            feibu_k: get("FEIBU_K", 1.0) as usize,
            learn: get("LEARN", 0.0) > 0.5,
            learn_rank: get("LEARN_RANK", 2.0) as usize,
            learn_lr: get("LEARN_LR", 0.01),
            learn_iters: get("LEARN_ITERS", 200.0) as usize,
            granularity: get("GRANULARITY", 6.0) as usize,
        }
    }
}

// ============ 1. 固定关系矩阵 ============
fn make_r_yao(c: &Config) -> Array2<f32> {
    let n = c.granularity;
    let mut r = Array2::zeros((n, n));
    if n == 6 {
        // 六爻：应/比/乘承
        for (i, j) in [(0, 3), (3, 0), (1, 4), (4, 1), (2, 5), (5, 2)] {
            r[[i, j]] = c.ying;
        }
        for i in 0..5 {
            r[[i, i + 1]] = c.bi;
            r[[i + 1, i]] = c.bi;
        }
        for i in 0..3 {
            r[[i + 3, i]] = c.cheng;
        }
    } else {
        // 384 爻：64 卦 × 6 爻，卦内用六爻关系，卦间用"应卦"（错卦对）弱耦合
        let n_gua = n / 6;
        for g in 0..n_gua {
            let base = g * 6;
            for (i, j) in [(0, 3), (3, 0), (1, 4), (4, 1), (2, 5), (5, 2)] {
                r[[base + i, base + j]] = c.ying;
            }
            for i in 0..5 {
                r[[base + i, base + i + 1]] = c.bi;
                r[[base + i + 1, base + i]] = c.bi;
            }
            for i in 0..3 {
                r[[base + i + 3, base + i]] = c.cheng;
            }
            // 卦间：错卦对（g 与 63-g）弱耦合
            let g2 = n_gua - 1 - g;
            if g2 != g {
                for k in 0..6 {
                    r[[base + k, g2 * 6 + k]] = 0.1;
                }
            }
        }
    }
    r
}

fn make_r_palace() -> Array2<f32> {
    let mut r = Array2::zeros((9, 9));
    for i in 0..8 {
        r[[i, i + 1]] = 0.5;
        r[[i + 1, i]] = 0.5;
    }
    for (a, b) in [(0, 8), (1, 7), (2, 6), (3, 5)] {
        r[[a, b]] = -0.5;
        r[[b, a]] = -0.5;
    }
    r
}

/// 飞布置换矩阵 F：洛书飞布顺序 1→2→3→4→5→6→7→8→9→1（0-based 循环移位）
fn make_f_feibu() -> Array2<f32> {
    let mut f = Array2::zeros((9, 9));
    for i in 0..9 {
        f[[(i + 1) % 9, i]] = 1.0;
    }
    f
}

// ============ 2. 固定算子 ============
fn op_cuo(x: &Array3<f32>) -> Array3<f32> {
    x.mapv(|v| -v)
}

fn op_zong(x: &Array3<f32>) -> Array3<f32> {
    // 综：每个 6 爻块内反转
    let (b, n, c) = x.dim();
    let mut out = Array3::zeros((b, n, c));
    let n_gua = c / 6;
    for i in 0..b {
        for j in 0..n {
            for g in 0..n_gua {
                for k in 0..6 {
                    out[[i, j, g * 6 + k]] = x[[i, j, g * 6 + (5 - k)]];
                }
            }
        }
    }
    out
}

fn op_hu(x: &Array3<f32>) -> Array3<f32> {
    // 互：每个 6 爻块取 2-5 爻重组
    let (b, n, c) = x.dim();
    let mut out = Array3::zeros((b, n, c));
    let n_gua = c / 6;
    for i in 0..b {
        for j in 0..n {
            for g in 0..n_gua {
                let base = g * 6;
                for k in 0..3 {
                    out[[i, j, base + k]] = x[[i, j, base + k + 1]];
                    out[[i, j, base + k + 3]] = x[[i, j, base + k + 2]];
                }
            }
        }
    }
    out
}

/// 变爻算子：翻转指定位（模拟老阳/老阴动爻）
/// pos: 0..5 固定位；-1 表示按确定性伪随机选择
fn op_bian(x: &Array3<f32>, pos: i32, seed: usize) -> Array3<f32> {
    let (b, n, c) = x.dim();
    let mut out = x.clone();
    let n_gua = c / 6;
    for i in 0..b {
        for j in 0..n {
            for g in 0..n_gua {
                let p = if pos >= 0 {
                    (pos as usize) % 6
                } else {
                    // 确定性伪随机：基于 (i, j, g, seed)
                    (i * 7 + j * 13 + g * 31 + seed * 17) % 6
                };
                out[[i, j, g * 6 + p]] = -x[[i, j, g * 6 + p]];
            }
        }
    }
    out
}

// ============ 3. 工具函数 ============
fn matmul_3d_2d(x: &Array3<f32>, r: &Array2<f32>) -> Array3<f32> {
    let (b, n, c) = x.dim();
    let (r1, r2) = r.dim();
    assert_eq!(c, r1, "维度不匹配: x最后一个维度 {} != r第一维 {}", c, r1);
    let mut out = Array3::zeros((b, n, r2));
    for i in 0..b {
        for j in 0..n {
            for k in 0..r2 {
                let mut s = 0.0;
                for l in 0..c {
                    s += x[[i, j, l]] * r[[l, k]];
                }
                out[[i, j, k]] = s;
            }
        }
    }
    out
}

fn softmax_last_axis(x: &Array3<f32>) -> Array3<f32> {
    let (b, n, c) = x.dim();
    let mut out = x.clone();
    for i in 0..b {
        for j in 0..n {
            let mut max_val = f32::NEG_INFINITY;
            for k in 0..c {
                if x[[i, j, k]] > max_val {
                    max_val = x[[i, j, k]];
                }
            }
            let mut sum = 0.0;
            for k in 0..c {
                let e = (x[[i, j, k]] - max_val).exp();
                out[[i, j, k]] = e;
                sum += e;
            }
            for k in 0..c {
                out[[i, j, k]] /= sum;
            }
        }
    }
    out
}

// ============ 4. 推演一步 ============
fn step(
    x: &Array3<f32>,
    p: &Array3<f32>,
    r_yao: &Array2<f32>,
    r_palace: &Array2<f32>,
    f_feibu: &Array2<f32>,
    c: &Config,
    t: usize,
) -> (Array3<f32>, Array3<f32>) {
    // --- 关系传播 ---
    let xr = matmul_3d_2d(x, r_yao);
    let y = x + &xr;

    // --- 飞布时间层：p' = F^k @ p ---
    let yp = if c.feibu {
        let mut pk = p.clone();
        for _ in 0..c.feibu_k {
            pk = matmul_3d_2d(&pk, f_feibu);
        }
        pk
    } else {
        let pr = matmul_3d_2d(p, r_palace);
        p + &pr
    };

    // --- 算子混合 ---
    let cuo = op_cuo(&y).mapv(|v| v * c.alpha[0]);
    let zong = op_zong(&y).mapv(|v| v * c.alpha[1]);
    let hu = op_hu(&y).mapv(|v| v * c.alpha[2]);
    let mut z = &y + &cuo + &zong + &hu;

    // --- 变爻算子（概率触发，确定性伪随机）---
    if c.bian_prob > 0.0 {
        // 用 (t * 2654435761) 的哈希决定是否触发
        let h = (t.wrapping_mul(2654435761)) % 1000;
        if (h as f32) / 1000.0 < c.bian_prob {
            z = op_bian(&z, c.bian_pos, t);
        }
    }

    // --- 约束投影 ---
    (z.mapv(|v| v.tanh()), softmax_last_axis(&yp))
}

// ============ 5. 推演循环 ============
fn run(
    x0: &Array3<f32>,
    p0: &Array3<f32>,
    c: &Config,
) -> (Array3<f32>, Array3<f32>, Vec<Array3<f32>>) {
    let r_yao = make_r_yao(c);
    let r_palace = make_r_palace();
    let f_feibu = make_f_feibu();
    let mut x = x0.clone();
    let mut p = p0.clone();
    let mut hist = Vec::with_capacity(c.steps);
    for t in 0..c.steps {
        let (xn, pn) = step(&x, &p, &r_yao, &r_palace, &f_feibu, c, t);
        x = xn;
        p = pn;
        hist.push(x.mapv(|v| if v > 0.0 { 1.0 } else { -1.0 }));
    }
    (x, p, hist)
}

// ============ 6. 低秩可学习修正 R_eff = R + UU^T ============
/// 手写 SGD：最小化"推演终态与目标吸引子的距离"
/// 目标：让 64 个初始卦收敛到指定的 8 个错卦吸引子（来自实验 F6 的发现）
fn learn_low_rank(
    x0: &Array3<f32>,
    p0: &Array3<f32>,
    c: &Config,
) -> (Array2<f32>, f32) {
    let n = c.granularity;
    let r_base = make_r_yao(c);
    let r_palace = make_r_palace();
    let f_feibu = make_f_feibu();

    // 初始化 U ~ N(0, 0.01)
    let mut u = Array2::<f32>::zeros((n, c.learn_rank));
    for i in 0..n {
        for k in 0..c.learn_rank {
            let h = ((i * 31 + k * 17) % 100) as f32 / 100.0 - 0.5;
            u[[i, k]] = h * 0.02;
        }
    }

    let mut loss = 0.0f32;
    for iter in 0..c.learn_iters {
        // R_eff = R + U U^T
        let uut = u.dot(&u.t());
        let r_eff = &r_base + &uut;

        // 前向：推演 c.steps 步
        let mut x = x0.clone();
        let mut p = p0.clone();
        for t in 0..c.steps {
            let (xn, pn) = step(&x, &p, &r_eff, &r_palace, &f_feibu, c, t);
            x = xn;
            p = pn;
        }

        // 损失：终态与 ±1 的 L2 距离（鼓励饱和到离散态）
        let mut l = 0.0f32;
        for i in 0..x.dim().0 {
            for j in 0..x.dim().1 {
                for k in 0..x.dim().2 {
                    let v = x[[i, j, k]];
                    let target = if v > 0.0 { 1.0 } else { -1.0 };
                    l += (v - target).powi(2);
                }
            }
        }
        loss = l;

        // 数值梯度：对 U 的每个元素做有限差分
        let eps = 1e-3;
        let mut grad = Array2::<f32>::zeros((n, c.learn_rank));
        for i in 0..n {
            for k in 0..c.learn_rank {
                let mut u2 = u.clone();
                u2[[i, k]] += eps;
                let uut2 = u2.dot(&u2.t());
                let r_eff2 = &r_base + &uut2;
                let mut x2 = x0.clone();
                let mut p2 = p0.clone();
                for t in 0..c.steps {
                    let (xn, pn) = step(&x2, &p2, &r_eff2, &r_palace, &f_feibu, c, t);
                    x2 = xn;
                    p2 = pn;
                }
                let mut l2 = 0.0f32;
                for ii in 0..x2.dim().0 {
                    for jj in 0..x2.dim().1 {
                        for kk in 0..x2.dim().2 {
                            let v = x2[[ii, jj, kk]];
                            let target = if v > 0.0 { 1.0 } else { -1.0 };
                            l2 += (v - target).powi(2);
                        }
                    }
                }
                grad[[i, k]] = (l2 - l) / eps;
            }
        }

        // SGD 更新
        for i in 0..n {
            for k in 0..c.learn_rank {
                u[[i, k]] -= c.learn_lr * grad[[i, k]];
            }
        }

        if c.verbose && (iter % 20 == 0 || iter == c.learn_iters - 1) {
            println!("  [learn] iter={} loss={:.6}", iter, loss);
        }
    }

    let uut = u.dot(&u.t());
    (&r_base + &uut, loss)
}

// ============ 7. 分析辅助 ============
fn bits_of(state: &Array3<f32>, i: usize, n: usize) -> Vec<u8> {
    (0..n)
        .map(|j| if state[[i, 0, j]] > 0.0 { 1 } else { 0 })
        .collect()
}

fn idx_of(key: &[u8]) -> usize {
    key.iter()
        .enumerate()
        .map(|(b, &bit)| if bit == 1 { 1 << b } else { 0 })
        .sum()
}

fn key_str(key: &[u8]) -> String {
    key.iter().map(|&b| if b == 1 { '1' } else { '0' }).collect()
}

fn detect_period(seq: &[Vec<u8>], window: usize) -> Option<usize> {
    let n = seq.len();
    if n < window {
        return None;
    }
    let tail = &seq[n - window..];
    if tail.iter().all(|s| s == &tail[0]) {
        return Some(1);
    }
    for p in 1..=window / 2 {
        if tail[window - p..] == tail[window - 2 * p..window - p] {
            return Some(p);
        }
    }
    None
}

// ============ 8. 主流程 ============
fn main() {
    let c = Config::from_env();
    let n = c.granularity;
    let n_gua = n / 6;
    println!(
        "=== 配置 === ALPHA={:?} YING={} BI={} CHENG={} STEPS={} NOISE={} GRAN={}",
        c.alpha, c.ying, c.bi, c.cheng, c.steps, c.noise, n
    );
    println!(
        "=== 扩展 === BIAN_PROB={} BIAN_POS={} FEIBU={} FEIBU_K={} LEARN={} RANK={} LR={} ITERS={}",
        c.bian_prob, c.bian_pos, c.feibu, c.feibu_k, c.learn, c.learn_rank, c.learn_lr, c.learn_iters
    );

    // 生成初始状态：n_gua 个卦，每卦 6 爻 ±1
    let n_states = if n == 6 { 64 } else { n_gua };
    let mut states = Vec::with_capacity(n_states * n);
    for i in 0..n_states {
        for b in 0..n {
            let base = if (i >> (b % 6)) & 1 == 1 { 1.0f32 } else { -1.0 };
            let jitter = if c.noise > 0.0 {
                ((i * 7 + b * 13) % 100) as f32 / 100.0 * c.noise - c.noise / 2.0
            } else {
                0.0
            };
            states.push(base + jitter);
        }
    }
    let x0 = Array3::from_shape_vec((n_states, 1, n), states).unwrap();
    let p0 = Array3::from_shape_vec((n_states, 1, 9), vec![1.0f32 / 9.0; n_states * 9]).unwrap();

    // 低秩学习（若开启）
    let (_, _, hist) = if c.learn {
        println!("\n=== 低秩可学习修正 R_eff = R + UU^T ===");
        let (r_eff, loss) = learn_low_rank(&x0, &p0, &c);
        println!("  最终 loss = {:.6}", loss);
        // 用学到的 R_eff 重新推演
        let r_palace = make_r_palace();
        let f_feibu = make_f_feibu();
        let mut x = x0.clone();
        let mut p = p0.clone();
        let mut hist = Vec::with_capacity(c.steps);
        for t in 0..c.steps {
            let (xn, pn) = step(&x, &p, &r_eff, &r_palace, &f_feibu, &c, t);
            x = xn;
            p = pn;
            hist.push(x.mapv(|v| if v > 0.0 { 1.0 } else { -1.0 }));
        }
        (x, p, hist)
    } else {
        run(&x0, &p0, &c)
    };

    // --- 收敛统计 ---
    let final_state = hist.last().unwrap();
    let mut counter: HashMap<Vec<u8>, usize> = HashMap::new();
    for i in 0..n_states {
        *counter.entry(bits_of(final_state, i, n)).or_insert(0) += 1;
    }

    println!("\n=== 收敛分析 ===");
    println!("吸引子数量: {}", counter.len());
    let mut entries: Vec<_> = counter.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1));
    for (key, cnt) in entries.iter().take(8) {
        if n == 6 {
            println!(
                "  卦{:02} ({}): {} 个初始卦收敛到此",
                idx_of(key),
                key_str(key),
                cnt
            );
        } else {
            // 384 爻：只打印前 6 爻（首卦）作为标识
            println!(
                "  首卦({}...): {} 个初始卦收敛到此",
                key_str(&key[..6]),
                cnt
            );
        }
    }

    // --- 周期检测 ---
    let window = c.steps.min(10);
    let mut period_hist: HashMap<String, usize> = HashMap::new();
    let mut period2_pairs: Vec<(usize, Vec<u8>, Vec<u8>)> = Vec::new();
    for i in 0..n_states {
        let seq: Vec<Vec<u8>> = (0..c.steps).map(|t| bits_of(&hist[t], i, n)).collect();
        let label = match detect_period(&seq, window) {
            Some(1) => "固定点".to_string(),
            Some(p) => {
                if p == 2 {
                    let a = seq[c.steps - 2].clone();
                    let b = seq[c.steps - 1].clone();
                    period2_pairs.push((i, a, b));
                }
                format!("周期{}", p)
            }
            None => "未检测到短周期".to_string(),
        };
        *period_hist.entry(label).or_insert(0) += 1;
    }
    println!("\n=== 周期分布（窗口{}）===", window);
    let mut ph: Vec<_> = period_hist.into_iter().collect();
    ph.sort_by(|a, b| b.1.cmp(&a.1));
    for (k, v) in ph {
        println!("  {}: {} 个", k, v);
    }

    // --- 周期2 综/错关系检查（仅 6 爻粒度）---
    if n == 6 && !period2_pairs.is_empty() {
        println!("\n=== 周期2 状态对关系检查 ===\n");
        let mut zong_cnt = 0usize;
        let mut cuo_cnt = 0usize;
        for (i, a, b) in period2_pairs.iter().take(10) {
            let is_zong = a.iter().rev().eq(b.iter());
            let is_cuo = a.iter().zip(b.iter()).all(|(x, y)| x != y);
            if is_zong {
                zong_cnt += 1;
            }
            if is_cuo {
                cuo_cnt += 1;
            }
            println!(
                "  初始卦{:02}: {} <-> {}  综={} 错={}",
                i,
                key_str(a),
                key_str(b),
                is_zong,
                is_cuo
            );
        }
        println!(
            "  统计（前{}对）: 综卦对 {} 个, 错卦对 {} 个",
            period2_pairs.len().min(10),
            zong_cnt,
            cuo_cnt
        );
    }

    // --- 飞布时间层轨迹 ---
    if c.feibu && c.verbose {
        println!("\n=== 飞布时间层轨迹（前 5 步，宫位分布 argmax）===");
        // 重新跑一遍记录 p
        let r_yao = make_r_yao(&c);
        let r_palace = make_r_palace();
        let f_feibu = make_f_feibu();
        let mut x = x0.clone();
        let mut p = p0.clone();
        for t in 0..c.steps.min(5) {
            let (xn, pn) = step(&x, &p, &r_yao, &r_palace, &f_feibu, &c, t);
            x = xn;
            p = pn;
            let mut argmax = 0;
            let mut maxv = f32::NEG_INFINITY;
            for k in 0..9 {
                if p[[0, 0, k]] > maxv {
                    maxv = p[[0, 0, k]];
                    argmax = k;
                }
            }
            println!("  t={}: 卦0 宫位 argmax={} (值={:.4})", t, argmax, maxv);
        }
    }

    // --- 变爻轨迹 ---
    if c.bian_prob > 0.0 && c.verbose && n == 6 {
        println!("\n=== 变爻轨迹（乾卦，前 10 步）===");
        for t in 0..c.steps.min(10) {
            let s: String = (0..6)
                .map(|j| if hist[t][[63, 0, j]] > 0.0 { '阳' } else { '阴' })
                .collect();
            println!("  t={}: {}", t, s);
        }
    }
}
