//! 音乐波形可视化 — 完整 UI 视图 (对齐 gui_tool 功能)

use std::f64::consts::TAU;
use std::time::{Duration, Instant};

use gpui_kit::{
    div, prelude::*, px, point, size, fill, Bounds, Pixels,
    ClickEvent, Context, Entity, FontWeight, Hsla, Render, Window,
    Element, IntoElement, LayoutId, Style, Styled, StyleRefinement,
    GlobalElementId, InspectorElementId, App, Task,
};
use gpui_kit::component::{
    button::{Button, ButtonVariants},
    slider::{Slider, SliderState, SliderValue},
    resizable::{h_resizable, resizable_panel, ResizableState},
    ActiveTheme,
};
use gpui_component::scroll::ScrollableElement;

use super::types::{Pitch, PitchClass, Octave, ChordType, MusicWave, AMPLITUDE, harmonic_base};

const FRAME_INTERVAL: Duration = Duration::from_millis(16);
const KEYBOARD_H: f32 = 30.0;
const WHITE_PER_OCTAVE: usize = 7;

fn slider_f32(state: &Entity<SliderState>, cx: &mut Context<MusicWaveView>) -> f32 {
    match state.read(cx).value() {
        SliderValue::Single(v) => v,
        SliderValue::Range(a, _) => a,
    }
}

fn pitch_hsla(p: Pitch) -> Hsla {
    let (r, _g, _b) = p.color();
    Hsla { h: (r * 360.0).rem_euclid(360.0), s: 0.7, l: 0.6, a: 1.0 }
}

pub struct MusicWaveView {
    inner: MusicWave,
    last_tick: Instant,
    /// 动画任务句柄；丢弃会取消任务，因此必须持有
    _animation_task: Option<Task<()>>,
    resizable_state: Option<Entity<ResizableState>>,
    solo_speed_state: Entity<SliderState>,
    solo_zoom_state: Entity<SliderState>,
    combo_speed_state: Entity<SliderState>,
    combo_zoom_state: Entity<SliderState>,
}

impl MusicWaveView {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            inner: MusicWave::default(),
            last_tick: Instant::now(),
            _animation_task: None,
            resizable_state: None,
            solo_speed_state: cx.new(|_| SliderState::new().min(0.01).max(5.0).step(0.01).default_value(1.0)),
            solo_zoom_state: cx.new(|_| SliderState::new().min(0.1).max(5.0).step(0.1).default_value(1.0)),
            combo_speed_state: cx.new(|_| SliderState::new().min(0.01).max(5.0).step(0.01).default_value(1.0)),
            combo_zoom_state: cx.new(|_| SliderState::new().min(0.1).max(10.0).step(0.1).default_value(1.0)),
        };

        // 动画：每帧推进时间并重绘，波形相位连续变化
        view._animation_task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(FRAME_INTERVAL).await;
                let alive = this
                    .update(cx, |this, cx| {
                        let now = Instant::now();
                        this.inner.time += now.saturating_duration_since(this.last_tick).as_secs_f64();
                        this.last_tick = now;
                        cx.notify();
                    })
                    .is_ok();
                if !alive {
                    break;
                }
            }
        }));

        view
    }
}

impl Render for MusicWaveView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let bg = theme.colors.background;
        let border = theme.colors.border;
        let text_primary = theme.colors.foreground;
        let text_secondary = theme.colors.muted_foreground;

        if self.resizable_state.is_none() {
            self.resizable_state = Some(cx.new(|_| ResizableState::default()));
        }
        let resizable_state = self.resizable_state.clone().unwrap();

        self.inner.solo_speed = slider_f32(&self.solo_speed_state, cx);
        self.inner.solo_zoom = slider_f32(&self.solo_zoom_state, cx);
        self.inner.combo_speed = slider_f32(&self.combo_speed_state, cx);
        self.inner.combo_zoom = slider_f32(&self.combo_zoom_state, cx);

        let checked_pitches = self.inner.checked_pitches();
        let checked_freqs = self.inner.checked_freqs();
        let solo_pitch = self.inner.solo;
        let solo_phase = self.inner.solo_phase();
        let combo_phase = self.inner.combo_phase();
        let solo_zoom = self.inner.solo_zoom as f64;
        let combo_zoom = self.inner.combo_zoom as f64;

        div()
            .size_full().flex().bg(bg).text_color(text_primary)
            .font_family("Segoe UI, Microsoft YaHei, sans-serif")
            .child(
                h_resizable("music-split").with_state(&resizable_state)
                    .child(resizable_panel().size(px(200.0)).min_size(px(160.0)).child(
                        div().flex().flex_col().h_full().bg(bg).border_r_1().border_color(border)
                            .p(px(12.0)).gap(px(4.0)).overflow_y_scrollbar()
                            .child(div().text_size(px(14.0)).font_weight(FontWeight::SEMIBOLD).child("音阶"))
                            .children([Octave::Three, Octave::Four, Octave::Five].iter().flat_map(|&octave| {
                                let mut items: Vec<gpui_kit::AnyElement> = Vec::new();
                                items.push(div().text_size(px(11.0)).text_color(text_secondary).pt(px(6.0))
                                    .child(format!("— 八度 {} —", octave.number())).into_any_element());
                                for &pc in &PitchClass::ALL {
                                    let p = Pitch { class: pc, octave };
                                    let item = Button::new(format!("p-{:?}-{:?}", octave, pc))
                                        .ghost().compact().label(pc.label().to_string())
                                        .on_click(cx.listener(move |this: &mut MusicWaveView, _: &ClickEvent, _w: &mut Window, cx: &mut Context<MusicWaveView>| {
                                            if this.inner.checked.contains(&p) {
                                                this.inner.checked.remove(&p);
                                            } else {
                                                this.inner.checked.insert(p);
                                                this.inner.solo = Some(p);
                                            }
                                            cx.notify();
                                        }));
                                    items.push(item.into_any_element());
                                }
                                items
                            }))
                            .child(Button::new("btn-clear").ghost().compact().label("清除")
                                .on_click(cx.listener(|this: &mut MusicWaveView, _: &ClickEvent, _w: &mut Window, cx: &mut Context<MusicWaveView>| {
                                    this.inner.checked.clear(); cx.notify();
                                }))),
                    ))
                    .child(resizable_panel().min_size(px(320.0)).child(
                        div().flex_1().flex().flex_col().p(px(24.0)).gap(px(12.0)).overflow_y_scrollbar()
                            .child(div().text_size(px(18.0)).font_weight(FontWeight::BOLD).child("音乐波形可视化"))
                            .child(div().flex().items_center().gap(px(12.0))
                                .child(div().text_size(px(12.0)).font_weight(FontWeight::SEMIBOLD).text_color(text_secondary).child("和弦"))
                                .child(div().text_size(px(11.0)).text_color(text_secondary).child("根音 C4")))
                            .child(div().flex().flex_wrap().gap(px(4.0)).children(ChordType::ALL.iter().map(|&c| {
                                Button::new(format!("ch-{:?}", c)).ghost().compact().label(c.label())
                                    .on_click(cx.listener(move |this: &mut MusicWaveView, _: &ClickEvent, _w: &mut Window, cx: &mut Context<MusicWaveView>| {
                                        let root = Pitch { class: PitchClass::C, octave: Octave::Four };
                                        this.inner.checked.clear();
                                        for n in c.notes(root) { this.inner.checked.insert(n); }
                                        this.inner.solo = Some(root);
                                        cx.notify();
                                    })).into_any_element()
                            })))
                            .child(div().flex().gap(px(24.0))
                                .child(info_col("已选音阶", text_secondary, if checked_pitches.is_empty() { "—".into() } else { checked_pitches.iter().map(|p| p.label()).collect::<Vec<_>>().join("  ") }))
                                .child(info_col("频率 (Hz)", text_secondary, if checked_freqs.is_empty() { "—".into() } else { checked_freqs.iter().map(|f| format!("{:.1}", f)).collect::<Vec<_>>().join("  ") })))
                            .child(div().text_size(px(12.0)).font_weight(FontWeight::SEMIBOLD).text_color(text_secondary).child("单音波形"))
                            .child(solo_wave(solo_pitch, solo_phase, solo_zoom))
                            .child(div().text_size(px(12.0)).font_weight(FontWeight::SEMIBOLD).text_color(text_secondary).child("组合波形"))
                            .child(combo_wave(checked_pitches.clone(), combo_phase, combo_zoom))
                            .child(div().flex().flex_wrap().gap(px(24.0))
                                .child(slider_row("单音速度", slider_f32(&self.solo_speed_state, cx), "x", &self.solo_speed_state))
                                .child(slider_row("单音缩放", slider_f32(&self.solo_zoom_state, cx), "x", &self.solo_zoom_state))
                                .child(slider_row("组合速度", slider_f32(&self.combo_speed_state, cx), "x", &self.combo_speed_state))
                                .child(slider_row("组合缩放", slider_f32(&self.combo_zoom_state, cx), "x", &self.combo_zoom_state))),
                    )),
            )
    }
}

// ── 自定义波形元素 ──────────────────────────────────────

type WaveDrawFn = Box<dyn FnOnce(Bounds<Pixels>, &mut Window, &mut App)>;

struct WaveElement {
    style: StyleRefinement,
    draw: Option<WaveDrawFn>,
}

impl WaveElement {
    fn new(draw: impl 'static + FnOnce(Bounds<Pixels>, &mut Window, &mut App)) -> Self {
        Self { style: StyleRefinement::default(), draw: Some(Box::new(draw)) }
    }
}

impl IntoElement for WaveElement {
    type Element = Self;
    fn into_element(self) -> Self::Element { self }
}

impl Element for WaveElement {
    type RequestLayoutState = Style;
    type PrepaintState = ();

    fn id(&self) -> Option<gpui_kit::ElementId> { None }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> { None }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.refine(&self.style);
        let layout_id = window.request_layout(style.clone(), [], cx);
        (layout_id, style)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(draw) = self.draw.take() {
            draw(bounds, window, cx);
        }
    }
}

impl Styled for WaveElement {
    fn style(&mut self) -> &mut StyleRefinement { &mut self.style }
}

// ── 波形渲染函数 ────────────────────────────────────────

fn solo_wave(pitch: Option<Pitch>, phase: f64, zoom: f64) -> impl IntoElement {
    let bg = Hsla { h: 0.0, s: 0.0, l: 0.06, a: 1.0 };
    let grid = Hsla { h: 0.0, s: 0.0, l: 0.25, a: 0.5 };
    let line_w = 2.0f32;

    let label_text = if let Some(p) = pitch {
        format!("{}  {:.1} Hz", p.label(), p.frequency())
    } else {
        "未选择音阶".to_string()
    };

    div().flex().flex_col().w_full()
        .child(
            WaveElement::new(move |bounds, window, _cx| {
                let ox: f32 = bounds.origin.x.into();
                let oy: f32 = bounds.origin.y.into();
                let w: f32 = bounds.size.width.into();
                let h: f32 = bounds.size.height.into();
                let mid = h / 2.0;

                window.paint_quad(fill(bounds, bg));
                window.paint_quad(fill(Bounds { origin: point(px(ox), px(oy + mid - 0.5)), size: size(px(w), px(1.0)) }, grid));
                window.paint_quad(fill(Bounds { origin: point(px(ox + w / 2.0 - 0.5), px(oy)), size: size(px(1.0), px(h)) }, grid));

                if let Some(p) = pitch {
                    let freq = p.frequency();
                    let cycles = 2.0 + 4.0 * (zoom / 5.0).clamp(0.0, 1.0);
                    let t_scale = cycles / (freq * w as f64);
                    let t_offset = -cycles / (2.0 * freq);
                    let (cr, _cg, _cb) = p.color();
                    let wave_color = Hsla { h: (cr * 360.0).rem_euclid(360.0), s: 0.7, l: 0.6, a: 1.0 };

                    let n = 300;
                    for i in 0..n {
                        let x0 = i as f64 / n as f64 * w as f64;
                        let x1 = (i + 1) as f64 / n as f64 * w as f64;
                        let t0 = x0 * t_scale + t_offset;
                        let t1 = x1 * t_scale + t_offset;
                        let y0 = mid as f64 - (TAU * freq * t0 + phase).sin() * AMPLITUDE * mid as f64;
                        let y1 = mid as f64 - (TAU * freq * t1 + phase).sin() * AMPLITUDE * mid as f64;
                        let top = y0.min(y1) as f32 - line_w / 2.0;
                        let bot = y0.max(y1) as f32 + line_w / 2.0;
                        window.paint_quad(fill(Bounds {
                            origin: point(px(ox + x0 as f32), px(oy + top)),
                            size: size(px((x1 - x0) as f32), px(bot - top)),
                        }, wave_color));
                    }
                }
            })
            .w_full().h(px(160.0)).rounded(px(6.0)).border_1().border_color(Hsla { h: 0.0, s: 0.0, l: 0.2, a: 1.0 })
        )
        .child(div().text_size(px(11.0)).px(px(8.0)).child(label_text))
}

fn combo_wave(pitches: Vec<Pitch>, phase: f64, zoom: f64) -> impl IntoElement {
    let bg = Hsla { h: 0.0, s: 0.0, l: 0.07, a: 1.0 };
    let grid = Hsla { h: 0.0, s: 0.0, l: 0.3, a: 0.6 };
    let combo_color = Hsla { h: 200.0, s: 0.8, l: 0.65, a: 1.0 };
    let base_color = Hsla { h: 40.0, s: 0.8, l: 0.6, a: 0.4 };
    let line_w = 2.0f32;

    let base_label = if !pitches.is_empty() {
        format!("基频 {:.1} Hz", harmonic_base(&pitches))
    } else {
        String::new()
    };
    let pitch_label = if !pitches.is_empty() {
        pitches.iter().map(|p| p.label()).collect::<Vec<_>>().join(" + ")
    } else {
        String::new()
    };

    let keyboard_pitches = pitches.clone();

    div().flex().flex_col().w_full()
        .child(
            WaveElement::new(move |bounds, window, _cx| {
                let ox: f32 = bounds.origin.x.into();
                let oy: f32 = bounds.origin.y.into();
                let w: f32 = bounds.size.width.into();
                let h: f32 = bounds.size.height.into();
                let h_wave = (h - KEYBOARD_H).max(1.0);
                let mid = h_wave / 2.0;

                window.paint_quad(fill(bounds, bg));
                window.paint_quad(fill(Bounds { origin: point(px(ox), px(oy + mid - 0.5)), size: size(px(w), px(1.0)) }, grid));
                window.paint_quad(fill(Bounds { origin: point(px(ox + w / 2.0 - 0.5), px(oy)), size: size(px(1.0), px(h_wave)) }, grid));

                if !pitches.is_empty() {
                    let base_freq = harmonic_base(&pitches);
                    let n = pitches.len() as f64;
                    let cycles = 2.0 + 4.0 * (zoom / 10.0).clamp(0.0, 1.0);
                    let t_scale = cycles / (base_freq * w as f64);
                    let t_offset = -cycles / (2.0 * base_freq);

                    for (pi, p) in pitches.iter().enumerate() {
                        let (cr, _cg, _cb) = p.color();
                        let alpha = 0.15 + 0.20 * (pi as f64 / (n - 1.0).max(1.0));
                        let amp = AMPLITUDE * 0.5;
                        let wc = Hsla { h: (cr * 360.0).rem_euclid(360.0), s: 0.6, l: 0.5, a: alpha as f32 };

                        let segs = 200;
                        for i in 0..segs {
                            let x0 = i as f64 / segs as f64 * w as f64;
                            let x1 = (i + 1) as f64 / segs as f64 * w as f64;
                            let t0 = x0 * t_scale + t_offset;
                            let t1 = x1 * t_scale + t_offset;
                            let y0 = mid as f64 - (TAU * p.frequency() * t0 + phase).sin() * amp * mid as f64;
                            let y1 = mid as f64 - (TAU * p.frequency() * t1 + phase).sin() * amp * mid as f64;
                            let top = y0.min(y1) as f32 - line_w / 2.0;
                            let bot = y0.max(y1) as f32 + line_w / 2.0;
                            window.paint_quad(fill(Bounds {
                                origin: point(px(ox + x0 as f32), px(oy + top)),
                                size: size(px((x1 - x0) as f32), px(bot - top)),
                            }, wc));
                        }
                    }

                    let combo_amp = AMPLITUDE / n.sqrt().max(1.0);
                    let segs = 300;
                    for i in 0..segs {
                        let x0 = i as f64 / segs as f64 * w as f64;
                        let x1 = (i + 1) as f64 / segs as f64 * w as f64;
                        let t0 = x0 * t_scale + t_offset;
                        let t1 = x1 * t_scale + t_offset;
                        let sum0: f64 = pitches.iter().map(|p| (TAU * p.frequency() * t0 + phase).sin()).sum();
                        let sum1: f64 = pitches.iter().map(|p| (TAU * p.frequency() * t1 + phase).sin()).sum();
                        let y0 = mid as f64 - (sum0 / n) * combo_amp * mid as f64;
                        let y1 = mid as f64 - (sum1 / n) * combo_amp * mid as f64;
                        let top = y0.min(y1) as f32 - line_w / 2.0;
                        let bot = y0.max(y1) as f32 + line_w / 2.0;
                        window.paint_quad(fill(Bounds {
                            origin: point(px(ox + x0 as f32), px(oy + top)),
                            size: size(px((x1 - x0) as f32), px(bot - top)),
                        }, combo_color));
                    }

                    let base_y = oy + mid - mid * combo_amp as f32 * 0.3;
                    let dash = 6.0f32;
                    let gap = 4.0f32;
                    let mut dx = 0.0f32;
                    while dx < w {
                        let ex = (dx + dash).min(w);
                        window.paint_quad(fill(Bounds {
                            origin: point(px(ox + dx), px(base_y - 0.5)),
                            size: size(px(ex - dx), px(1.0)),
                        }, base_color));
                        dx = ex + gap;
                    }
                }

                draw_keyboard(window, ox, oy + h_wave, w, KEYBOARD_H, &keyboard_pitches);
            })
            .w_full().h(px(230.0)).rounded(px(6.0)).border_1().border_color(Hsla { h: 0.0, s: 0.0, l: 0.2, a: 1.0 })
        )
        .child(div().flex().justify_between().px(px(8.0))
            .child(div().text_size(px(11.0)).child(pitch_label))
            .child(div().text_size(px(11.0)).child(base_label)))
}

/// 底部钢琴键指示条：高亮当前勾选的音
fn draw_keyboard(
    window: &mut Window,
    ox: f32,
    oy: f32,
    w: f32,
    kb_h: f32,
    checked: &[Pitch],
) {
    let white_order = [
        PitchClass::C, PitchClass::D, PitchClass::E, PitchClass::F,
        PitchClass::G, PitchClass::A, PitchClass::B,
    ];
    let wk_w = w / (3 * WHITE_PER_OCTAVE) as f32;
    let bk_w = wk_w * 0.55;
    let bk_h = kb_h * 0.62;

    // 背景
    window.paint_quad(fill(
        Bounds { origin: point(px(ox), px(oy)), size: size(px(w), px(kb_h)) },
        Hsla { h: 0.0, s: 0.0, l: 0.04, a: 1.0 },
    ));

    for (oi, &octave) in [Octave::Three, Octave::Four, Octave::Five].iter().enumerate() {
        for (wi, &pc) in white_order.iter().enumerate() {
            let p = Pitch { class: pc, octave };
            let x = (oi * WHITE_PER_OCTAVE + wi) as f32 * wk_w;
            let color = if checked.contains(&p) {
                pitch_hsla(p)
            } else {
                Hsla { h: 220.0, s: 0.10, l: 0.16, a: 1.0 }
            };
            window.paint_quad(fill(
                Bounds { origin: point(px(ox + x), px(oy)), size: size(px(wk_w), px(kb_h)) },
                color,
            ));
        }
    }

    let black_positions: [(PitchClass, f32); 5] = [
        (PitchClass::Cs, 0.5),
        (PitchClass::Ds, 1.5),
        (PitchClass::Fs, 3.5),
        (PitchClass::Gs, 4.5),
        (PitchClass::As, 5.5),
    ];
    for (oi, &octave) in [Octave::Three, Octave::Four, Octave::Five].iter().enumerate() {
        for &(pc, offset) in black_positions.iter() {
            let p = Pitch { class: pc, octave };
            let x = (oi * WHITE_PER_OCTAVE) as f32 * wk_w + offset * wk_w - bk_w / 2.0;
            let color = if checked.contains(&p) {
                pitch_hsla(p)
            } else {
                Hsla { h: 220.0, s: 0.15, l: 0.08, a: 1.0 }
            };
            window.paint_quad(fill(
                Bounds { origin: point(px(ox + x), px(oy)), size: size(px(bk_w), px(bk_h)) },
                color,
            ));
        }
    }
}

// ── 辅助组件 ──────────────────────────────────────────────

fn info_col(label: &str, color: Hsla, value: String) -> impl IntoElement {
    div().flex().flex_col().gap(px(2.0))
        .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(color).child(label.to_string()))
        .child(div().text_size(px(13.0)).font_family("Consolas, monospace").child(value))
}

fn slider_row(label: &str, val: f32, suffix: &str, state: &Entity<SliderState>) -> impl IntoElement {
    div().flex().flex_col().gap(px(4.0)).w(px(200.0))
        .child(div().text_size(px(11.0)).child(format!("{}: {:.1}{}", label, val, suffix)))
        .child(Slider::new(state).w(px(180.0)))
}
