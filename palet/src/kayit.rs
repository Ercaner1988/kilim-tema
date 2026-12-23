//! Kayıt dosyalarını bölünmez yazma: okuyan (başka süreçteki uygulama) ya eskiyi ya yeniyi görür.

use std::io::{ErrorKind, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// Windows'ta hedefi o an başka bir program (ör. virüs tarayıcı) tutuyorsa yeniden deneme sayısı.
const DENEME: u32 = 5;
const DENEME_ARASI: Duration = Duration::from_millis(10);

/// `metin`i aynı dizindeki geçici dosyaya yazıp `yol`un yerine geçirir. Hata olursa eski kayıt
/// olduğu gibi kalır.
pub fn bolunmez_yaz(yol: &Path, metin: &str) -> std::io::Result<()> {
    static SIRA: AtomicU64 = AtomicU64::new(0);
    // Uzantı `.txt`/`.tema` değil: kayıt dizinini listeleyenler geçici dosyayı kayıt sanmaz.
    let mut ad = yol.file_name().unwrap_or_default().to_os_string();
    ad.push(format!(
        ".{}-{}.yeni",
        std::process::id(),
        SIRA.fetch_add(1, Ordering::Relaxed)
    ));
    let gecici = yol.with_file_name(ad);
    let sonuc = yaz(&gecici, metin).and_then(|()| yerine_gecir(&gecici, yol));
    if sonuc.is_err() {
        // Asıl hata çağırana döner; geçici dosya hiç oluşmamış olabilir.
        match std::fs::remove_file(&gecici) {
            Err(e) if e.kind() != ErrorKind::NotFound => {
                eprintln!("kilim-tema: geçici kayıt silinemedi: {e}");
            }
            _ => {}
        }
    }
    sonuc
}

fn yaz(gecici: &Path, metin: &str) -> std::io::Result<()> {
    let mut dosya = std::fs::File::create(gecici)?;
    dosya.write_all(metin.as_bytes())?;
    // Yeniden adlandırma diske içerikten önce inerse elektrik kesintisi boş kayıt bırakır.
    dosya.sync_all()
}

fn yerine_gecir(gecici: &Path, yol: &Path) -> std::io::Result<()> {
    for _ in 1..DENEME {
        match std::fs::rename(gecici, yol) {
            Err(e) if cfg!(windows) && e.kind() == ErrorKind::PermissionDenied => {
                std::thread::sleep(DENEME_ARASI);
            }
            sonuc => return sonuc,
        }
    }
    std::fs::rename(gecici, yol)
}

#[cfg(test)]
mod sinama {
    use super::*;
    use std::io::Read;

    #[test]
    fn eski_kaydi_acmis_okuyucu_yarim_metin_gormez() {
        let d = std::env::temp_dir().join(format!("kilim-bolunmez-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        std::fs::create_dir_all(&d).expect("geçici dizin");
        let yol = d.join("ortak.txt");
        bolunmez_yaz(&yol, "eski kayıt\n").expect("ilk yazma");

        let mut okuyucu = std::fs::File::open(&yol).expect("aç");
        bolunmez_yaz(&yol, "yeni\n").expect("üstüne yazma");

        let mut gorulen = String::new();
        okuyucu.read_to_string(&mut gorulen).expect("oku");
        assert_eq!(gorulen, "eski kayıt\n", "dosya yerinde değiştirilmez");
        assert_eq!(std::fs::read_to_string(&yol).expect("oku"), "yeni\n");
        assert_eq!(
            std::fs::read_dir(&d).expect("dizin").count(),
            1,
            "geçici dosya kalmaz"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn yazilamazsa_hata_doner_ve_gecici_dosya_kalmaz() {
        let d = std::env::temp_dir().join(format!("kilim-bolunmez-hata-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        // Hedefin yerinde dolu bir dizin var: üstüne yazılamaz.
        std::fs::create_dir_all(d.join("ortak.txt/dolu")).expect("geçici dizin");
        assert!(bolunmez_yaz(&d.join("ortak.txt"), "yeni\n").is_err());
        assert_eq!(std::fs::read_dir(&d).expect("dizin").count(), 1);
        std::fs::remove_dir_all(&d).ok();
    }
}
