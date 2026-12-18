//! Place pictures by hand onto the flat parts of the stock ball.
use super::*;
use image::{imageops, Rgba, RgbaImage};

#[derive(Clone, Copy)]
struct Spot {
    pos: [f32; 2], // centre, 0..1 on the texture
    width: f32,    // share of the texture width
    rot: f32,      // degrees
}

/// Centres and widths of the four parts in the stock ball texture.
const PARTS: [Spot; 4] = [
    Spot { pos: [0.203, 0.158], width: 0.36, rot: 0.0 },
    Spot { pos: [0.620, 0.670], width: 0.62, rot: 0.0 },
    Spot { pos: [0.210, 0.517], width: 0.40, rot: 0.0 },
    Spot { pos: [0.135, 0.868], width: 0.17, rot: 0.0 },
];

pub(crate) struct BallEditor {
    images: Vec<RgbaImage>,
    layers: Vec<(usize, Spot)>,
    selected: usize,
    background: [u8; 3],
    template: Option<RgbaImage>,
    show_parts: bool,
    preview: Option<egui::TextureHandle>,
}

impl BallEditor {
    pub(crate) fn new(template: Option<RgbaImage>) -> Self {
        let template = template.map(|t| imageops::resize(&t, 640, 640, imageops::FilterType::Triangle));
        Self { images: Vec::new(), layers: Vec::new(), selected: 0, background: [20, 20, 24], template, show_parts: true, preview: None }
    }

    fn compose(&self, size: u32) -> RgbaImage {
        let [r, g, b] = self.background;
        let mut out = RgbaImage::from_pixel(size, size, Rgba([r, g, b, 255]));
        let s = size as f32;
        for &(i, spot) in &self.layers {
            let img = &self.images[i];
            let (w, h) = (spot.width * s, spot.width * s * img.height() as f32 / img.width() as f32);
            let (cx, cy) = (spot.pos[0] * s, spot.pos[1] * s);
            let (sin, cos) = spot.rot.to_radians().sin_cos();
            let reach = (w.hypot(h)) / 2.0;
            let (x0, x1) = ((cx - reach).max(0.0) as u32, ((cx + reach).ceil().max(0.0) as u32).min(size));
            let (y0, y1) = ((cy - reach).max(0.0) as u32, ((cy + reach).ceil().max(0.0) as u32).min(size));
            for y in y0..y1 {
                for x in x0..x1 {
                    let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                    let u = (dx * cos + dy * sin) / w + 0.5;
                    let v = (dy * cos - dx * sin) / h + 0.5;
                    if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                        continue;
                    }
                    let fx = (u * img.width() as f32 - 0.5).max(0.0);
                    let fy = (v * img.height() as f32 - 0.5).max(0.0);
                    let (ax, ay) = (fx as u32, fy as u32);
                    let (bx, by) = ((ax + 1).min(img.width() - 1), (ay + 1).min(img.height() - 1));
                    let (tx, ty) = (fx.fract(), fy.fract());
                    let px: [f32; 4] = std::array::from_fn(|k| {
                        let at = |x, y| img.get_pixel(x, y).0[k] as f32;
                        (at(ax, ay) * (1.0 - tx) + at(bx, ay) * tx) * (1.0 - ty) + (at(ax, by) * (1.0 - tx) + at(bx, by) * tx) * ty
                    });
                    let a = px[3] / 255.0;
                    let dst = out.get_pixel_mut(x, y);
                    for k in 0..3 {
                        dst.0[k] = (px[k] * a + dst.0[k] as f32 * (1.0 - a)) as u8;
                    }
                }
            }
        }
        out
    }
}

impl RLSwapperGui {
    pub(crate) fn render_ball_editor(&mut self, ctx: &egui::Context) {
        let Some(mut ed) = self.ball_editor.take() else { return };
        let de = lang::german();
        let t = |g: &'static str, e: &'static str| if de { g } else { e };
        let (mut open, mut done, mut dirty) = (true, false, ed.preview.is_none());
        let side = (ctx.screen_rect().height() - 210.0).clamp(280.0, 640.0);
        egui::Window::new(t("Ball selbst gestalten", "Design your ball")).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label(t("Ziehen = verschieben · Mausrad = Größe · Shift+Mausrad = drehen", "Drag = move · Wheel = size · Shift+Wheel = rotate"));
            ui.horizontal(|ui| {
                if ui.button(t("Bild hinzufügen", "Add picture")).clicked() {
                    if let Some(path) = rfd::FileDialog::new().add_filter("Image", &["png", "jpg", "jpeg", "webp"]).pick_file() {
                        if let Ok(im) = image::open(path) {
                            let im = if im.width().max(im.height()) > 1024 { im.thumbnail(1024, 1024) } else { im };
                            ed.images.push(im.to_rgba8());
                            ed.layers.push((ed.images.len() - 1, PARTS[1]));
                            ed.selected = ed.layers.len() - 1;
                            dirty = true;
                        }
                    }
                }
                if ui.add_enabled(!ed.layers.is_empty(), egui::Button::new(t("Auf alle Teile", "On every part"))).clicked() {
                    let img = ed.layers[ed.selected].0;
                    ed.layers = PARTS.iter().map(|p| (img, *p)).collect();
                    ed.selected = 1;
                    dirty = true;
                }
                if ui.add_enabled(!ed.layers.is_empty(), egui::Button::new(t("Löschen", "Delete"))).clicked() {
                    ed.layers.remove(ed.selected);
                    ed.selected = ed.layers.len().saturating_sub(1);
                    dirty = true;
                }
                ui.label(t("Hintergrund", "Background"));
                dirty |= ui.color_edit_button_srgb(&mut ed.background).changed();
                dirty |= ui.checkbox(&mut ed.show_parts, t("Teile anzeigen", "Show parts")).changed();
            });
            let (rect, resp) = ui.allocate_exact_size(egui::Vec2::splat(side), egui::Sense::click_and_drag());
            let at = resp.interact_pointer_pos().map(|p| (p - rect.min) / side);
            if let (true, Some(p)) = (resp.drag_started() || resp.clicked(), at) {
                // Topmost picture whose centre area is under the cursor.
                if let Some(i) = ed.layers.iter().rposition(|(_, s)| (s.pos[0] - p.x).hypot(s.pos[1] - p.y) < s.width / 2.0) {
                    ed.selected = i;
                }
            }
            if let Some((_, spot)) = ed.layers.get_mut(ed.selected) {
                if resp.dragged() {
                    let d = resp.drag_delta() / side;
                    spot.pos = [(spot.pos[0] + d.x).clamp(0.0, 1.0), (spot.pos[1] + d.y).clamp(0.0, 1.0)];
                    dirty = true;
                }
                if resp.hovered() {
                    let (s, shift) = ui.input(|i| {
                        let d = i.raw_scroll_delta;
                        (if d.y.abs() > d.x.abs() { d.y } else { d.x }, i.modifiers.shift)
                    });
                    if s.abs() > 0.1 {
                        if shift {
                            spot.rot += s.signum() * 5.0;
                        } else {
                            spot.width = (spot.width * (1.0 + s.signum() * 0.07)).clamp(0.05, 1.5);
                        }
                        dirty = true;
                    }
                }
            }
            if dirty {
                let mut img = ed.compose(640);
                if let (true, Some(tpl)) = (ed.show_parts, ed.template.as_ref()) {
                    for (o, p) in img.pixels_mut().zip(tpl.pixels()) {
                        if p.0[..3].iter().any(|&c| c > 12) {
                            for k in 0..3 {
                                o.0[k] = ((o.0[k] as u16 * 7 + p.0[k] as u16 * 3) / 10) as u8;
                            }
                        }
                    }
                }
                ed.preview = Some(ui.ctx().load_texture("ball_editor", rgba_to_egui_image(&img), egui::TextureOptions::LINEAR));
            }
            if let Some(tex) = &ed.preview {
                let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                ui.painter().image(tex.id(), rect, uv, egui::Color32::WHITE);
            }
            done = ui.add_enabled(!ed.layers.is_empty(), egui::Button::new(t("Fertig, für den Ball übernehmen", "Done, use for the ball"))).clicked();
        });
        if done {
            self.ac_ball_packs.clear();
            self.ball_normal_img = None;
            self.ball_mask_img = None;
            self.ball_custom_img = Some(ed.compose(2048));
            self.ball_custom_path = t("Eigener Entwurf", "My design").to_string();
            self.ball_orb_dirty = true;
            self.status_is_error = false;
            self.status_text = t("Entwurf übernommen. Jetzt noch auf den Ball anwenden.", "Design ready. Now apply it to the ball.").to_string();
        } else if open {
            self.ball_editor = Some(ed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picture_lands_on_its_part_only() {
        let mut ed = BallEditor::new(None);
        ed.images.push(RgbaImage::from_pixel(8, 8, Rgba([255, 0, 0, 255])));
        ed.layers.push((0, PARTS[1]));
        let out = ed.compose(256);
        assert_eq!(out.get_pixel(159, 172).0, [255, 0, 0, 255]);
        assert_eq!(out.get_pixel(250, 5).0, [20, 20, 24, 255]);
    }
}
