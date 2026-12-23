//! Ortak tema — Windows'un kişiselleştirme temaları gibi: bütün Kilim uygulamaları aynı tercihi
//! (`<yapılandırma>/kilim-tema/ortak.txt`, varsa `ortak.tema` paketi) izler. Uygulamanın kendi
//! teması seçimliktir: `<uygulama>.txt` içinde `kaynak=ozel` satırı (satır yoksa ortak).
//!
//! Ortak tema bir yerde (bir uygulamanın Tema menüsü ya da Kilim Kişiselleştirme) değişince açık
//! pencereler [`TemaTercihi::ortaktan_tazele`] ile kısa sürede geçer: arka plandaki izleyici kayıt
//! dosyalarının değişme zamanına bakar, değişince yalnız o zaman çizimi uyandırır.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError, RwLock};
use std::time::{Duration, SystemTime};

use crate::TemaTercihi;

/// Ortak tercihin ve paketinin dosya adı (`ortak.txt`, `ortak.tema`).
pub const ORTAK: &str = "ortak";

/// İzleyicinin kayıt dosyalarına bakma aralığı.
const IZLEME_ARALIGI: Duration = Duration::from_millis(400);

/// Uygulamanın teması nereden gelir.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TercihKaynagi {
    /// Ortak temayı izler (öntanımlı).
    #[default]
    Ortak,
    /// Uygulamanın kendi teması.
    Ozel,
}

impl TercihKaynagi {
    /// Kayıt metnindeki `kaynak=` satırı; yoksa ortak.
    pub fn coz(metin: &str) -> Self {
        if metin.lines().any(|s| s.trim() == "kaynak=ozel") {
            Self::Ozel
        } else {
            Self::Ortak
        }
    }

    fn satir(self) -> &'static str {
        match self {
            Self::Ortak => "kaynak=ortak\n",
            Self::Ozel => "kaynak=ozel\n",
        }
    }
}

/// Uygulamanın kayıt metni: tercih + kaynak satırı.
pub fn uygulama_kodu(t: &TemaTercihi, k: TercihKaynagi) -> String {
    format!("{}{}", t.kod(), k.satir())
}

/// Uygulamanın ve ortak temanın kayıt metinlerinden etkin tercih: kaynak özelse uygulamanınki,
/// ortaksa ortak tema (yoksa uygulamanınki: ortak tema ilk kez bundan doğar).
pub fn sec(
    uygulama: Option<&str>,
    ortak: Option<&str>,
    varsayilan: TemaTercihi,
) -> (TemaTercihi, TercihKaynagi) {
    let kaynak = uygulama.map_or(TercihKaynagi::Ortak, TercihKaynagi::coz);
    let kendi = TemaTercihi::coz(uygulama.unwrap_or(""), varsayilan);
    let t = match (kaynak, ortak) {
        (TercihKaynagi::Ortak, Some(o)) => TemaTercihi::coz(o, kendi),
        _ => kendi,
    };
    (t, kaynak)
}

/// Kayıtların dizini (`<yapılandırma>/kilim-tema`).
pub fn dizin() -> Option<PathBuf> {
    kilim_palet::uygulama_dosyasi(ORTAK, "txt").and_then(|p| p.parent().map(Path::to_path_buf))
}

fn oku(d: &Path, ad: &str) -> Option<String> {
    std::fs::read_to_string(d.join(format!("{ad}.txt"))).ok()
}

fn yaz(d: &Path, ad: &str, metin: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(d)?;
    kilim_palet::bolunmez_yaz(&d.join(format!("{ad}.txt")), metin)
}

/// `dizin`deki kayıtlardan uygulamanın tercihi ve kaynağı; ortak tema yoksa bu tercihten doğar
/// (dönen `bool`: ortak tema şimdi yazıldı).
pub(crate) fn yukle_dizinde(
    d: &Path,
    uygulama: &str,
    varsayilan: TemaTercihi,
) -> (TemaTercihi, TercihKaynagi, bool) {
    let ortak = oku(d, ORTAK);
    let (t, k) = sec(oku(d, uygulama).as_deref(), ortak.as_deref(), varsayilan);
    let dogdu = k == TercihKaynagi::Ortak && ortak.is_none() && ortagi_dogur(d, &t);
    (t, k, dogdu)
}

/// Uygulama ortak temaya geçerken okunacak tercih. Uygulamanın kaydı bu anda hâlâ `kaynak=ozel`
/// dediği için ona bakılmaz: ortak kayıt okunur, yoksa ortak tema `simdiki` tercihten doğar
/// (dönen `bool`: ortak tema şimdi yazıldı).
pub(crate) fn ortaga_don(d: &Path, simdiki: TemaTercihi) -> (TemaTercihi, bool) {
    match oku(d, ORTAK) {
        Some(o) => (TemaTercihi::coz(&o, simdiki), false),
        None => (simdiki, ortagi_dogur(d, &simdiki)),
    }
}

/// Ortak temayı ilk kez yazar; yazılamazsa hatayı stderr'e yazıp `false` döner. Kayıt var ama o an
/// okunamadıysa (ör. başka program kilitlemiş) dokunmaz: ortak tema ezilmez.
fn ortagi_dogur(d: &Path, t: &TemaTercihi) -> bool {
    if !matches!(d.join(format!("{ORTAK}.txt")).try_exists(), Ok(false)) {
        return false;
    }
    yaz(d, ORTAK, &t.kod())
        .inspect_err(|e| eprintln!("kilim-tema: ortak tema yazılamadı: {e}"))
        .is_ok()
}

/// Tercihi `dizin`e yazar: kaynak ortaksa ortak temaya da (bütün uygulamalar izler).
pub(crate) fn kaydet_dizinde(
    d: &Path,
    uygulama: &str,
    t: &TemaTercihi,
    k: TercihKaynagi,
) -> std::io::Result<()> {
    if k == TercihKaynagi::Ortak {
        yaz(d, ORTAK, &t.kod())?;
    }
    yaz(d, uygulama, &uygulama_kodu(t, k))
}

/// Kayıtlı uygulamalar ve kaynakları (ortak tema dışında), ada göre.
pub fn uygulamalar() -> Vec<(String, TercihKaynagi)> {
    dizin().map_or_else(Vec::new, |d| uygulamalar_dizinde(&d))
}

pub(crate) fn uygulamalar_dizinde(d: &Path) -> Vec<(String, TercihKaynagi)> {
    let Ok(girdiler) = std::fs::read_dir(d) else {
        return Vec::new();
    };
    let mut liste: Vec<(String, TercihKaynagi)> = girdiler
        .filter_map(Result::ok)
        .filter_map(|g| {
            let yol = g.path();
            let ad = yol.file_stem()?.to_str()?.to_owned();
            let txt = yol.extension().is_some_and(|u| u == "txt");
            (txt && ad != ORTAK).then_some(ad)
        })
        .map(|ad| {
            let k = oku(d, &ad).map_or(TercihKaynagi::Ortak, |m| TercihKaynagi::coz(&m));
            (ad, k)
        })
        .collect();
    liste.sort_by(|a, b| a.0.cmp(&b.0));
    liste
}

/// Bir uygulamanın kaynağını değiştirir (ör. Kilim Kişiselleştirme'den "ortak temaya döndür");
/// açık uygulama değişikliği izleyiciyle görür.
pub fn kaynagi_degistir(uygulama: &str, k: TercihKaynagi) -> std::io::Result<()> {
    let d = dizin().ok_or_else(dizin_yok)?;
    kaynagi_degistir_dizinde(&d, uygulama, k)
}

pub(crate) fn kaynagi_degistir_dizinde(
    d: &Path,
    uygulama: &str,
    k: TercihKaynagi,
) -> std::io::Result<()> {
    let metin = oku(d, uygulama).unwrap_or_default();
    let mut yeni: String = metin
        .lines()
        .filter(|s| !s.trim().starts_with("kaynak="))
        .map(|s| format!("{s}\n"))
        .collect();
    yeni.push_str(k.satir());
    yaz(d, uygulama, &yeni)
}

fn dizin_yok() -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "yapılandırma dizini bulunamadı",
    )
}

/// Bu süreçte tema kullanan uygulama ve kaynağı (`TemaTercihi::yukle` kaydeder).
static ETKIN: RwLock<Option<(String, TercihKaynagi)>> = RwLock::new(None);

/// Bu süreçteki uygulama ve kaynağı; `TemaTercihi::yukle` çağrılmadıysa `None`.
pub fn etkin_uygulama() -> Option<(String, TercihKaynagi)> {
    ETKIN
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

pub(crate) fn etkin_ayarla(uygulama: &str, k: TercihKaynagi) {
    *ETKIN
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some((uygulama.to_owned(), k));
}

/// Kaydın kaynağı: bu süreçteki uygulamaysa bellektekisi, değilse dosyadaki.
pub(crate) fn kaynagi(d: &Path, uygulama: &str) -> TercihKaynagi {
    match etkin_uygulama() {
        Some((ad, k)) if ad == uygulama => k,
        _ => oku(d, uygulama).map_or(TercihKaynagi::Ortak, |m| TercihKaynagi::coz(&m)),
    }
}

/// Uygulamanın paketi: kaynak ortaksa `ortak.tema`, değilse `<uygulama>.tema`; yoksa yerleşik.
/// Ortak tema yeni doğduysa uygulamanın paketi ortak pakete taşınır.
pub(crate) fn paketi_yukle(uygulama: &str, k: TercihKaynagi, ortak_dogdu: bool) {
    let ad = match k {
        TercihKaynagi::Ortak => ORTAK,
        TercihKaynagi::Ozel => uygulama,
    };
    if crate::etkin_paketi_yukle(ad) {
        return;
    }
    if ortak_dogdu && crate::etkin_paketi_yukle(uygulama) {
        if let Some(p) = crate::etkin_paket() {
            crate::etkin_paketi_kaydet(ORTAK, &p);
        }
        return;
    }
    crate::paketi_kur(None);
}

/// Paket seçimi nereye yazılır: kaynak ortaksa ortak pakete.
pub(crate) fn paket_adi(uygulama: &str) -> String {
    match etkin_uygulama() {
        Some((ad, TercihKaynagi::Ortak)) if ad == uygulama => ORTAK.to_owned(),
        _ => uygulama.to_owned(),
    }
}

/// İzleyicinin artırdığı değişiklik sayacı ve bu sürecin son gördüğü değer.
static NESIL: AtomicU64 = AtomicU64::new(0);
static GORULEN: AtomicU64 = AtomicU64::new(0);
static IZLEYICI: OnceLock<()> = OnceLock::new();

/// Kayıt dosyalarının değişme zamanları.
type Damga = Vec<Option<SystemTime>>;

/// `TemaTercihi::yukle` kayıtları okumadan hemen önceki damga: izleyici buradan başlar, açılışla
/// ilk kare arasındaki değişiklik kaçmaz.
static YUKLEME_DAMGASI: Mutex<Option<Damga>> = Mutex::new(None);

/// Kayıtlar okunmadan önce çağrılır (sonra çağrılırsa aradaki değişiklik görülmez).
pub(crate) fn yuklemeyi_damgala(d: &Path, uygulama: &str) {
    *YUKLEME_DAMGASI
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(damga(d, Some(uygulama)));
}

/// Ortak temanın ve (verildiyse) uygulamanın kayıt dosyalarının değişme zamanları.
fn damga(d: &Path, uygulama: Option<&str>) -> Damga {
    [Some(ORTAK), uygulama]
        .into_iter()
        .flatten()
        .flat_map(|ad| [format!("{ad}.txt"), format!("{ad}.tema")])
        .map(|a| std::fs::metadata(d.join(a)).and_then(|m| m.modified()).ok())
        .collect()
}

/// Bu süreçteki uygulamanın şimdiki damgası.
fn simdiki_damga() -> Damga {
    let uygulama = etkin_uygulama().map(|(ad, _)| ad);
    dizin().map_or_else(Vec::new, |d| damga(&d, uygulama.as_deref()))
}

/// İzleyiciyi bir kez başlatır: kayıtlar değişince sayacı artırır ve çizimi uyandırır.
fn izleyiciyi_baslat(ctx: &egui::Context) {
    IZLEYICI.get_or_init(|| {
        let ctx = ctx.clone();
        let mut once = YUKLEME_DAMGASI
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
            .unwrap_or_else(simdiki_damga);
        let sonuc = std::thread::Builder::new()
            .name("kilim-ortak-izleyici".to_owned())
            .spawn(move || loop {
                std::thread::sleep(IZLEME_ARALIGI);
                let simdi = simdiki_damga();
                if simdi != once {
                    once = simdi;
                    NESIL.fetch_add(1, Ordering::AcqRel);
                    ctx.request_repaint();
                }
            });
        if let Err(e) = sonuc {
            eprintln!("kilim-tema: ortak tema izleyicisi başlamadı: {e}");
        }
    });
}

impl TemaTercihi {
    /// Her karede çağrılır (ucuz: bir sayaç okuması; ilk çağrı izleyiciyi başlatır). Ortak tema ya
    /// da uygulamanın kaydı başka yerde değiştiyse tercihi ve paketi yeniden okur, bağlama uygular.
    /// `true`: tema değişti (dosyadan geldi; yeniden kaydetmek gerekmez).
    pub fn ortaktan_tazele(&mut self, ctx: &egui::Context) -> bool {
        izleyiciyi_baslat(ctx);
        let n = NESIL.load(Ordering::Acquire);
        if GORULEN.swap(n, Ordering::AcqRel) == n {
            return false;
        }
        let (Some((uygulama, _)), Some(d)) = (etkin_uygulama(), dizin()) else {
            return false;
        };
        let (t, k, dogdu) = yukle_dizinde(&d, &uygulama, *self);
        etkin_ayarla(&uygulama, k);
        let paket_once = crate::etkin_paket();
        paketi_yukle(&uygulama, k, dogdu);
        let paket_degisti = crate::etkin_paket() != paket_once;
        if t == *self && !paket_degisti {
            return false;
        }
        *self = t;
        crate::iki_temayi_kur(ctx);
        self.uygula(ctx);
        true
    }
}

#[cfg(test)]
mod sinama {
    use super::*;
    use crate::{Aydinlik, Gorunum, Varyant};

    fn gecici_dizin(ad: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("kilim-ortak-{ad}-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        d
    }

    fn v() -> TemaTercihi {
        TemaTercihi::varsayilan(Varyant::CamGobegiAltin)
    }

    #[test]
    fn kaynak_satiri_yoksa_ortak() {
        assert_eq!(TercihKaynagi::coz("gorunum=sade\n"), TercihKaynagi::Ortak);
        assert_eq!(
            TercihKaynagi::coz("gorunum=sade\nkaynak=ozel\n"),
            TercihKaynagi::Ozel
        );
        let t = TemaTercihi {
            gorunum: Gorunum::Sade,
            ..v()
        };
        let kod = uygulama_kodu(&t, TercihKaynagi::Ozel);
        assert_eq!(
            TemaTercihi::coz(&kod, v()),
            t,
            "kaynak satırı tercihi bozmaz"
        );
    }

    #[test]
    fn ilk_acilista_ortak_tema_uygulamadan_dogar_sonra_herkes_onu_izler() {
        let d = gecici_dizin("dogus");
        let koyu = TemaTercihi {
            aydinlik: Aydinlik::Koyu,
            ..v()
        };
        yaz(&d, "nazar", &koyu.kod()).expect("yaz");
        let (t, k, dogdu) = yukle_dizinde(&d, "nazar", v());
        assert_eq!((t, k, dogdu), (koyu, TercihKaynagi::Ortak, true));
        assert_eq!(oku(&d, ORTAK).as_deref(), Some(koyu.kod().as_str()));

        // Başka uygulama kendi kaydında açık olsa da ortak temayı alır.
        let acik = TemaTercihi {
            aydinlik: Aydinlik::Acik,
            ..v()
        };
        yaz(&d, "kervan", &acik.kod()).expect("yaz");
        assert_eq!(yukle_dizinde(&d, "kervan", v()).0, koyu);

        // Bir uygulamadan ortakla kaydedilen değişiklik ötekine geçer.
        let sade = TemaTercihi {
            gorunum: Gorunum::Sade,
            ..koyu
        };
        kaydet_dizinde(&d, "kervan", &sade, TercihKaynagi::Ortak).expect("kaydet");
        assert_eq!(yukle_dizinde(&d, "nazar", v()).0, sade);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn ozel_tema_ortaga_dokunmaz_ve_ortaga_donulebilir() {
        let d = gecici_dizin("ozel");
        let koyu = TemaTercihi {
            aydinlik: Aydinlik::Koyu,
            ..v()
        };
        yaz(&d, ORTAK, &koyu.kod()).expect("yaz");
        let kirmizi = TemaTercihi {
            varyant: Varyant::KirmiziYesil,
            ..koyu
        };
        kaydet_dizinde(&d, "kesf", &kirmizi, TercihKaynagi::Ozel).expect("kaydet");
        assert_eq!(oku(&d, ORTAK).as_deref(), Some(koyu.kod().as_str()));
        assert_eq!(
            yukle_dizinde(&d, "kesf", v()),
            (kirmizi, TercihKaynagi::Ozel, false)
        );
        assert_eq!(
            uygulamalar_dizinde(&d),
            [("kesf".to_owned(), TercihKaynagi::Ozel)]
        );

        kaynagi_degistir_dizinde(&d, "kesf", TercihKaynagi::Ortak).expect("döndür");
        assert_eq!(
            yukle_dizinde(&d, "kesf", v()),
            (koyu, TercihKaynagi::Ortak, false)
        );
        let metin = oku(&d, "kesf").unwrap_or_default();
        assert_eq!(metin.matches("kaynak=").count(), 1, "{metin}");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn ortaga_donus_ortak_kaydi_okur_yoksa_simdikinden_dogurur() {
        let d = gecici_dizin("donus");
        let koyu = TemaTercihi {
            aydinlik: Aydinlik::Koyu,
            ..v()
        };
        assert_eq!(ortaga_don(&d, koyu), (koyu, true), "ortak yok: doğar");
        assert_eq!(oku(&d, ORTAK).as_deref(), Some(koyu.kod().as_str()));

        assert_eq!(ortaga_don(&d, v()), (koyu, false), "ortak var: o gelir");
        assert_eq!(oku(&d, ORTAK).as_deref(), Some(koyu.kod().as_str()));
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn okunamayan_ortak_kayit_ezilmez() {
        let d = gecici_dizin("okunamaz");
        std::fs::create_dir_all(&d).expect("geçici dizin");
        let yol = d.join(format!("{ORTAK}.txt"));
        let bozuk = [0xFF, 0xFE, 0x00];
        std::fs::write(&yol, bozuk).expect("yaz");
        assert_eq!(
            yukle_dizinde(&d, "nazar", v()),
            (v(), TercihKaynagi::Ortak, false)
        );
        assert_eq!(std::fs::read(&yol).expect("oku"), bozuk);
        std::fs::remove_dir_all(&d).ok();
    }
}
