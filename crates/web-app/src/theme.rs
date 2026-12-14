use crate::audio::{VoiceCue, VoicePlayer};
use curriculum::Domain;
use eframe::egui;

pub const INK: egui::Color32 = egui::Color32::from_rgb(24, 48, 55);
pub const MUTED: egui::Color32 = egui::Color32::from_rgb(79, 101, 101);
const PAPER: egui::Color32 = egui::Color32::from_rgb(247, 246, 238);
const CARD: egui::Color32 = egui::Color32::from_rgb(255, 254, 248);
const BORDER: egui::Color32 = egui::Color32::from_rgb(219, 224, 214);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PicoMood {
    Normal,
    Happy,
    Surprised,
}

/// 子ども向け・絵本風の明るいカスタムテーマを適用
pub fn apply_storybook_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = PAPER;
    visuals.window_fill = CARD;
    visuals.extreme_bg_color = egui::Color32::from_rgb(229, 238, 233);
    visuals.faint_bg_color = egui::Color32::from_rgb(249, 249, 242);

    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(10);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, INK);

    visuals.widgets.inactive.bg_fill = CARD;
    visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(232, 240, 233);
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(10);

    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(221, 241, 231);
    visuals.widgets.hovered.bg_stroke =
        egui::Stroke::new(1.5, egui::Color32::from_rgb(32, 119, 113));
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(10);

    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(192, 228, 211);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, INK);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(10);
    visuals.selection.bg_fill = egui::Color32::from_rgb(209, 236, 225);
    visuals.selection.stroke = egui::Stroke::new(1.5, INK);

    let mut style = (*ctx.style_of(egui::Theme::Light)).clone();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style
        .text_styles
        .insert(egui::TextStyle::Heading, egui::FontId::proportional(22.0));
    style
        .text_styles
        .insert(egui::TextStyle::Body, egui::FontId::proportional(15.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, egui::FontId::proportional(15.0));
    ctx.set_style_of(egui::Theme::Light, style);
}

/// 各島のテーマカラー
pub fn domain_accent(domain: Domain) -> egui::Color32 {
    match domain {
        Domain::ScratchLesson => egui::Color32::from_rgb(35, 100, 159),
        Domain::ComputationalThinking => egui::Color32::from_rgb(145, 76, 17),
        Domain::InfoDesign => egui::Color32::from_rgb(22, 110, 79),
        Domain::DeviceAndData => egui::Color32::from_rgb(103, 70, 157),
        Domain::MoralAndSecurity => egui::Color32::from_rgb(161, 63, 93),
    }
}

/// 影付きの白いカードフレーム
pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(CARD)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .corner_radius(14.0)
        .inner_margin(egui::Margin::same(14))
        .shadow(egui::Shadow {
            offset: [0, 4],
            blur: 10,
            spread: 0,
            color: egui::Color32::from_black_alpha(18),
        })
}

/// 光沢のあるカラーアクションボタン（低学年でも押しやすい大きめサイズ＋ホバー指カーソル）
pub fn pill_button(ui: &mut egui::Ui, label: &str, fill: egui::Color32) -> egui::Response {
    let lightness =
        f32::from(fill.r()) * 0.2126 + f32::from(fill.g()) * 0.7152 + f32::from(fill.b()) * 0.0722;
    let text_color = if lightness > 145.0 {
        INK
    } else {
        egui::Color32::WHITE
    };
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .color(text_color)
                .size(16.0)
                .strong(),
        )
        .fill(fill)
        .wrap()
        .stroke(egui::Stroke::new(1.5, fill.linear_multiply(0.8)))
        .corner_radius(20.0)
        .min_size(egui::vec2(44.0, 44.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn highlight_target(ui: &egui::Ui, response: &egui::Response) {
    ui.painter().rect_stroke(
        response.rect.expand(2.0),
        12.0,
        egui::Stroke::new(3.0, egui::Color32::from_rgb(242, 171, 40)),
        egui::StrokeKind::Outside,
    );
}

/// クリア時の紙吹雪（コンフェッティ）パーティクルシステム（Pure Rust）
pub struct ConfettiParticle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    size: f32,
    color: egui::Color32,
    life: f32,
}

#[derive(Default)]
pub struct ConfettiSystem {
    particles: Vec<ConfettiParticle>,
}

impl ConfettiSystem {
    pub fn burst(&mut self, center: egui::Pos2) {
        let colors = [
            egui::Color32::from_rgb(255, 95, 110),
            egui::Color32::from_rgb(255, 195, 45),
            egui::Color32::from_rgb(70, 210, 130),
            egui::Color32::from_rgb(65, 165, 255),
            egui::Color32::from_rgb(175, 105, 255),
        ];
        for i in 0..55 {
            let angle = (i as f32 / 55.0) * std::f32::consts::TAU + (i % 7) as f32 * 0.13;
            let speed = 120.0 + ((i * 37) % 180) as f32;
            self.particles.push(ConfettiParticle {
                x: center.x,
                y: center.y,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed - 120.0,
                size: 6.0 + (i % 5) as f32 * 1.5,
                color: colors[i % colors.len()],
                life: 1.8 + (i % 4) as f32 * 0.25,
            });
        }
    }

    pub fn update_and_draw(&mut self, ctx: &egui::Context) {
        if self.particles.is_empty() {
            return;
        }
        let dt = ctx.input(|i| i.stable_dt).min(0.05);
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("confetti_layer"),
        ));

        for p in &mut self.particles {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += 320.0 * dt; // 重力
            p.life -= dt;
            let alpha = (p.life / 1.5).clamp(0.0, 1.0);
            let col = p.color.linear_multiply(alpha);
            painter.rect_filled(
                egui::Rect::from_center_size(
                    egui::pos2(p.x, p.y),
                    egui::vec2(p.size, p.size * 0.65),
                ),
                2.0,
                col,
            );
        }
        self.particles.retain(|p| p.life > 0.0);
        if !self.particles.is_empty() {
            ctx.request_repaint();
        }
    }
}

/// Pure Rust ベクター描画による「ピコ」アイコン（迷路グリッドやガイドで共通利用）
pub fn draw_pico_avatar(p: &egui::Painter, c: egui::Pos2, scale: f32, mood: PicoMood) {
    // アンテナ
    p.line_segment(
        [
            egui::pos2(c.x, c.y - 20.0 * scale),
            egui::pos2(c.x, c.y - 29.0 * scale),
        ],
        egui::Stroke::new(2.5 * scale, egui::Color32::from_rgb(76, 151, 255)),
    );
    p.circle_filled(
        egui::pos2(c.x, c.y - 30.0 * scale),
        4.0 * scale,
        egui::Color32::from_rgb(255, 160, 40),
    );

    // 頭（白＋水色縁）
    let head = egui::Rect::from_center_size(c, egui::vec2(46.0 * scale, 38.0 * scale));
    p.rect_filled(head, 14.0 * scale, egui::Color32::WHITE);
    p.rect_stroke(
        head,
        14.0 * scale,
        egui::Stroke::new(2.5 * scale, egui::Color32::from_rgb(76, 151, 255)),
        egui::StrokeKind::Inside,
    );

    // 顔ディスプレイ（濃紺）
    let screen = egui::Rect::from_center_size(
        egui::pos2(c.x, c.y + 1.0 * scale),
        egui::vec2(34.0 * scale, 24.0 * scale),
    );
    p.rect_filled(screen, 8.0 * scale, egui::Color32::from_rgb(28, 42, 68));

    let eye_col = egui::Color32::from_rgb(100, 235, 255);
    match mood {
        PicoMood::Normal => {
            p.circle_filled(
                egui::pos2(c.x - 7.5 * scale, c.y - 1.0 * scale),
                3.2 * scale,
                eye_col,
            );
            p.circle_filled(
                egui::pos2(c.x + 7.5 * scale, c.y - 1.0 * scale),
                3.2 * scale,
                eye_col,
            );
            p.line_segment(
                [
                    egui::pos2(c.x - 4.0 * scale, c.y + 6.0 * scale),
                    egui::pos2(c.x + 4.0 * scale, c.y + 6.0 * scale),
                ],
                egui::Stroke::new(2.0 * scale, eye_col),
            );
        }
        PicoMood::Happy => {
            for sx in [-7.5_f32, 7.5_f32] {
                p.line_segment(
                    [
                        egui::pos2(c.x + (sx - 3.5) * scale, c.y),
                        egui::pos2(c.x + sx * scale, c.y - 3.5 * scale),
                    ],
                    egui::Stroke::new(2.2 * scale, eye_col),
                );
                p.line_segment(
                    [
                        egui::pos2(c.x + sx * scale, c.y - 3.5 * scale),
                        egui::pos2(c.x + (sx + 3.5) * scale, c.y),
                    ],
                    egui::Stroke::new(2.2 * scale, eye_col),
                );
            }
            p.circle_filled(
                egui::pos2(c.x - 11.0 * scale, c.y + 4.0 * scale),
                2.5 * scale,
                egui::Color32::from_rgb(255, 130, 160),
            );
            p.circle_filled(
                egui::pos2(c.x + 11.0 * scale, c.y + 4.0 * scale),
                2.5 * scale,
                egui::Color32::from_rgb(255, 130, 160),
            );
            p.circle_filled(
                egui::pos2(c.x, c.y + 6.0 * scale),
                3.0 * scale,
                egui::Color32::from_rgb(255, 220, 90),
            );
        }
        PicoMood::Surprised => {
            p.circle_stroke(
                egui::pos2(c.x - 7.5 * scale, c.y - 1.0 * scale),
                4.0 * scale,
                egui::Stroke::new(2.0 * scale, egui::Color32::from_rgb(255, 210, 80)),
            );
            p.circle_stroke(
                egui::pos2(c.x + 7.5 * scale, c.y - 1.0 * scale),
                4.0 * scale,
                egui::Stroke::new(2.0 * scale, egui::Color32::from_rgb(255, 210, 80)),
            );
            p.circle_filled(
                egui::pos2(c.x, c.y + 6.5 * scale),
                3.0 * scale,
                egui::Color32::from_rgb(255, 120, 120),
            );
        }
    }
}

/// Pure Rust ベクター描画による「ピコ」と表情差分（通常・うれしい・びっくり）＋ふきだし
pub fn draw_pico_guide(
    ui: &mut egui::Ui,
    mood: PicoMood,
    message: &str,
    voice: &mut VoicePlayer,
    cue: VoiceCue,
) {
    voice.guide(cue);
    let t = ui.ctx().input(|i| i.time) as f32;
    let bob = (t * 3.0).sin() * 2.5;

    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(64.0, 64.0), egui::Sense::hover());
            let p = ui.painter_at(rect);
            let c = egui::pos2(rect.center().x, rect.center().y + bob);
            draw_pico_avatar(&p, c, 1.0, mood);

            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("ピコ")
                            .strong()
                            .size(13.0)
                            .color(egui::Color32::from_rgb(56, 148, 255)),
                    );
                    voice_button(ui, voice, cue, "▶ きく");
                });
                ui.label(egui::RichText::new(message).size(16.0).strong());
            });
        });
    });
}

pub fn voice_button(ui: &mut egui::Ui, voice: &mut VoicePlayer, cue: VoiceCue, label: &str) {
    if ui
        .add_enabled(
            voice.enabled,
            egui::Button::new(label).min_size(egui::vec2(44.0, 44.0)),
        )
        .clicked()
    {
        voice.play(cue);
    }
}

pub fn spoken_choice(
    ui: &mut egui::Ui,
    voice: &mut VoicePlayer,
    cue: VoiceCue,
    label: &str,
    color: egui::Color32,
) -> bool {
    ui.horizontal(|ui| {
        voice_button(ui, voice, cue, "▶ きく");
        pill_button(ui, label, color).clicked()
    })
    .inner
}
