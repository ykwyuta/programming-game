use curriculum::Domain;
use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PicoMood {
    Normal,
    Happy,
    Surprised,
}

/// 子ども向け・絵本風の明るいカスタムテーマを適用
pub fn apply_storybook_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = egui::Color32::from_rgb(242, 248, 255);
    visuals.window_fill = egui::Color32::WHITE;
    visuals.extreme_bg_color = egui::Color32::from_rgb(232, 242, 252);
    visuals.faint_bg_color = egui::Color32::from_rgb(247, 251, 255);

    visuals.widgets.noninteractive.bg_fill = egui::Color32::WHITE;
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(10);
    visuals.widgets.noninteractive.fg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(42, 54, 74));

    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(255, 255, 255);
    visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(235, 244, 255);
    visuals.widgets.inactive.bg_stroke =
        egui::Stroke::new(1.5, egui::Color32::from_rgb(190, 212, 238));
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(10);

    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(224, 240, 255);
    visuals.widgets.hovered.bg_stroke =
        egui::Stroke::new(2.0, egui::Color32::from_rgb(76, 151, 255));
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(10);

    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(76, 151, 255);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, egui::Color32::WHITE);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(10);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::proportional(22.0),
    );
    style
        .text_styles
        .insert(egui::TextStyle::Body, egui::FontId::proportional(15.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, egui::FontId::proportional(15.0));
    ctx.set_style(style);
}

/// 各島のテーマカラー
pub fn domain_accent(domain: Domain) -> egui::Color32 {
    match domain {
        Domain::ScratchLesson => egui::Color32::from_rgb(56, 148, 255),
        Domain::ComputationalThinking => egui::Color32::from_rgb(255, 148, 36),
        Domain::InfoDesign => egui::Color32::from_rgb(38, 184, 124),
        Domain::DeviceAndData => egui::Color32::from_rgb(148, 92, 242),
        Domain::MoralAndSecurity => egui::Color32::from_rgb(242, 92, 128),
    }
}

/// 影付きの白いカードフレーム
pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(egui::Color32::WHITE)
        .stroke(egui::Stroke::new(
            1.5,
            egui::Color32::from_rgb(214, 228, 245),
        ))
        .corner_radius(14.0)
        .inner_margin(egui::Margin::same(14))
        .shadow(egui::Shadow {
            offset: [0, 4],
            blur: 10,
            spread: 0,
            color: egui::Color32::from_black_alpha(18),
        })
}

/// 光沢のあるカラーアクションボタン（ホバーで指カーソル＋色変化）
pub fn pill_button(ui: &mut egui::Ui, label: &str, fill: egui::Color32) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(label).color(egui::Color32::WHITE).strong())
            .fill(fill)
            .stroke(egui::Stroke::new(1.5, fill.linear_multiply(0.8)))
            .corner_radius(18.0),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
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
                egui::Rect::from_center_size(egui::pos2(p.x, p.y), egui::vec2(p.size, p.size * 0.65)),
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

/// Pure Rust ベクター描画による「つたえる島」エンブレムアイコン（画像生成不要）
pub fn draw_design_island_icon(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let c = rect.center();
    let r = size * 0.46;

    // バッジ外枠
    p.circle_filled(c, r, egui::Color32::from_rgb(38, 184, 124));
    p.circle_stroke(c, r, egui::Stroke::new(2.5, egui::Color32::WHITE));
    // 上部ハイライト
    p.circle_filled(
        egui::pos2(c.x, c.y - r * 0.35),
        r * 0.55,
        egui::Color32::from_white_alpha(35),
    );

    // 棒グラフ3本
    let base_y = c.y + r * 0.45;
    let bar_w = r * 0.28;
    let bars = [
        (-r * 0.48, r * 0.45, egui::Color32::from_rgb(255, 224, 92)),
        (-r * 0.14, r * 0.78, egui::Color32::from_rgb(255, 130, 92)),
        (r * 0.20, r * 0.60, egui::Color32::from_rgb(120, 220, 255)),
    ];
    for (dx, h, col) in bars {
        let br = egui::Rect::from_min_max(
            egui::pos2(c.x + dx, base_y - h),
            egui::pos2(c.x + dx + bar_w, base_y),
        );
        p.rect_filled(br, 3.0, col);
    }
}

/// Pure Rust ベクター描画による「ピコ」と表情差分（通常・うれしい・びっくり）＋ふきだし
pub fn draw_pico_guide(ui: &mut egui::Ui, mood: PicoMood, message: &str) {
    let t = ui.ctx().input(|i| i.time) as f32;
    let bob = (t * 3.0).sin() * 2.5;

    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(64.0, 64.0), egui::Sense::hover());
            let p = ui.painter_at(rect);
            let c = egui::pos2(rect.center().x, rect.center().y + bob);

            // アンテナ
            p.line_segment(
                [egui::pos2(c.x, c.y - 20.0), egui::pos2(c.x, c.y - 29.0)],
                egui::Stroke::new(2.5, egui::Color32::from_rgb(76, 151, 255)),
            );
            p.circle_filled(
                egui::pos2(c.x, c.y - 30.0),
                4.0,
                egui::Color32::from_rgb(255, 160, 40),
            );

            // 頭（白＋水色縁）
            let head = egui::Rect::from_center_size(c, egui::vec2(46.0, 38.0));
            p.rect_filled(head, 14.0, egui::Color32::WHITE);
            p.rect_stroke(
                head,
                14.0,
                egui::Stroke::new(2.5, egui::Color32::from_rgb(76, 151, 255)),
                egui::StrokeKind::Inside,
            );

            // 顔ディスプレイ（濃紺）
            let screen = egui::Rect::from_center_size(
                egui::pos2(c.x, c.y + 1.0),
                egui::vec2(34.0, 24.0),
            );
            p.rect_filled(screen, 8.0, egui::Color32::from_rgb(28, 42, 68));

            let eye_col = egui::Color32::from_rgb(100, 235, 255);
            match mood {
                PicoMood::Normal => {
                    p.circle_filled(egui::pos2(c.x - 7.5, c.y - 1.0), 3.2, eye_col);
                    p.circle_filled(egui::pos2(c.x + 7.5, c.y - 1.0), 3.2, eye_col);
                    p.line_segment(
                        [egui::pos2(c.x - 4.0, c.y + 6.0), egui::pos2(c.x + 4.0, c.y + 6.0)],
                        egui::Stroke::new(2.0, eye_col),
                    );
                }
                PicoMood::Happy => {
                    // にっこり目（^ ^）＋ほっぺ＋キラキラ
                    for sx in [-7.5_f32, 7.5_f32] {
                        p.line_segment(
                            [egui::pos2(c.x + sx - 3.5, c.y), egui::pos2(c.x + sx, c.y - 3.5)],
                            egui::Stroke::new(2.2, eye_col),
                        );
                        p.line_segment(
                            [egui::pos2(c.x + sx, c.y - 3.5), egui::pos2(c.x + sx + 3.5, c.y)],
                            egui::Stroke::new(2.2, eye_col),
                        );
                    }
                    p.circle_filled(
                        egui::pos2(c.x - 11.0, c.y + 4.0),
                        2.5,
                        egui::Color32::from_rgb(255, 130, 160),
                    );
                    p.circle_filled(
                        egui::pos2(c.x + 11.0, c.y + 4.0),
                        2.5,
                        egui::Color32::from_rgb(255, 130, 160),
                    );
                    p.circle_filled(egui::pos2(c.x, c.y + 6.0), 3.0, egui::Color32::from_rgb(255, 220, 90));
                    // キラキラ
                    p.text(
                        egui::pos2(c.x + 24.0, c.y - 20.0),
                        egui::Align2::CENTER_CENTER,
                        "✨",
                        egui::FontId::proportional(14.0),
                        egui::Color32::from_rgb(255, 190, 30),
                    );
                }
                PicoMood::Surprised => {
                    p.circle_stroke(
                        egui::pos2(c.x - 7.5, c.y - 1.0),
                        4.0,
                        egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 210, 80)),
                    );
                    p.circle_stroke(
                        egui::pos2(c.x + 7.5, c.y - 1.0),
                        4.0,
                        egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 210, 80)),
                    );
                    p.circle_filled(
                        egui::pos2(c.x, c.y + 6.5),
                        3.0,
                        egui::Color32::from_rgb(255, 120, 120),
                    );
                    p.text(
                        egui::pos2(c.x + 24.0, c.y - 20.0),
                        egui::Align2::CENTER_CENTER,
                        "!",
                        egui::FontId::proportional(18.0),
                        egui::Color32::from_rgb(240, 70, 70),
                    );
                }
            }

            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new("ピコ")
                        .strong()
                        .size(13.0)
                        .color(egui::Color32::from_rgb(56, 148, 255)),
                );
                ui.label(egui::RichText::new(message).size(16.0).strong());
            });
        });
    });
}
