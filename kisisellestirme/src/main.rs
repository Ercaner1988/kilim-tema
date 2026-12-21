//! `kilim-kisisellestirme` — bütün Kilim uygulamalarının ortak temasını seçen pencere.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use kilim_kisisellestirme::Kisisellestirme;

struct Uygulama(Kisisellestirme);

impl eframe::App for Uygulama {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.0.ciz(ui);
    }
}

fn main() -> eframe::Result {
    let secenek = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([820.0, 640.0])
            .with_min_inner_size([560.0, 420.0])
            .with_title("Kilim Kişiselleştirme"),
        ..Default::default()
    };
    eframe::run_native(
        "Kilim Kişiselleştirme",
        secenek,
        Box::new(|cc| Ok(Box::new(Uygulama(Kisisellestirme::yeni(&cc.egui_ctx))))),
    )
}
