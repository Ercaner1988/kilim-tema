# 0003 — Ortak tema (bütün Kilim uygulamaları)

Durum: uygulandı (kitaplık + Kilim Kişiselleştirme). Uygulamaların bağlanması ayrı dilimler.

Windows'un Kişiselleştirme > Temalar sayfası gibi: bütün Kilim uygulamaları aynı temayı izler, bir
yerde yapılan seçim hepsine geçer. Uygulamanın kendi teması seçimliktir.

**Kayıtlar** (`<yapılandırma>/kilim-tema/`, Windows'ta `%APPDATA%\kilim-tema\`): `ortak.txt` (görünüm,
kenarlık, aydınlık; `TemaTercihi::kod` biçimi) ve varsa `ortak.tema` paketi. Uygulama kaydı
`<uygulama>.txt` aynı satırlara `kaynak=ortak|ozel` ekler; satır yoksa **ortak** (eski kayıtlar ortak
temaya katılır). Özel uygulamanın paketi `<uygulama>.tema`.

**`TemaTercihi::yukle(uygulama, varsayılan)`**: kaynak ortaksa `ortak.txt` (+ `ortak.tema`), özelse
uygulamanın kaydı. `ortak.txt` yoksa ilk açılan uygulamanın tercihinden doğar (paketi de ortak pakete
taşınır). Uygulama süreç için kaydedilir (`ortak::etkin_uygulama`). **`kaydet_sonuc`**: kaynak
ortaksa `ortak.txt`'e de yazar. İmzalar değişmedi; uygulama tarafında zorunlu değişiklik yok.

**Tema menüsü** (`tema_secici`, `tema_secici_kaynakli`): `yukle` çağrılmışsa en üstte "Ortak tema
(bütün Kilim uygulamaları)" kutusu. İşaretlenince tercih ve paket ortaktan gelir; kaldırılınca o anki
tema (paketiyle) uygulamanın kendi teması olur. Paket seçimi kaynak ortaksa `ortak.tema`'ya yazılır.
Kutunun değişmesi `true` döndürür: kaydetmek eskisi gibi çağırana kalır.

**Canlı yayılma**: `TemaTercihi::ortaktan_tazele(&mut self, ctx) -> bool` her karede çağrılır; bir
atomik sayaç okumasıdır. İlk çağrı tek bir izleyici iş parçacığı başlatır: 400 ms'de bir `ortak.txt`,
`ortak.tema` ve uygulamanın iki kaydının değişme zamanına bakar, değişince sayacı artırır ve
`request_repaint` ile çizimi uyandırır (koşulsuz yeniden çizim yok). Tazele yeni tercihi okur, paketi
yeniden kurar, `iki_temayi_kur` + `uygula` yapar; `true` ise tema dosyadan gelmiştir, yeniden
kaydetmek gerekmez. Bağlanmayan uygulama ortak temayı yalnız açılışta alır. İzleyicinin başlangıç
damgası `yukle` kayıtları okumadan hemen önce alınır: açılışla ilk kare arasındaki değişiklik kaçmaz.

**Bölünmez yazma**: `.txt` ve `.tema` kayıtları aynı dizinde geçici dosyaya (`….yeni`) yazılıp
yeniden adlandırılır (`kilim_palet::bolunmez_yaz`); okuyan yarım kayıt görmez. Ortak tema yalnız
`ortak.txt` yokken doğar; kayıt var ama o an okunamıyorsa üstüne yazılmaz.

**Kilim Kişiselleştirme** (`kisisellestirme/`, ikili `kilim-kisisellestirme`): ortak temayı izleyen
bir uygulama. Önizleme kartları (Kilim cam göbeği + altın, Kilim kırmızı + yeşil, Sade), aydınlık,
kayıt dizinindeki `.tema` paketleri, uygulamalar listesi (ortak / kendi teması) ve "Ortak temaya
döndür" (`ortak::kaynagi_degistir`; açık uygulama izleyiciyle görür).

Sınamalar kullanıcı kayıtlarına dokunmaz: birim sınamaları geçici dizinde, canlı yayılma sınaması
(`tests/ortak_canli.rs`) ayrı ikilide `APPDATA`'yı geçici dizine çevirerek.
