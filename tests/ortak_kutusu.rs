//! "Ortak tema" kutusu yeniden işaretlenince uygulama ortak temaya döner; kendi temasını ortak
//! temanın üzerine yazmaz. Gerçek menü tıklanır, uygulamalardaki gibi değişiklik kaydedilir.
//! Yapılandırma dizini geçici dizine çevrilir: kullanıcının kayıtlarına dokunulmaz. Ayrı sınama
//! ikilisi: ortam değişkeni başka sınamaları etkilemesin.

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use kilim_tema::ortak::{dizin, uygulama_kodu, ORTAK};
use kilim_tema::{tema_secici, Aydinlik, Gorunum, TemaTercihi, TercihKaynagi, Varyant};

const UYGULAMA: &str = "kutu-sinamasi";
const KUTU: &str = "Ortak tema (bütün Kilim uygulamaları)";

#[test]
fn kutu_isaretlenince_ortak_temaya_doner_ve_onu_ezmez() {
    let kok = std::env::temp_dir().join(format!("kilim-ortak-kutusu-{}", std::process::id()));
    std::fs::remove_dir_all(&kok).ok();
    std::env::set_var("APPDATA", &kok);
    std::env::set_var("XDG_CONFIG_HOME", &kok);
    std::env::set_var("HOME", &kok);
    let d = dizin().expect("yapılandırma dizini");
    std::fs::create_dir_all(&d).expect("geçici dizin");

    let v = TemaTercihi::varsayilan(Varyant::CamGobegiAltin);
    let ortak = TemaTercihi {
        aydinlik: Aydinlik::Acik,
        ..v
    };
    let ozel = TemaTercihi {
        gorunum: Gorunum::Sade,
        varyant: Varyant::KirmiziYesil,
        aydinlik: Aydinlik::Koyu,
    };
    let ortak_dosya = d.join(format!("{ORTAK}.txt"));
    let kendi_dosya = d.join(format!("{UYGULAMA}.txt"));
    std::fs::write(&ortak_dosya, ortak.kod()).expect("ortak kayıt");
    std::fs::write(&kendi_dosya, uygulama_kodu(&ozel, TercihKaynagi::Ozel)).expect("özel kayıt");

    let tercih = TemaTercihi::yukle(UYGULAMA, v);
    assert_eq!(tercih, ozel, "başlangıç: uygulama kendi temasında");

    let mut pencere = Harness::new_ui_state(
        |ui, tercih: &mut TemaTercihi| {
            if tema_secici(ui, tercih) {
                tercih.kaydet_sonuc(UYGULAMA).expect("kayıt");
            }
        },
        tercih,
    );
    pencere.get_by_label("Tema").click();
    pencere.run();
    pencere.get_by_label(KUTU).click();
    pencere.run();

    let oku = |yol| std::fs::read_to_string(yol).expect("kayıt okunur");
    assert_eq!(oku(&ortak_dosya), ortak.kod(), "ortak tema ezilmez");
    assert_eq!(*pencere.state(), ortak, "uygulama ortak temaya geçer");
    assert_eq!(
        oku(&kendi_dosya),
        uygulama_kodu(&ortak, TercihKaynagi::Ortak),
        "uygulamanın kaydı artık ortağı izler"
    );
    std::fs::remove_dir_all(&kok).ok();
}
