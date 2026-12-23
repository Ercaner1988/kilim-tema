//! Ortak tema uygulama açılırken (`yukle` ile ilk kare arasında) değişirse uygulama onu kaçırmaz.
//! Yapılandırma dizini geçici dizine çevrilir: kullanıcının kayıtlarına dokunulmaz. Ayrı sınama
//! ikilisi: izleyici süreçte bir kez başlar, ortam değişkeni başka sınamaları etkilemesin.

use std::time::{Duration, Instant};

use kilim_tema::ortak::{dizin, ORTAK};
use kilim_tema::{Aydinlik, TemaTercihi, Varyant};

#[test]
fn acilis_sirasinda_degisen_ortak_tema_kacmaz() {
    let kok = std::env::temp_dir().join(format!("kilim-ortak-acilis-{}", std::process::id()));
    std::fs::remove_dir_all(&kok).ok();
    std::env::set_var("APPDATA", &kok);
    std::env::set_var("XDG_CONFIG_HOME", &kok);
    std::env::set_var("HOME", &kok);
    let d = dizin().expect("yapılandırma dizini");
    std::fs::create_dir_all(&d).expect("geçici dizin");

    let koyu = TemaTercihi {
        aydinlik: Aydinlik::Koyu,
        ..TemaTercihi::varsayilan(Varyant::CamGobegiAltin)
    };
    let acik = TemaTercihi {
        aydinlik: Aydinlik::Acik,
        ..koyu
    };
    let ortak_dosya = d.join(format!("{ORTAK}.txt"));
    std::fs::write(&ortak_dosya, koyu.kod()).expect("ortak kayıt");

    let mut tercih = TemaTercihi::yukle("acilan-uygulama", koyu);
    assert_eq!(tercih, koyu);

    // Pencere daha ilk karesini çizmeden başka bir uygulama ortak temayı değiştirir.
    std::thread::sleep(Duration::from_millis(50));
    std::fs::write(&ortak_dosya, acik.kod()).expect("ortak değişir");

    let ctx = egui::Context::default();
    let son = Instant::now() + Duration::from_secs(5);
    while !tercih.ortaktan_tazele(&ctx) {
        assert!(
            Instant::now() < son,
            "açılıştaki değişiklik 5 sn içinde gelmedi"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(tercih, acik);
    std::fs::remove_dir_all(&kok).ok();
}
