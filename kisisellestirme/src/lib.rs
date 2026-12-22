//! Kilim Kişiselleştirme — Windows'un Kişiselleştirme > Temalar sayfası gibi: bütün Kilim
//! uygulamalarının ortak temasını (görünüm, kenarlık, aydınlık, tema paketi) seçer ve hangi
//! uygulamanın kendi temasını tuttuğunu gösterir. Pencerenin kendisi de ortak temayı izler; seçim
//! açık Kilim uygulamalarına kısa sürede geçer (`TemaTercihi::ortaktan_tazele`).

use egui::{Color32, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};
use kilim_tema::ortak::{self, TercihKaynagi, ORTAK};
use kilim_tema::{Aydinlik, Gorunum, TemaPaketi, TemaTercihi, Varyant};

/// Bu pencerenin kayıt adı (uygulama listesinde gösterilmez).
pub const UYGULAMA: &str = "kilim-kisisellestirme";

/// Seçilebilir temalar: görünüm + kenarlık.
const TEMALAR: [(Gorunum, Varyant, &str); 3] = [
    (
        Gorunum::Kilim,
        Varyant::CamGobegiAltin,
        "Kilim · cam göbeği + altın",
    ),
    (
        Gorunum::Kilim,
        Varyant::KirmiziYesil,
        "Kilim · kırmızı + yeşil",
    ),
    (Gorunum::Sade, Varyant::CamGobegiAltin, "Sade (dokusuz)"),
];

pub struct Kisisellestirme {
    pub tercih: TemaTercihi,
    uygulamalar: Vec<(String, TercihKaynagi)>,
    paketler: Vec<TemaPaketi>,
    durum: Option<String>,
    /// `false`: kayıtlara yazılmaz (başsız sınama).
    kalici: bool,
}

impl Kisisellestirme {
    /// Ortak temayı okur (bu pencere her zaman ortak temayı izler) ve listeleri doldurur.
    pub fn yeni(ctx: &egui::Context) -> Self {
        let tercih = TemaTercihi::yukle(UYGULAMA, TemaTercihi::varsayilan(Varyant::CamGobegiAltin));
        kilim_tema::giydir(ctx, &tercih);
        let mut k = Self::kayitsiz(tercih);
        k.kalici = true;
        k.listeleri_tazele();
        k
    }

    /// Kayıtlara dokunmayan örnek (başsız sınama için).
    pub fn kayitsiz(tercih: TemaTercihi) -> Self {
        Self {
            tercih,
            uygulamalar: Vec::new(),
            paketler: Vec::new(),
            durum: None,
            kalici: false,
        }
    }

    fn listeleri_tazele(&mut self) {
        self.uygulamalar = ortak::uygulamalar()
            .into_iter()
            .filter(|(ad, _)| ad != UYGULAMA)
            .collect();
        self.paketler = paketler();
    }

    /// Ortak temayı kaydeder; açık Kilim uygulamaları kayıttan alır.
    fn kaydet(&mut self, ctx: &egui::Context) {
        kilim_tema::iki_temayi_kur(ctx);
        self.tercih.uygula(ctx);
        if !self.kalici {
            return;
        }
        self.durum = Some(match self.tercih.kaydet_sonuc(UYGULAMA) {
            Ok(()) => "Ortak tema kaydedildi; açık Kilim uygulamaları birazdan geçer.".to_owned(),
            Err(e) => format!("Ortak tema kaydedilemedi: {e}"),
        });
    }

    pub fn ciz(&mut self, ui: &mut Ui) {
        if self.tercih.ortaktan_tazele(ui.ctx()) {
            self.listeleri_tazele();
        }
        let tercih = self.tercih;
        kilim_tema::cerceve_kalinlikli(ui, &tercih, 14.0, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| self.icerik(ui));
            });
        });
    }

    fn icerik(&mut self, ui: &mut Ui) {
        ui.heading("Kilim Kişiselleştirme");
        ui.label("Buradaki seçim bütün Kilim uygulamalarının ortak temasıdır. Bir uygulama Tema menüsünde \"Ortak tema\" işaretini kaldırırsa kendi temasını tutar.");
        ui.add_space(10.0);

        ui.label(RichText::new("Tema").strong());
        let mut secilen = None;
        ui.horizontal_wrapped(|ui| {
            for (g, v, ad) in TEMALAR {
                let secili =
                    self.tercih.gorunum == g && (g == Gorunum::Sade || self.tercih.varyant == v);
                if tema_karti(ui, g, v, ad, secili).clicked() && !secili {
                    secilen = Some((g, v));
                }
            }
        });
        if let Some((g, v)) = secilen {
            self.tercih.gorunum = g;
            if g == Gorunum::Kilim {
                self.tercih.varyant = v;
            }
            self.kaydet(ui.ctx());
        }
        ui.add_space(8.0);

        ui.label(RichText::new("Aydınlık").strong());
        let once = self.tercih.aydinlik;
        ui.horizontal(|ui| {
            kilim_tema::secim(
                ui,
                &mut self.tercih.aydinlik,
                Aydinlik::Sistem,
                "Sistemi izle",
            );
            kilim_tema::secim(ui, &mut self.tercih.aydinlik, Aydinlik::Acik, "Açık");
            kilim_tema::secim(ui, &mut self.tercih.aydinlik, Aydinlik::Koyu, "Koyu");
        });
        if self.tercih.aydinlik != once {
            self.kaydet(ui.ctx());
        }
        ui.add_space(8.0);

        self.paket_bolumu(ui);
        ui.add_space(8.0);
        self.uygulama_bolumu(ui);

        if let Some(d) = &self.durum {
            ui.add_space(8.0);
            ui.label(RichText::new(d).italics());
        }
    }

    fn paket_bolumu(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Tema paketi").strong());
        let etkin = kilim_tema::etkin_paket().map(|p| p.id);
        let mut sec: Option<Option<TemaPaketi>> = None;
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(etkin.is_none(), "Yerleşik").clicked() && etkin.is_some() {
                sec = Some(None);
            }
            for p in &self.paketler {
                let secili = etkin.as_deref() == Some(p.id.as_str());
                if ui.selectable_label(secili, &p.ad).clicked() && !secili {
                    sec = Some(Some(p.clone()));
                }
            }
        });
        if self.paketler.is_empty() {
            ui.label(
                RichText::new(
                    "Başka paket yok: uygulamaların kaydettiği .tema dosyaları burada listelenir.",
                )
                .small(),
            );
        }
        let Some(secim) = sec else {
            return;
        };
        if self.kalici {
            match &secim {
                Some(p) => kilim_tema::etkin_paketi_kaydet(ORTAK, p),
                None => kilim_tema::etkin_paketi_sil(ORTAK),
            }
        }
        if let Some(p) = &secim {
            self.tercih.varyant = p.kenarlik;
        }
        kilim_tema::paketi_kur(secim);
        self.kaydet(ui.ctx());
    }

    fn uygulama_bolumu(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Uygulamalar").strong());
        if self.uygulamalar.is_empty() {
            ui.label("Henüz tema kaydeden Kilim uygulaması yok.");
            return;
        }
        let mut dondur = None;
        egui::Grid::new("kisisellestirme_uygulamalar")
            .num_columns(3)
            .spacing([16.0, 6.0])
            .show(ui, |ui| {
                for (ad, k) in &self.uygulamalar {
                    ui.label(ad);
                    match k {
                        TercihKaynagi::Ortak => {
                            ui.label("Ortak tema");
                            ui.label("");
                        }
                        TercihKaynagi::Ozel => {
                            ui.label("Kendi teması");
                            if ui
                                .add_enabled(self.kalici, egui::Button::new("Ortak temaya döndür"))
                                .clicked()
                            {
                                dondur = Some(ad.clone());
                            }
                        }
                    }
                    ui.end_row();
                }
            });
        if let Some(ad) = dondur {
            self.durum = Some(match ortak::kaynagi_degistir(&ad, TercihKaynagi::Ortak) {
                Ok(()) => format!("{ad} ortak temaya döndü."),
                Err(e) => format!("{ad} döndürülemedi: {e}"),
            });
            self.listeleri_tazele();
        }
    }
}

/// Önizleme kartı: o temanın zemini, yazısı, vurgusu ve (Kilim'de) kenarlığı.
fn tema_karti(ui: &mut Ui, g: Gorunum, v: Varyant, ad: &str, secili: bool) -> egui::Response {
    let koyu = ui.visuals().dark_mode;
    let k = if koyu {
        kilim_tema::koyu()
    } else {
        kilim_tema::acik()
    };
    let (rect, cevap) = ui.allocate_exact_size(Vec2::new(210.0, 104.0), Sense::click());
    let cevap = cevap.on_hover_text(ad);
    let boya = ui.painter_at(rect);
    boya.rect_filled(rect, 6.0, k.zem);
    let ic = if g == Gorunum::Kilim {
        kilim_tema::kenarlik_ciz(&boya, rect, v, 10.0);
        rect.shrink(12.0)
    } else {
        rect.shrink(6.0)
    };
    let vurgu = v.vurgu(koyu);
    let serit = Rect::from_min_size(ic.left_top(), Vec2::new(ic.width(), 16.0));
    boya.rect_filled(serit, 3.0, k.yuzey);
    boya.rect_filled(
        Rect::from_min_size(serit.left_top() + Vec2::new(4.0, 4.0), Vec2::new(36.0, 8.0)),
        2.0,
        vurgu,
    );
    boya.text(
        ic.left_top() + Vec2::new(4.0, 22.0),
        egui::Align2::LEFT_TOP,
        ad,
        egui::FontId::proportional(12.0),
        k.murekkep,
    );
    let cizgi = if secili {
        Stroke::new(3.0, vurgu)
    } else if cevap.hovered() {
        Stroke::new(1.5, k.cizgi_koyu)
    } else {
        Stroke::new(1.0, k.cizgi)
    };
    boya.rect_stroke(rect, 6.0, cizgi, StrokeKind::Inside);
    if secili {
        boya.circle_filled(rect.right_bottom() - Vec2::splat(14.0), 7.0, vurgu);
        boya.text(
            rect.right_bottom() - Vec2::splat(14.0),
            egui::Align2::CENTER_CENTER,
            "✔",
            egui::FontId::proportional(10.0),
            Color32::WHITE,
        );
    }
    cevap.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, secili, ad));
    cevap
}

/// Kayıt dizinindeki çözülebilen tema paketleri (ortak paket dışında), ada göre; aynı kimlik bir kez.
fn paketler() -> Vec<TemaPaketi> {
    let Some(d) = ortak::dizin() else {
        return Vec::new();
    };
    let Ok(girdiler) = std::fs::read_dir(d) else {
        return Vec::new();
    };
    let mut liste: Vec<TemaPaketi> = girdiler
        .filter_map(Result::ok)
        .map(|g| g.path())
        .filter(|y| {
            y.extension().is_some_and(|u| u == "tema") && y.file_stem().is_some_and(|a| a != ORTAK)
        })
        .filter_map(|y| std::fs::read_to_string(y).ok())
        .filter_map(|m| TemaPaketi::coz(&m).ok())
        .collect();
    liste.sort_by(|a, b| a.ad.cmp(&b.ad));
    liste.dedup_by(|a, b| a.id == b.id);
    liste
}

#[cfg(test)]
mod sinama {
    use super::*;
    use egui_kittest::kittest::Queryable;

    /// Pencere kayıtlara dokunmadan çizilir; üç tema kartı ve aydınlık seçimi görünür, seçili kart
    /// erişilebilirlikte seçili.
    #[test]
    fn kartlar_ve_aydinlik_gorunur() {
        let t = TemaTercihi {
            aydinlik: Aydinlik::Koyu,
            ..TemaTercihi::varsayilan(Varyant::KirmiziYesil)
        };
        let mut h = egui_kittest::Harness::builder()
            .with_size(egui::vec2(820.0, 640.0))
            .build_ui_state(
                |ui, k: &mut Kisisellestirme| k.ciz(ui),
                Kisisellestirme::kayitsiz(t),
            );
        h.run();
        for (_, _, ad) in TEMALAR {
            assert!(h.query_by_label(ad).is_some(), "{ad}");
        }
        assert!(h.query_by_label("Sistemi izle").is_some());
        h.get_by_label("Sade (dokusuz)").click();
        h.run();
        assert_eq!(h.state().tercih.gorunum, Gorunum::Sade);
    }
}
