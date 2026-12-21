//! Ortak tema canlı yayılır: bir uygulama ortak temayı kaydedince açık öteki uygulama izleyiciyle
//! görür ve `ortaktan_tazele` yeni temayı verir. Yapılandırma dizini (`APPDATA` / `XDG_CONFIG_HOME`)
//! geçici dizine çevrilir: kullanıcının kayıtlarına dokunulmaz. Ayrı sınama ikilisi: ortam değişkeni
//! başka sınamaları etkilemesin.

use std::time::{Duration, Instant};

use kilim_tema::{Aydinlik, Gorunum, TemaTercihi, TercihKaynagi, Varyant};

#[test]
fn ortak_tema_acik_uygulamaya_gecer() {
    let kok = std::env::temp_dir().join(format!("kilim-ortak-canli-{}", std::process::id()));
    std::fs::remove_dir_all(&kok).ok();
    std::fs::create_dir_all(&kok).expect("geçici dizin");
    std::env::set_var("APPDATA", &kok);
    std::env::set_var("XDG_CONFIG_HOME", &kok);
    std::env::set_var("HOME", &kok);

    let v = TemaTercihi {
        aydinlik: Aydinlik::Koyu,
        ..TemaTercihi::varsayilan(Varyant::CamGobegiAltin)
    };
    let ctx = egui::Context::default();
    let mut acik = TemaTercihi::yukle("acik-uygulama", v);
    assert_eq!(acik, v, "ilk açılış: ortak tema bu tercihten doğar");
    assert_eq!(
        kilim_tema::ortak::etkin_uygulama(),
        Some(("acik-uygulama".to_owned(), TercihKaynagi::Ortak))
    );
    assert!(!acik.ortaktan_tazele(&ctx), "değişiklik yokken tazelemez");

    // Başka bir uygulama (ayrı süreç gibi: yalnız dosyaya yazar) ortak temayı değiştirir.
    std::thread::sleep(Duration::from_millis(50));
    let yeni = TemaTercihi {
        gorunum: Gorunum::Sade,
        varyant: Varyant::KirmiziYesil,
        aydinlik: Aydinlik::Acik,
    };
    yeni.kaydet_sonuc("baska-uygulama")
        .expect("ortak tema kaydı");

    let son = Instant::now() + Duration::from_secs(5);
    while !acik.ortaktan_tazele(&ctx) {
        assert!(Instant::now() < son, "ortak tema 5 sn içinde gelmedi");
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(acik, yeni);
    assert_eq!(
        ctx.options(|o| o.theme_preference),
        egui::ThemePreference::Light
    );
    std::fs::remove_dir_all(&kok).ok();
}
