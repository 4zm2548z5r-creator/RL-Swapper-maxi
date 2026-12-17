//! Start screen with one big tile per task.
use super::*;

impl RLSwapperGui {
    pub(crate) fn render_home(&mut self, ui: &mut egui::Ui) {
        let de = lang::german();
        ui.add_space(12.0);
        ui.label(egui::RichText::new(if de { "Was willst du ändern?" } else { "What do you want to change?" }).size(22.0).strong().color(egui::Color32::WHITE));
        ui.add_space(12.0);
        let tiles = [
            (ActiveTab::Decals, "Auto gestalten", "Design your car"),
            (ActiveTab::MatchBall, "Ball", "Ball"),
            (ActiveTab::Skyboxes, "Himmel", "Sky"),
            (ActiveTab::Cosmetics, "Items tauschen", "Swap items"),
            (ActiveTab::FlagsAndLoading, "Ladebildschirm", "Loading screen"),
            (ActiveTab::Presets, "Meine Loadouts", "My loadouts"),
        ];
        let w = ((ui.available_width() - 16.0) / 2.0).max(140.0);
        egui::Grid::new("home_tiles").spacing([12.0, 12.0]).show(ui, |ui| {
            for (i, (tab, g, e)) in tiles.into_iter().enumerate() {
                let text = egui::RichText::new(if de { g } else { e }).size(17.0).color(egui::Color32::WHITE);
                let tile = egui::Button::new(text).min_size(egui::vec2(w, 90.0)).rounding(12.0).fill(egui::Color32::from_rgb(24, 26, 38));
                if ui.add(tile).clicked() {
                    self.active_tab = tab;
                    self.show_home = false;
                }
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    }
}
