//! Tema tercihi: seçici menü + küçük metin dosyalarında saklama. Öntanımlı olarak bütün Kilim
//! uygulamaları ortak temayı izler (`crate::ortak`); uygulamanın kendi teması seçimliktir.

use egui::{ThemePreference, Ui};

use crate::ortak::{self, TercihKaynagi};
use crate::{TemaKaynagi, Varyant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gorunum {
    /// Semerkant kâğıdı + kilim kenarlık.
    Kilim,
    /// Dokusuz: yalnız palet (zayıf GPU, sade tercih).
    Sade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aydinlik {
    Sistem,
    Acik,
    Koyu,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TemaTercihi {
    pub gorunum: Gorunum,
    pub varyant: Varyant,
    pub aydinlik: Aydinlik,
}

impl TemaTercihi {
    pub fn varsayilan(varyant: Varyant) -> Self {
        Self {
            gorunum: Gorunum::Kilim,
            varyant,
            aydinlik: Aydinlik::Sistem,
        }
    }

    pub fn kod(&self) -> String {
        let g = match self.gorunum {
            Gorunum::Kilim => "kilim",
            Gorunum::Sade => "sade",
        };
        let v = match self.varyant {
            Varyant::CamGobegiAltin => "a",
            Varyant::KirmiziYesil => "b",
        };
        let a = match self.aydinlik {
            Aydinlik::Sistem => "sistem",
            Aydinlik::Acik => "acik",
            Aydinlik::Koyu => "koyu",
        };
        format!("gorunum={g}\nvaryant={v}\naydinlik={a}\n")
    }

    /// Bilinmeyen/eksik satırlar `varsayilan`daki değeri korur.
    pub fn coz(metin: &str, varsayilan: Self) -> Self {
        let mut t = varsayilan;
        for satir in metin.lines() {
            match satir.trim().split_once('=') {
                Some(("gorunum", "kilim")) => t.gorunum = Gorunum::Kilim,
                Some(("gorunum", "sade")) => t.gorunum = Gorunum::Sade,
                Some(("varyant", "a")) => t.varyant = Varyant::CamGobegiAltin,
                Some(("varyant", "b")) => t.varyant = Varyant::KirmiziYesil,
                Some(("aydinlik", "sistem")) => t.aydinlik = Aydinlik::Sistem,
                Some(("aydinlik", "acik")) => t.aydinlik = Aydinlik::Acik,
                Some(("aydinlik", "koyu")) => t.aydinlik = Aydinlik::Koyu,
                _ => {}
            }
        }
        t
    }

    /// Tercihi okur ve tema paketini (varsa) etkin kılar. Uygulama ortak temayı izliyorsa (öntanımlı)
    /// ortak tercih ve paket gelir; ortak tema yoksa bu uygulamanın kaydından doğar. Uygulamayı bu
    /// süreç için kaydeder: Tema menüsü ortak/özel seçimini, [`Self::ortaktan_tazele`] izlemeyi
    /// buradan bilir.
    pub fn yukle(uygulama: &str, varsayilan: Self) -> Self {
        let Some(d) = ortak::dizin() else {
            return varsayilan;
        };
        ortak::yuklemeyi_damgala(&d, uygulama);
        let (t, k, dogdu) = ortak::yukle_dizinde(&d, uygulama, varsayilan);
        ortak::etkin_ayarla(uygulama, k);
        ortak::paketi_yukle(uygulama, k, dogdu);
        t
    }

    /// Kaydedemezse hatayı stderr'e yazar; eski imza uyumluluk için korunur.
    pub fn kaydet(&self, uygulama: &str) {
        if let Err(hata) = self.kaydet_sonuc(uygulama) {
            eprintln!("kilim-tema: tercih kaydedilemedi: {hata}");
        }
    }

    /// Tercihi yapılandırma dosyasına yazar; uygulama ortak temayı izliyorsa ortak temaya da (bütün
    /// Kilim uygulamaları değişir). Dosya sistemi hatalarını çağırana döndürür.
    pub fn kaydet_sonuc(&self, uygulama: &str) -> std::io::Result<()> {
        let d = ortak::dizin().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "yapılandırma dizini bulunamadı",
            )
        })?;
        let k = ortak::kaynagi(&d, uygulama);
        ortak::kaydet_dizinde(&d, uygulama, self, k)
    }

    /// Açık/koyu tercihini egui'ye bildirir; uygulamaların paleti `ctx.theme()`'i izler.
    pub fn uygula(&self, ctx: &egui::Context) {
        ctx.set_theme(match self.aydinlik {
            Aydinlik::Sistem => ThemePreference::System,
            Aydinlik::Acik => ThemePreference::Light,
            Aydinlik::Koyu => ThemePreference::Dark,
        });
        crate::varyanti_kaydet(ctx, self.varyant);
        crate::rol::gorunumu_kaydet(ctx, self.gorunum);
    }
}

/// "Tema" menüsü. Değişiklik olursa `uygula` çağrılmış olarak `true` döner (kaydetmek çağırana kalır).
pub fn tema_secici(ui: &mut Ui, tercih: &mut TemaTercihi) -> bool {
    secici(ui, tercih, None)
}

/// [`tema_secici`] + "Tema paketi" bölümü: katalogdaki paketler listelenir, seçilen
/// `uygulama` için kaydedilir ve hemen uygulanır. Katalog yalnız menü açıkken sorulur.
pub fn tema_secici_kaynakli(
    ui: &mut Ui,
    tercih: &mut TemaTercihi,
    uygulama: &str,
    kaynak: &dyn TemaKaynagi,
) -> bool {
    secici(ui, tercih, Some((uygulama, kaynak)))
}

fn secici(
    ui: &mut Ui,
    tercih: &mut TemaTercihi,
    paketler: Option<(&str, &dyn TemaKaynagi)>,
) -> bool {
    let once = *tercih;
    let mut paket_degisti = false;
    let mut kaynak_degisti = false;
    let dugme = crate::boncuklu(ui, crate::Boncuk::Kehribar, "Tema");
    // Seçimde açık kalır (görünüm + kenarlık + aydınlık tek açılışta); dışarı tıklayınca kapanır.
    let ayar = egui::containers::menu::MenuConfig::new()
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    egui::containers::menu::MenuButton::from_button(dugme)
        .config(ayar)
        .ui(ui, |ui| {
            if let Some((uygulama, k)) = ortak::etkin_uygulama() {
                kaynak_degisti = ortak_kutusu(ui, tercih, &uygulama, k);
                paket_degisti |= kaynak_degisti;
                ui.separator();
            }
            ui.label("Görünüm");
            crate::secim(
                ui,
                &mut tercih.gorunum,
                Gorunum::Kilim,
                "Kilim (kâğıt + kenarlık)",
            );
            crate::secim(ui, &mut tercih.gorunum, Gorunum::Sade, "Sade (dokusuz)");
            ui.separator();
            ui.add_enabled_ui(tercih.gorunum == Gorunum::Kilim, |ui| {
                ui.label("Kenarlık");
                crate::secim(
                    ui,
                    &mut tercih.varyant,
                    Varyant::CamGobegiAltin,
                    "Cam göbeği + altın",
                );
                crate::secim(
                    ui,
                    &mut tercih.varyant,
                    Varyant::KirmiziYesil,
                    "Kırmızı + yeşil",
                );
            });
            ui.separator();
            ui.label("Aydınlık");
            crate::secim(ui, &mut tercih.aydinlik, Aydinlik::Sistem, "Sistemi izle");
            crate::secim(ui, &mut tercih.aydinlik, Aydinlik::Acik, "Açık");
            crate::secim(ui, &mut tercih.aydinlik, Aydinlik::Koyu, "Koyu");
            if let Some((uygulama, kaynak)) = paketler {
                ui.separator();
                ui.label("Tema paketi");
                let etkin = crate::etkin_paket().map(|p| p.id);
                let hedef = ortak::paket_adi(uygulama);
                if ui.selectable_label(etkin.is_none(), "Yerleşik").clicked() && etkin.is_some() {
                    crate::paketi_kur(None);
                    crate::etkin_paketi_sil(&hedef);
                    paket_degisti = true;
                }
                for (id, ad) in kaynak.liste() {
                    let secili = etkin.as_deref() == Some(id.as_str());
                    if ui.selectable_label(secili, ad).clicked() && !secili {
                        if let Some(p) = kaynak.getir(&id) {
                            tercih.varyant = p.kenarlik;
                            crate::etkin_paketi_kaydet(&hedef, &p);
                            crate::paketi_kur(Some(p));
                            paket_degisti = true;
                        }
                    }
                }
            }
        });
    let degisti = *tercih != once || paket_degisti || kaynak_degisti;
    if degisti {
        if paket_degisti {
            crate::iki_temayi_kur(ui.ctx());
        }
        tercih.uygula(ui.ctx());
    }
    degisti
}

/// "Ortak tema" kutusu. İşaretlenince tercih ve paket ortak temadan gelir; kaldırılınca uygulama
/// o anki temayı (paketiyle) kendi teması olarak tutar. `true`: kaynak değişti (kaydetmek çağırana).
fn ortak_kutusu(ui: &mut Ui, tercih: &mut TemaTercihi, uygulama: &str, k: TercihKaynagi) -> bool {
    let mut ortakta = k == TercihKaynagi::Ortak;
    let cevap = crate::kutu(ui, &mut ortakta, "Ortak tema (bütün Kilim uygulamaları)")
        .on_hover_text(
            "İşaretliyken buradaki seçim bütün Kilim uygulamalarını değiştirir; \
         işareti kaldırınca bu uygulama kendi temasını tutar.",
        );
    if !cevap.changed() {
        return false;
    }
    if ortakta {
        ortak::etkin_ayarla(uygulama, TercihKaynagi::Ortak);
        let mut dogdu = false;
        if let Some(d) = ortak::dizin() {
            (*tercih, dogdu) = ortak::ortaga_don(&d, *tercih);
        }
        ortak::paketi_yukle(uygulama, TercihKaynagi::Ortak, dogdu);
    } else {
        ortak::etkin_ayarla(uygulama, TercihKaynagi::Ozel);
        match crate::etkin_paket() {
            Some(p) => crate::etkin_paketi_kaydet(uygulama, &p),
            None => crate::etkin_paketi_sil(uygulama),
        }
    }
    true
}

#[cfg(test)]
mod sinama {
    use super::*;

    #[test]
    fn kod_gidip_gelir_ve_bozuk_satir_varsayilani_korur() {
        let t = TemaTercihi {
            gorunum: Gorunum::Sade,
            varyant: Varyant::KirmiziYesil,
            aydinlik: Aydinlik::Koyu,
        };
        let v = TemaTercihi::varsayilan(Varyant::CamGobegiAltin);
        assert_eq!(TemaTercihi::coz(&t.kod(), v), t);
        let yarim = TemaTercihi::coz("varyant=b\nbozuk satır\naydinlik=mor\n", v);
        assert_eq!(
            yarim,
            TemaTercihi {
                varyant: Varyant::KirmiziYesil,
                ..v
            }
        );
        assert_eq!(TemaTercihi::coz("", v), v);
    }
}
