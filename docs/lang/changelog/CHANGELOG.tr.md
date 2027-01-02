# Değişiklik günlüğü (Türkçe)

<p align="center">
  <a href="../../../CHANGELOG.md">English</a> · <a href="CHANGELOG.es.md">Español</a> · <a href="CHANGELOG.zh.md">简体中文</a> ·
  <a href="CHANGELOG.ru.md">Русский</a> · <a href="CHANGELOG.uk.md">Українська</a> · <a href="CHANGELOG.fa.md">فارسی</a> ·
  <a href="CHANGELOG.ar.md">العربية</a> · <b>Türkçe</b> · <a href="CHANGELOG.vi.md">Tiếng Việt</a>
</p>

> İngilizce değişiklik günlüğünün makine çevirisidir. Bir şey net değilse İngilizce sürüm esas alınır. Düzeltmeler GitHub issue üzerinden memnuniyetle karşılanır.

Her sürüm neyin değiştiğini ve bunun sizin için neden önemli olduğunu açıklar. Kurulu kopyalar kendini günceller (Ayarlar → Reality Hop güncellemelerini otomatik kur). Elle güncellemek için sürüm sayfasından `RealityHop.exe` (Windows) veya Mac'iniz için `.dmg` dosyasını indirin.

## 2.2.4 (2027-01-01)

**Neden güncellemeli:** router yeniden sing-box 1.14.13 ve sonrasını alıyor.

- Düzeltildi: router çekirdeği sing-box 1.14.13 ile derlenmiyordu, çünkü bu sürüm derlemenin değiştirdiği bir satırı değiştirdi. Router'lar 1.14.12'de kalıyordu.
- Güncellendi: serde_json 1.0.158 ve Cargo.lock içindeki diğer crate'ler.

## 2.2.3 (2026-12-27)

**Neden güncellemeli:** router'ın arkasındaki cihazların DNS, IPv6 ve diğer trafiği artık tünelin dışına sızmıyor, UDP üzerinden aramalar ve oyunlar orada çalışıyor ve çok yavaş düğümler değiştiriliyor.

- Güvenlik: router'ın tünelden geçirdiği cihazların DNS'i de artık tünelden, Ayarlar'daki ad sunucusuna gidiyor. Önceden sağlayıcınız okuyabiliyordu. Kendi ağınızdaki adları (`.lan`) yine router yanıtlıyor.
- Güvenlik: tek tek cihaz seçtiğinizde IPv6'ları reddediliyor, böylece tüneldeki IPv4'ü kullanıyorlar. Önceden tünelin dışından gidiyordu.
- Güvenlik: router'daki sing-box çalışmazken tüneldeki cihazlar tünelin dışından çıkmak yerine internetsiz kalıyor. Güvenlik duvarının yeniden yüklenmesi de artık trafik kaçırmıyor.
- Güvenlik: PC tünelinin sing-box güncellemeleri, sing-box'ın kendi workflow'undan bir GitHub derleme kanıtı gerektiriyor. Eksik veya yanlışsa reddediliyor.
- Güvenlik: router'daki, düğüm anahtarlarını içeren yapılandırma dosyalarını yalnızca root okuyabiliyor.
- Düzeltildi: tüneldeki bir cihaz bir UDP sunucusunu (arama, oyun, WireGuard) kullandıktan sonra router, tüm cihazlardan o sunucuya giden sonraki UDP'yi atıyordu.
- Düzeltildi: hız denetimi en yavaş düğümleri (yaklaşık 5 Mbps altı) atlıyordu ve bunlar kullanımda kalıyordu. Artık değiştiriliyorlar.
- Değişti: router'ın düzeltmeleri alması için bu güncellemeden sonra bir kez Router'a gönder düğmesine basın.
- Güncellendi: Rust 1.101.0, ureq 3.6.1, action-gh-release 3.1.1 ve Cargo.lock içindeki diğer crate'ler.

## 2.2.2 (2026-12-22)

**Neden güncellemeli:** güncellemeler yalnızca GitHub imzası onları bu deponun derlediğini kanıtladığında kurulur, birden çok router kullanabilirsiniz ve değişiklik günlüğü 9 dilin hepsinde var.

- Yeni: birden çok router. Her birinin kendi SSH anahtarı, adı, cihaz listesi ve yapılandırması var. Reality Hop bulunduğunuz ağdaki router'ı donanım adresinden ve hangi anahtarın onu açtığından bulur ve kendiliğinden geçiş yapar. Eklemek için: Ayarlar → Router'larınız.
- Güvenlik: her güncelleme ve her router derlemesi artık bu deponun kendi workflow'undan, tam olarak o sürüm için bir GitHub derleme kanıtı gerektirir. Eksik veya yanlışsa reddedilir. 2.2.1'e kadar olan kopyalar eski denetimle bir kez daha güncellenir.
- Güvenlik: kendi router anahtar dosyanız Ed25519, ECDSA veya en az 3072 bit RSA olmalı. Reality Hop'un oluşturduğu anahtar zaten Ed25519 idi.
- Güvenlik: kurucunun yönetici adımı artık başka klasörlere giden bağlantıları izlemiyor, yalnızca Windows'un kendi PowerShell modüllerini yüklüyor ve kullanıcıyı ve Windows klasörünü Windows'un kendisinden okuyor.
- Düzeltildi: kurulum veya güncelleme sırasında bir kopyalama başarısız olduğunda (dolu disk, antivirüs) program veya sing-box kaybolabiliyordu. Artık eskisi geri konuyor.
- Düzeltildi: kurulum artık içinde başka dosyalar olan bir klasöre kurmuyor. Kaldırma onları da silerdi.
- Düzeltildi: kendi anahtar dosyanızı kullandıktan sonra Router'a anahtar ekle, yeniden Reality Hop'un oluşturduğu anahtarı kullanıyor.
- Değişti: değişiklik günlüğü 9 dilin hepsine çevrildi. Sürüm notları bunlara giden bağlantılarla başlıyor.
- Değişti: 64 MB'tan büyük düğüm listeleri ve API yanıtları reddediliyor.
- Güncellendi: action-gh-release 3.1.0, fancy-regex 0.22.0, libc 0.2.192 ve Cargo.lock içindeki diğer crate'ler.

## 2.2.1 (2026-12-13)

**Neden güncellemeli:** PIA yeni yeniden bağlandığında pencere artık tüm düğümleri ölü, PC tünelini de kapalı göstermiyor.

- Düzeltildi: PIA yeniden bağlanırken PC tünelinin denetim API'sine bağlantılar birkaç saniye takılabiliyor. Kaybolan tek bir yanıt, sonraki kontrole kadar 6 düğümün hepsini "Ölü · api kapalı" olarak işaretliyordu. API artık 3 kez sorgulanıyor ve test edilemeyen düğümler ölü değil, "tünelde test edilmedi" olarak görünüyor.
- Düzeltildi: tünel yeniden başlatıldıktan sonra pencere çok erken kontrol edip "Kapalı" ve "PC yeniden başlatması bekleniyor" gösterebiliyordu. Artık PIA kararlı olana ve tünel yanıt verene kadar bekliyor.
- Değişti: README'de 9 dilin hepsinde noktalama ve ifade düzeltmeleri.
- Güncellendi: tauri 2.13.1, tauri-build 2.8.1, action-gh-release 3.0.6 ve Cargo.lock içindeki diğer crate'ler.

## 2.2.0 (2026-12-09)

**Neden güncellemeli:** kendi VLESS + REALITY sunucularınızı ekleyebilirsiniz, izleyici PIA kesintilerinde iyi düğümleri atmaz ve düğüm taramaları daha çabuk biter.

- Yeni: Ayarlar'da "Kendi sunucularınız" kartı var. `vless://` bağlantılarını yapıştırın veya alanları doldurun. Sunucularınız PC tüneline ve router'a gider, her zaman önce kullanılır ve hiç değiştirilmez. En fazla 5, böylece bir yuva yedek olarak herkese açık bir düğüme kalır. Yalnızca herkese açık bir IPv4 adresinde, 443 numaralı portta, vision akışlı VLESS + REALITY kabul edilir.
- Yeni: bir gün içinde 2 PIA kopmasında PC tüneli günlüğünde hata veren düğüm değiştirilir.
- Düzeltildi: kesinti sırasında hiçbir düğümün geçemediği bir test turu artık düğümlerin aleyhine sayılmıyor, bu yüzden kasa boşalmıyor. Tek başına test edilen düğüm yine sayılıyor.
- Düzeltildi: PIA kapalı kaldıkça kurtarma kontrolleri 5 dakikada bir başlayıp 30 dakikada bire kadar seyrekleşiyor, saatlerce 5 dakikada bir çalışmıyor.
- Düzeltildi: hız kontrolü izleyici başladıktan sonra 5 dakika bekliyor. Son hız kontrolünün ve kasa yenilemesinin zamanı yeniden başlatmada korunuyor, bu yüzden yeniden başlatma bunları erken çalıştırmıyor.
- Düzeltildi: günlük satırları indirilemeyen listenin adını veriyor ve her düğüm 0 Mbps ölçtüğünde "hiçbir düğüm bir şey indirmedi" diyor. Boş hız satırı kalktı.
- Değişti: düğüm taramaları 8 sn sınırla aynı anda 64 el sıkışma testi ve aynı anda 256 port kontrolü çalıştırıyor, bu yüzden tarama daha kısa sürüyor.
- Güncellendi: serde 1.0.230 (1.0.229 geri çekildi) ve Cargo.lock içindeki diğer crate'ler.

## 2.1.9 (2026-12-06)

**Neden güncellemeli:** arka plan izleyicisini kapatmak artık oturum açılışında başlamasını gerçekten durduruyor ve açmak artık Görev Zamanlayıcı'nın reddettiğini söylemiyor.

- Düzeltildi: yönetici adımıyla oluşturulan oturum açma görevinin üzerine yazılamıyordu, bu yüzden izleyiciyi açmak Başlangıç klasörüne dönüyor ve Görev Zamanlayıcı'nın reddettiğini söylüyordu. İzleyiciyi sizin için zaten çalıştıran bir görev artık kurulu sayılıyor.
- Düzeltildi: izleyiciyi kapatmak böyle bir oturum açma görevini yerinde bırakıyordu, bu yüzden izleyici yine oturum açılışında başlıyordu. Artık her zaman kaldırılıyor; yalnızca bir yönetici kaldırabiliyorsa tek bir UAC istemi çıkıyor.
- Güncellendi: serde_json 1.0.157, fancy-regex 0.21.0, ureq 3.6.0, cargo-deny 0.22.3 ve Cargo.lock içindeki diğer crate'ler.

## 2.1.8 (2026-12-01)

**Neden güncellemeli:** yeni bir düğüm kümesi PIA'nın bağlantısının kesilmesini beklerken pencere artık çalışan düğümlerin yeniden başlatılması gerektiğini söylemiyor.

- Düzeltildi: PIA bağlıyken yeni düğüm kümesi, PIA kopmasın diye PC tünelinin sonraki yeniden başlatılmasını bekler. Pencere bu durumda, çalışan düğümler iyi olduğu halde düğümleri bekliyor gösterip yeniden başlatma istiyordu. Artık PC tünelinin çalıştırdığı düğümleri gösterip test ediyor ve yeni kümenin beklediğini söylüyor.
- Güncellendi: windows-sys 0.101.0 ve Cargo.lock içindeki diğer crate'ler.

## 2.1.7 (2026-11-30)

**Neden güncellemeli:** bu bilgisayardaki ve router'daki sing-box her güncelleme denetiminde kontrol ediliyor, router komutları daha güvenli ve sürüm derlemesi artık geri çekilmiş bir crate kullanmıyor.

- Değişti: Güncellemeleri denetle artık bu bilgisayar ve router için sing-box'ı da kontrol ediyor ve her biri için bir satır gösteriyor. Bu bilgisayar için daha yeni bir sing-box hemen kurulur; router için önce sorulur.
- Değişti: arka plan kontrolü yeni sing-box'ı günde bir değil, 6 saatte bir arıyor. Pencere kapalıyken yeni bir router derlemesi bir kez duyurulur.
- Değişti: router güncelleme teklifindeki Sonra, teklifi 3 gün değil 4 saat gizler.
- Düzeltildi: iki sing-box güncellemesi aynı anda çalışıp birbirinin üzerine yazabiliyordu. Artık aynı anda yalnızca biri çalışıyor.
- Güvenlik: router komutları API sırrını, düğüm etiketlerini ve adreslerini tırnaklı değerler olarak geçiriyor. Router'ın kabuğuna yalnızca düz, herkese açık bir IPv4 adresi ulaşır.
- Güvenlik: sha2 0.11.2, crates.io'dan geri çekildi. Reality Hop artık 0.11.3 kullanıyor.
- Değişti: kurulum sayfasındaki yıldız kartı güncelleme penceresindekiyle aynı.
- Değişti: Tauri 2.13.0, action-gh-release 3.0.5 ve güncellenmiş crate'ler.

## 2.1.6 (2026-11-27)

**Neden güncellemeli:** router güncelleme teklifi artık Ayarlar'ın arkasında kaybolmuyor, Ayarlar yükseltmeleri doğru adlandırıyor ve güncelleme denetimleri birkaç yeniden başlatmadan sonra artık başarısız olmuyor.

- Düzeltildi: Ayarlar, 1.15.0-alpha.13'ten 1.15.0-alpha.15'e gibi daha yeni bir alfa veya beta derlemesine sürüm düşürme diyordu.
- Düzeltildi: router güncelleme teklifi arkasında beklerken Ayarlar'ı kapatmak Sonra sayılıyor ve teklifi 3 gün gizliyordu. Teklif artık Ayarlar kapandıktan sonra yeniden görünüyor.
- Düzeltildi: bir saat içindeki birkaç yeniden başlatma GitHub'ın istek sınırını tüketiyor ve güncelleme denetimleri HTTP 403 ile başarısız oluyordu. GitHub'ın yanıtları 15 dakika saklanıyor ve GitHub reddettiğinde son yanıt kullanılıyor.
- Değişti: router derleme iş akışı github-actions[bot] olarak değil, depo sahibi olarak commit atıyor.

## 2.1.5 (2026-11-27)

**Neden güncellemeli:** PIA yeniden bağlanırken Şimdi kontrol et ve tünel yeniden başlatmaları artık çalışan düğümleri ölü göstermiyor.

- Düzeltildi: Şimdi kontrol et ve tünel yeniden başlatıldıktan sonraki kontrol, düğümleri PIA yeniden bağlanırken test ediyor ve çalışan düğümleri ölü gösteriyordu. Artık PIA'yı 45 sn'ye kadar bekliyorlar ve başarısız bir düğümü ölü işaretlemeden önce 10 sn sonra yeniden test ediyorlar.
- Değişti: router'ın sing-box derlemeleri 6 saatte bir kontrol ediliyor ve Linux testlerinden sonra, birleştirilecek bir pull request olmadan kendiliğinden yayımlanıyor. Reality Hop router'ı güncellemeden önce yine soruyor.

## 2.1.4 (2026-11-27)

**Neden güncellemeli:** PC tüneli PIA bağlıyken artık ölü düğümleri tutmuyor, router cihazları artık yalnızca router'dan başarısız olan düğümleri almıyor ve router bir çökmeden sonra tünelini yeniden başlatıyor.

- Düzeltildi: PIA bağlıyken PC tüneli, PIA "Disconnected" gösterene kadar eski düğüm kümesini tutuyordu ve PIA bunu nadiren gösterir. Artık bekleyen kümeyi PIA koptuğunda veya çalıştırdığı düğümlerin yarısından azı çalıştığında alıyor.
- Düzeltildi: yalnızca router'dan başarısız olan düğümler hiç değiştirilmiyordu. Saatlik kontrol artık router'ın tünelini de test ediyor ve orada 30 sn arayla iki kez başarısız olan düğümleri değiştiriyor.
- Düzeltildi: router'daki sing-box çökerse veya yeniden başlatmadan sonra geri gelmezse router cihazları internetsiz kalıyordu. Router'ın kendini onarması artık onu 2 dakika içinde yeniden başlatıyor. Bilerek kapatılan bir hizmete dokunulmuyor.
- Değişti: Rust 1.100.1, cargo-deny 0.22.2 ve güncellenmiş crate'ler.

## 2.1.3 (2026-11-25)

**Neden güncellemeli:** seçilecek daha çok düğüm, artık iyi düğümleri elemeyen hız testleri ve her testi çalışırken gösteren Adaylar.

- Düzeltildi: CacheFly yerine geçen bir sayfa gönderdiğinde hız ve kalıcı bağlantı testleri iyi düğümleri eliyordu. Bu durumda Cloudflare'e geçiyorlar.
- Düzeltildi: değişimden sonra testini geçemeyen, elde tutulan bir düğüm çalışıyor diye işaretlenebiliyordu. Artık değiştiriliyor veya başarısız işaretleniyor.
- Düzeltildi: PIA kopması sırasındaki düğüm testi hataları düğümün aleyhine sayılıyordu. Artık sayılmıyor.
- Düzeltildi: hiçbir yedek daha iyi sonuç vermediğinde Düzelt düğmeleri seçili düğümü bırakıyordu. Artık onu tutuyorlar.
- Değişti: düğüm listesi artık [morpheusadam/v2ray-config](https://github.com/morpheusadam/v2ray-config) kaynağından da geliyor; FastNodes'un yanında önce o okunuyor. Uygulama, belgeler ve LICENSE onu anıyor.
- Değişti: 0 Mbps dahil yavaş düğümler kendilerine ait bir hız testi alıyor.
- Değişti: Adaylar her testi çalışırken gösteriyor ve ping'ler ile sonuçlar geldikçe satırları sıralıyor. Tümünü test et düğmesi var. Ping sürerken satırda 443 ping'i boş görünüyor ve bir hatanın nedeni aranırken "?" görünmüyor. Günlük hata nedenlerini sayıyor.
- Değişti: meşgul çubuğu, işlemin geçen seferki süresine göre soldan sağa doluyor ve açık her iletişim kutusunun üstünde de görünüyor.

## 2.1.2 (2026-11-25)

**Neden güncellemeli:** düğüm listesi yeniden indiriliyor, Mac tüneli PIA değişikliklerinde ayakta kalıyor ve taramalar gerçekten çalışan düğümleri daha çabuk buluyor.

- Düzeltildi: kaynağı yeni bir dala taşıdığı için düğüm listesi 404 döndürüyordu. Reality Hop yeni adresi okuyor.
- Düzeltildi: macOS'ta PC tüneli, PIA rotaları her değiştirdiğinde tüm bağlantıları kapatıyordu.
- Düzeltildi: PIA arkasındaki bir Mac'te 443 ping'i yaklaşık 1 ms'de yanıt veriyor ve hiçbir anlam taşımıyordu. Artık sunucunun TLS hello'ya verdiği yanıtın süresi ölçülüyor.
- Düzeltildi: ağ arızası sırasındaki bir tarama iyi düğümleri sonraki testlerin dışında bırakıyordu. Sonradan geçebilecek hatalar 1 saat sonra siliniyor. Yanlış sertifikalı düğümler dışarıda kalıyor.
- Düzeltildi: art arda PIA kopmaları her kopma için bir suçlu arama ve bir düğüm testi başlatıyordu. Artık her dizi için birer tane çalışıyor ve PIA kararlı olana kadar düğüm değişimi veya hız kontrolü yapılmıyor.
- Düzeltildi: PIA yeniden bağlandığında sabitlenmiş düğüm bırakılıyordu.
- Düzeltildi: Reality Hop'un kalan test adresleri PIA'nın atlama listesinde kalıyordu.
- Düzeltildi: pencerenin kaydırma çubuğu köşesi beyazdı.
- Değişti: çalışan düğümler 6 yuvanın tamamı üzerinden sayılıyor ("5 / 5" değil, "5 / 6"). Boş yuva tepsi halkasında kırmızı görünüyor.
- Değişti: düğümler her dakika kalıcı bağlantı ve en düşük hız testiyle yeniden test ediliyor. Yönlendirme, gerçekten kullanılan PIA sunucusunu izliyor. Günlükte her bağlantı için bir satır var.
- Değişti: daha hızlı düğüm testleri, önce en hızlı düğümlerin test edilmesi ve daha adil bir hız testi. Taramalar ilk grubu geçip 6 düğüme tamamlıyor.
- Değişti: bir düğümü sabitlemek için PC veya Router'ı üzerine sürükleyin. Pencere sabitlenmiş düğümü kullanımda gösteriyor. Adaylar'da 50 tane daha test et ve 200ms+ etiketi var.
- Değişti: Quad9 Fransa'ya hizmeti durdurduğu için Reality Hop, Fransa'da adları Cloudflare (1.1.1.2) ile çözüyor.
- Değişti: Mac kenar çubuğu simgeleri Windows'takilerle aynı. Belgelere Mac kurulum ekran görüntüleri ve PIA DNS ayarları eklendi.

## 2.1.1 (2026-11-24)

**Neden güncellemeli:** PIA bir kopmadan sonra daha çabuk dönüyor, yavaş düğümler bir saat içinde yakalanıyor ve pencere daha çok şey gösterip tepsiyle uyuşuyor.

- Düzeltildi: bir PIA kopmasından sonra tünel, trafik geçirmeyi bırakmış olsa bile aynı düğümü 10 dakikaya kadar tutuyordu. Artık kopmada her düğüm hemen test ediliyor ve PIA'yı bozan ama hızlı testi hâlâ geçen düğüm 10 dakika kenara ayrılıyor.
- Düzeltildi: seçildikten sonra yavaşlayan bir düğümü yalnızca 6 saatlik hız kontrolü yakalıyordu. Hız kontrolü artık her dönemsel kontrolle çalışıyor (Ayarlar: 1 ila 24 saatte bir) ve siz oyun oynarken veya indirirken yine bekliyor.
- Düzeltildi: tepsi yavaş düğümü turuncu, pencere ise yeşil gösteriyordu. Pencere artık onu "Çalışıyor ama yavaş" diye işaretliyor; pencere simgesi ve kenar çubuğu noktası tepsiyi izliyor.
- Düzeltildi: barındırma şirketi adları 22 karakterde kesiliyordu. Artık 60 karaktere kadar saklanıyor ve kesilen adlar yeniden sorgulanıyor.
- Düzeltildi: bitmemiş yazmalar (.tmp) ve diğer artık dosyalar kurulum klasöründe kalıyordu. Başlangıçta siliniyorlar ve rh-test.exe her düğüm testinden sonra siliniyor.
- Düzeltildi: tepsi ipucu, Windows'un gösterdiği 127 karakteri aşınca sonunu kaybedebiliyordu.
- Değişti: düğüm tabloları ve Adaylar barındırma şirketini (SAĞLAYICI) gösteriyor ve DURUM için yer bırakarak sütunlarını içeriğe göre boyutlandırıyor.
- Değişti: Son 24 saat grafiğinde Temizle düğmesi, PIA geri geldi açıklaması, PIA kesinti toplamları ve her olay için ipuçları var. Sorun raporlarına PIA kesinti süresi eklendi.
- Değişti: tepsi ipucu sürümü gösteriyor.

## 2.1.0 (2026-11-23)

**Neden güncellemeli:** özellikle tek router'da iki bilgisayarla çok daha az PIA kopması ve oyun oynarken hız testi yok.

- Düzeltildi: başka bir bilgisayar router'ın düğümlerini değiştirdiğinde bu bilgisayar tünelini hemen yeniden başlatıyor ve PIA kopuyordu. Artık PIA bağlıyken çalışan düğümlerini koruyor ve yeni kümeyi PIA bağlı değilken veya sonraki yeniden başlatmada alıyor.
- Düzeltildi: uzun bağlantıları bozan bir düğüm her kontrolü geçiyor ve PIA'yı birkaç dakikada bir koparıyordu. Bir saat içindeki 3 PIA kopmasında kullanımda olan düğüm artık hemen değiştiriliyor ve 12 saat dışarıda tutuluyor.
- Düzeltildi: Durdur'dan sonra Başlat veya Ayarlar'da arka plan izleyicisini yeniden açmak, Reality Hop yeniden açılana kadar izleyiciyi başlatmıyordu.
- Düzeltildi: PIA'nın durum akışı izleyici durduktan sonra da çalışmaya devam ediyordu.
- Düzeltildi: pencere ve izleyici düğümleri ve tüneli aynı anda değiştirebiliyor, penceredeki İptal izleyicinin işini durdurabiliyordu. Artık sırayla çalışıyorlar ve İptal yalnızca pencerenin işlemini durduruyor.
- Değişti: 6 saatlik hız kontrolü, tünelden trafik geçerken (oyun, görüşme, indirme) bir güne kadar bekliyor. Hâlâ çalışan yavaş bir düğümü değiştirmek, PIA bağlıyken artık tüneli yeniden başlatmıyor.
- Değişti: router'dan alınan düğümler artık o anda indirme testinden geçirilmiyor.
- Değişti: anonim sorun raporlarına PC tüneli ve PIA durumu, her düğümün 48 saatlik ping'leri ve 48 saatlik etkinlik geçmişi eklendi. Kişisel olan her şey yine çıkarılıyor.
- Değişti: rh-test.exe artık 79 MB'lık ikinci bir kopya yerine rh-core.exe'ye sabit bağlantı ve bir programı beklemek Windows'ta daha az işlemci kullanıyor.

## 2.0.7 (2026-11-21)

**Neden güncellemeli:** Ayarlar'daki Güncellemeleri denetle artık güncelleme olduğunda güncelleme penceresini gösteriyor.

- Düzeltildi: Ayarlar'daki Güncellemeleri denetle güncellemeyi buluyor ama göstermiyordu. Artık Ayarlar kapanıyor ve güncelleme penceresi açılıyor.

## 2.0.6 (2026-11-21)

**Neden güncellemeli:** Son 24 saat açıklaması artık her etiketi iki kez göstermiyor.

- Düzeltildi: pencere açılırken grafik kısa arayla iki kez çizildiğinde Son 24 saat açıklaması PIA koptu, Düğüm değişti, Tünel yeniden başladı ve Kurtarma etiketlerini iki kez gösterebiliyordu.
- Değişti: jiff 1.0.2.

## 2.0.5 (2026-11-20)

**Neden güncellemeli:** Durdur ve Yeniden başlat artık PC tünelini gerçekten kapatıyor ve klasör ile GitHub düğmeleri yeniden çalışıyor.

- Düzeltildi: Windows, Reality Hop'un PC tünelini kapatmasına izin vermediğinde Durdur onu çalışır bırakıyordu, bu yüzden VPN uygulaması yine bağlanabiliyordu. Durdur artık onu aynı UAC adımında kapatıyor.
- Düzeltildi: Yeniden başlat "an old rh-core would not stop" ile başarısız oluyor ve tünel eski düğümleri tutuyordu. Reality Hop artık onu kapatmak için bir kez UAC istiyor, sonra yeni düğümlerle başlatıyor.
- Düzeltildi: Arka uç klasörünü aç, Günlük klasörünü aç, GitHub'da yıldız ver ve GitHub'daki tüm değişiklikler Windows'ta hiçbir şey yapmıyordu.
- Yeni: PC tüneli kutucuğu Yeniden başlatma gerekli dediğinde tüneli yeniden başlatmak için ona tıklayın.
- Yeni: etkinlik günlüğüne gitmek için durum satırındaki bir soruna tıklayın; içindeki logs/core.log o dosyayı açar.
- Yeni: güncelleme penceresi her seferinde GitHub'da yıldız istiyor.
- Değişti: toml 1.2.2, toml_edit 0.25.20 ve toml_parser 1.1.6.
- Değişti: etkinlik günlüğü, kurulum günlüğü, durum satırı ve bildirimlerdeki her satır büyük harfle başlıyor. Ctrl+A yalnızca günlüğü seçiyor ve kaydırdığınızda ilerleme çubuğu üstte kalıyor.

## 2.0.4 (2026-11-20)

**Neden güncellemeli:** penceredeki etiketler ve durum satırları her dilde büyük harfle başlıyor.

- Değişti: durum satırları, iletişim kutusu durumları, kurulum adımları ve tepsi ipucu artık 9 dilin hepsinde büyük harfle başlıyor (örneğin "Kontrol ediliyor", "Tünelde değil", "Sonraki otomatik kontrol").
- Belgeler: README, Reality Hop'un çalıştığı ağları İngilizcede ve çevirilerde büyük harfle listeliyor.
- Değişti: url 2.5.9, form_urlencoded 1.2.3, walkdir 2.5.1 ve Linux derlemelerinde zbus 6.5.0.

## 2.0.3 (2026-11-20)

**Neden güncellemeli:** pencere her şeyi gösteren bir boyutta açılıyor ve sizin başlattığınız bir güncelleme notlarını artık iki kez göstermiyor.

- Düzeltildi: pencere biraz kısa ve kaydırma çubuğuyla açılıyordu. Artık ilk çiziminde ekranı aşmadan sığacak kadar büyüyor.
- Düzeltildi: Güncelle düğmesiyle bir güncelleme kurduktan sonra Reality Hop ana sayfaya dönüyor. Yenilikler yalnızca otomatik güncellemeden sonra görünüyor.
- Düzeltildi: Mac'te her güncelleme Dock'un son kullanılan uygulamalarında bir Reality Hop daha bırakıyordu. Güncellemeler artık aynı uygulama klasörünü koruyor.
- Belgeler: Mac'te ilk açılış için adım adım yardım (Sistem Ayarları → Gizlilik ve Güvenlik → Yine de Aç); README'de, sorun giderme kılavuzunda ve sürüm notlarında.
- Değişti: cc 1.11.3 ve Linux derlemelerinde zcheapstr 1.4.0 ile zruntime 0.2.4.

## 2.0.2 (2026-11-19)

**Neden güncellemeli:** Reality Hop artık bir güncellemeden sonra size haber veriyor ve neyin değiştiğini gösteriyor; tepsi simgesi de yeniden pencereyle uyuşuyor.

- Yeni: bir güncellemeden sonra Reality Hop'u ilk açtığınızda, elinizdeki sürümden bu yana neyin değiştiğini gösteriyor.
- Yeni: arka planda otomatik bir güncellemeden sonra bir bildirim hangi sürümün kurulu olduğunu söylüyor.
- Yeni: kurulumun karşılama sayfası ve Yenilikler penceresi bağlantısıyla birlikte GitHub'da yıldız istiyor.
- Düzeltildi: pencere düğümleri kontrol ettikten sonra tepsi simgesi eski bir sonuca dönüyordu, bu yüzden ikisi uyuşmuyordu.
- Değişti: Windows indirmesi yaklaşık 220 KB daha küçük. Reality Hop artık hiç kullanmadığı Tauri özelliklerini derlemeye katmıyor.
- Belgeler: 9 dilin hepsinde yeni ekran görüntüleri.
- Değişti: serde_with 3.25.0 ve Linux derlemelerinde zbus 6.4.0 ile zcheapstr 1.3.0.

## 2.0.1 (2026-11-19)

**Neden güncellemeli:** Reality Hop, Windows'ta daha az arka plan komutu çalıştırıyor, bu yüzden güvenlik tarayıcılarının onu işaretlemesi için daha az neden var.

- Değişti: Windows'ta Reality Hop eski kopyalarını, izleyicileri ve PIA monitörlerini PowerShell ve WMI ile değil, Windows'un kendisi aracılığıyla bulup durduruyor.
- Değişti: Windows'ta önyükleme görevi olmayan bir bilgisayar artık her başlangıçta bunu Görev Zamanlayıcı'ya sormuyor. Yanıt `this-pc.json` içinde saklanıyor.
- Düzeltildi: ana pencere "PC + Router" yazısını büyük R ile gösteriyor.
- Belgeler: README rozetleri 9 dilin hepsinde yuvarlatılmış köşeli.
- Değişti: pin-project-lite 0.2.18 ve derleme bağımlılıkları cargo-deny 0.22.0 ile denetliyor.

## 2.0.0 (2026-11-19)

**Neden güncellemeli:** Reality Hop, Rust ile yeniden yazıldı: aynı düğümler, ayarlar ve router kurulumuyla çok daha küçük bir indirme.

- Değişti: tüm uygulama [Tauri](https://github.com/tauri-apps/tauri) ile Rust'ta yeniden yazıldı. Windows indirmesi 43 MB yerine 12 MB, her Mac disk görüntüsü 15-16 MB yerine 4.2-4.6 MB.
- Değişti: Windows'ta kurulum tek bir `RealityHop.exe`; açılacak bir `app-<version>` klasörü yok. Güncelleme exe'yi yerinde değiştiriyor.
- Değişti: pencere ve arka plan izleyicisi tek bir işlemde çalışıyor. İzleyici çalışırken Reality Hop'u açmak onun penceresini açıyor.
- Değişti: pencerede, iletişim kutularında ve kurulum sihirbazında yuvarlatılmış köşeler ve yüzen panellerle yeni bir görünüm.
- Korunuyor: 1.x'ten güncelleme ayarlarınızı, düğümlerinizi, kasayı, geçmişi, günlükleri, router kurulumunu, oturum açılışında başlatmayı ve önyüklemede başlatmayı korur. Yeniden kurulacak bir şey yok.
- Yeni: Mac'te Reality Hop'u disk görüntüsünden başlatmak artık önce onu Uygulamalar'a sürüklemenizi istiyor. Disk görüntüsünü gösteren bir oturum açma öğesi yeniden başlatmadan sonra çalışmaz.
- Yeni: Mac'te Reality Hop başka bir klasöre taşındıysa oturum açma öğesi sonraki açılışta yeni yeri gösterir.
- Not: Windows'ta pencere Microsoft Edge WebView2 kullanıyor. Windows 11'in ve güncel Windows 10'un parçasıdır.
- Belgeler: 9 dilin hepsinde yeni ekran görüntüleri ve Rust kaynağı için bir derleme kılavuzu. Python kaynağı, derleme dosyaları ve Python derleme araçları depodan kaldırıldı; sürüm denetimleri ve router'ın sing-box derlemesi artık Rust'ta çalışıyor (`rust/tools`). 1.7.2 ve öncesi, sürümlerde ve git geçmişinde duruyor.

## 1.7.2 (2026-11-17)

**Neden güncellemeli:** PIA'nın Split Tunnel ayarı Windows'ta kendiliğinden yapılıyor, Fransa için çalışan bir DNS seçeneği var ve güncellemeler daha erken geliyor.

- Yeni: Windows'ta Reality Hop, rh-core.exe ve rh-test.exe dosyalarını PIA'nın Split Tunnel'ına Bypass VPN olarak kendisi ekliyor. Kendi kurallarınız kalıyor ve kaldırma yalnızca onun kurallarını siliyor. Elle yapılan adımlar ve ekran görüntüleri, diğer VPN uygulamaları için ve başarısız olursa diye belgelerde duruyor.
- Yeni: ilk kurulum, dilden sonra Fransa'da yaşayıp yaşamadığınızı soruyor. Quad9, bir Paris mahkemesi kararının ardından 24 Kasım 2026'da Fransa'ya hizmeti durduruyor; "Evet" PC ve router yapılandırmalarını Cloudflare'e (1.1.1.1) geçiriyor.
- Yeni: Adayları göster, 6 tanesi çalışana veya hiç kalmayana kadar 443'te yanıt veren sonraki düğümleri test etmeyi sürdürüyor.
- Değişti: uygulama güncelleme denetimi oturum açıldıktan 2 dakika sonra, ardından 6 saatte bir çalışıyor (önceden 15 dakika, sonra günlük). Her denetim 1 GitHub API çağrısı; sınır IP başına saatte 60.
- Değişti: Mac uygulaması hiç kullanmadığı görüntü kitaplıklarını içermiyor ve disk görüntüsü daha güçlü (LZMA) sıkıştırma kullanıyor: daha küçük bir indirme.
- Değişti: sürüm derlemesi her Mac çipini kendi derlemesi biter bitmez test ediyor, bu yüzden bir sürüm daha erken tamamlanıyor.
- Düzeltildi: Mac'te bir güncellemeden sonra yeni kopya eskisini 10 dakika sonra değil hemen siliyordu; eski kopya o sırada hâlâ kapanıyor olabilirdi.
- Belgeler: Mac için PIA'yı Mac App Store'dan değil, web sitesinden edinin: App Store sürümünde Multi-Hop ve Split Tunnel yok.

## 1.7.1 (2026-11-17)

**Neden güncellemeli:** her dildeki kurulum adımları artık Mac'i de kapsıyor.

- Düzeltildi: çevrilmiş README'ler yalnızca Windows indirmesinden söz ediyordu. Artık her biri Apple silicon ve Intel `.dmg` dosyalarını ve macOS 15 veya üstünü listeliyor.
- Düzeltildi: derleme kılavuzu artık her sürümde exe'nin ve iki Mac disk görüntüsünün, her biri için bir SHA-256 ile bulunduğunu söylüyor.

## 1.7.0 (2026-11-17)

**Neden güncellemeli:** Reality Hop artık PIA'nın kill switch'i açıkken Apple silicon ve Intel Mac'lerde çalışıyor.

- Yeni: macOS uygulaması (macOS 15 veya üstü). Her sürümde `RealityHop-mac-apple-silicon.dmg` ve `RealityHop-mac-intel.dmg` var: Reality Hop'u Uygulamalar'a sürükleyin. Verilerini kullanıcınızın Kitaplık klasöründe tutar, yönetici parolası olmadan oturum açılışında başlar, izleyiciyi menü çubuğunda gösterir ve sürümden kendini günceller.
- Yeni: Mac'te Reality Hop kendini PIA'nın Split Tunnel listesine (Bypass VPN) ekler ve 6 düğüm adresini orada tutar, böylece PIA'nın kill switch'i ve Advanced Kill Switch açık kalır. Yeni düğümler tünel onlara geçmeden önce eklenir, eskiler sonra silinir; kendi kurallarınız kalır.
- Yeni: Mac'te PIA'yı kontrol et, başka bir DNS uygulaması (NextDNS gibi) açıkken uyarır; bu durum PIA bağlıyken hiçbir adın çözülmemesine yol açar.
- Düzeltildi: Reality Hop durdurulmuşken bir düğüm değişimi veya yeniden başlatma artık tüneli başlatmıyor; yeni düğümler sonraki Başlat'ta kullanılıyor.
- Düzeltildi: bir ad sorgusu yanıtsız kaldıktan sonra indirmeler her seferinde 30 saniye beklemek yerine 10 dakika boyunca önce tünelden geçiyor.
- Düzeltildi: kurulumda seçilen düğümlerin konumları "?" kalmak yerine ilk kontrolde doluyor.
- Değişti: Mac'te pencere, 9 dilin hepsinde, Windows'un "PC" dediği yerde "Mac" diyor.

## 1.6.2 (2026-11-16)

**Neden güncellemeli:** Farsça ve Arapçada 1.15.0-alpha.13 gibi sing-box sürümleri artık doğru okunuyor.

- Düzeltildi: Farsça ve Arapçada son ekli sürümler (1.15.0-alpha.13) kenar çubuğunda, Ayarlar'da, router güncelleme penceresinde ve durum satırında parçaları yer değiştirmiş görünüyordu. Artık soldan sağa olarak işaretleniyorlar.
- Belgeler: 9 dilin hepsinde, yeni bir galeri düzeninde yeni ekran görüntüleri.

## 1.6.1 (2026-11-16)

**Neden güncellemeli:** pencere artık eski router sonuçlarını güncelmiş gibi göstermek yerine router'a ulaşılamadığını söylüyor.

- Düzeltildi: router'ın ağından uzaktayken pencerenin router bölümleri hiçbir şey göstermiyor veya eski veriler gösteriyordu. Artık Router tüneli kutucuğu "Bağlı değil", Router cihazları kartı "Router bağlı değil" gösteriyor ve kenar çubuğu bunu router'ın sing-box sürümünün altında gösteriyor. Router yeniden yanıt verince üçü de sonraki kontrolde temizleniyor.

## 1.6.0 (2026-11-15)

**Neden güncellemeli:** router artık GL.iNet'in 1.9.7'si yerine, flash belleğine sığacak kadar küçük derlenmiş güncel bir sing-box çalıştırabiliyor.

- Yeni: Reality Hop'un kendi router sing-box derlemesi (arm64 router'lar). Aynı resmi kaynak, router'ın kullanmadığı her şey çıkarılmış olarak: 27 MB yerine 18 MB. Kararlı (1.14.4) ve test derlemeleri (1.15.0-alpha.13).
- Yeni: Reality Hop günde bir kez yeni bir router derlemesi arıyor ve router'ı güncellemeden önce soruyor. Güncelleme SHA-256'yı denetliyor, yeni derlemeyi router yapılandırmasıyla test ediyor, eski derlemeyi router'ın RAM'inde tutuyor ve yenisi başlamazsa geri koyuyor.
- Yeni: router'ın kanalı Ayarlar'dan seçiliyor: Bu bilgisayarla aynı, Kararlı veya Test derlemeleri. Kenar çubuğu PC'deki ve router'daki sing-box sürümünü gösteriyor.
- Değişti: Router'a gönder, yapılandırmayı router'daki sing-box'ın okuduğu biçimde gönderiyor (yeni derlemeler için 1.12+ biçimi, GL.iNet paketi için eskisi). DNS, tünel üzerinden HTTPS ile Quad9 olarak kalıyor.
- Not: router'ın Plug-ins sayfası GL.iNet'in 1.9.7 paketini göstermeye devam eder. Gerçekten çalışan sürümü kenar çubuğu gösterir. Bkz. router-core/README.md.

## 1.5.8 (2026-11-14)

**Neden güncellemeli:** "Router kullanıyor" artık bir düğüm değişiminden hemen sonra görünüyor ve Güncellemeleri denetle tekrar tekrar tıklanabiliyor.

- Düzeltildi: Hepsini değiştir, bir düzeltme, Router'a gönder veya Kurtarma'dan sonra tablolar router'ın düğümünü sonraki Şimdi kontrol et'e kadar göstermiyordu. Uygulama artık göndermeden hemen sonra ve router düğüm değiştirdiyse diye 20 sn sonra bir kez daha router'a soruyor.
- Değişti: Güncellemeleri denetle hep tıklanabilir ve her tıklamada GitHub'a soruyor. Yanıt, kapatmanız gereken bir kutu yerine saatiyle birlikte düğmelerin altında görünüyor.

## 1.5.7 (2026-11-14)

**Neden güncellemeli:** PC ve router aynı düğümü kullandığında düğüm tabloları artık doğru görünüyor.

- Düzeltildi: PC ve router aynı sunucuyu kullandığında yalnızca "PC kullanıyor" görünüyordu. Artık iki tablo da "PC ve Router kullanıyor" gösteriyor.
- Düzeltildi: tablolar etkin düğümü yuva adına göre eşleştiriyordu, bu yüzden adı aynı ama sunucusu farklı bir yuva işaretlenebiliyordu. Artık sunucu adresine göre eşleştiriyorlar.
- Değişti: Şimdi kontrol et, tek bir hızlı istekle router'a hangi düğümü kullandığını da soruyor. Yalnızca router'a ulaşılabildiğinde çalışır ve hiçbir düğümü test etmez.

## 1.5.6 (2026-11-14)

**Neden güncellemeli:** etkinlik günlüğü ve sorun raporları tamamen İngilizce kalıyor, böylece destek onları her dilde okuyabiliyor.

- Düzeltildi: Farsça, Arapça ve diğer çevirilerde düğüm kontrolü etkinlik günlüğüne "PC tunnel" ve "Router devices" ifadelerini seçilen dilde yazıyordu. Artık günlüğün geri kalanı gibi İngilizce yazıyor.

## 1.5.5 (2026-11-14)

**Neden güncellemeli:** düğüm tabloları artık her düğümün trafiğinizi hangi site gibi gösterdiğini gösteriyor.

- Yeni: ana sekmedeki düğüm tablolarında bir ÖN SİTE sütunu, düğümün kılığına girdiği siteyi adlandırıyor; örneğin Cloudflare, Yahoo, Apple veya Microsoft. Düğüm ayrıntıları penceresi yine tam adresi gösteriyor.

## 1.5.4 (2026-11-13)

**Neden güncellemeli:** bazı pencere boyutlarında Ayarlar'ı açmak pencereyi donduruyor ve yarım işlemci çekirdeği kullanıyordu. Artık olmuyor.

- Düzeltildi: bir ipucu tam satır sonu sınırına denk geldiğinde genel bakış kutucukları sonsuz bir döngüde birbirini yeniden boyutlandırabiliyordu (örneğin 1300 px genişliğinde, 1000 px veya daha kısa bir pencere). Pencere bu durumda Ayarlar açıldığında donuyordu.

## 1.5.3 (2026-11-13)

**Neden güncellemeli:** Reality Hop artık 9 dil konuşuyor, 40 yerine 50 aday test ediyor ve bir düğüm testi artık meşgul bir port, yavaş bir bilgisayar veya takılan bir indirme yüzünden başarısız olamıyor ya da asılı kalamıyor.

- Yeni: 9 dil: İngilizce, İspanyolca, Basitleştirilmiş Çince, Rusça, Ukraynaca, Farsça, Arapça, Türkçe ve Vietnamca. İlk açılışta birini seçin; Ayarlar → Dil'den değiştirin. Farsça ve Arapça sağdan sola okunur. Etkinlik günlüğü ve sorun raporları İngilizce kalır.
- Yeni: docs/lang içinde, README'nin üstünden bağlantı verilen çevrilmiş kılavuzlar.
- Değişti: her tarama 40 yerine en hızlı 50 adayı test ediyor. Kayıtlı 40 ayarı (eski varsayılan) bir kez 50'ye geçiyor.
- Değişti: düğüm testi aynı anda 5 yerine 10 kontrol çalıştırıyor ve sabit 2 sn sonra değil, test örneği hazır olur olmaz başlıyor.
- Düzeltildi: yavaş bir bilgisayarda test örneğinin başlaması 2 sn'den uzun sürebiliyordu; o zaman her düğüm başarısız oluyor ve çalışan düğümler değiştirilebiliyordu.
- Düzeltildi: düğüm testi sabit yerel portlar kullanıyordu; başka bir program veya ikinci bir test birini tuttuğunda tüm test başarısız oluyordu. Artık boş portları seçiyor.
- Düzeltildi: damla damla gelen bir indirmenin (bazı filtreler böyle yapar) süre sınırı yoktu ve bir kontrolü saatlerce tutabiliyordu. Artık her GitHub indirmesi belirli bir süre sonra duruyor ve sonraki kaynağı deniyor.
- Düzeltildi: pencere günlerce açık bırakıldığında etkinlik günlüğü sınırsız büyüyordu; artık son 2000 satırı tutuyor.
- Değişti: izleyici günlüğü artık bir düğüm başarısız olduktan 30 sn sonraki yeniden kontrolün sonucunu gösteriyor.
- Güvenlik: sürüm derlemesi softprops/action-gh-release 3.0.4 kullanıyor ve sürüm denetimi artık en yeni sürümünde olmayan her GitHub Action'ı reddediyor.

## 1.5.2 (2026-11-09)

**Neden güncellemeli:** daha hızlı hız testleri, Hepsini değiştir hızlı düğümlerinizi koruyor ve arka plan izleyicisi siz çıktıktan sonra geri geliyor.

- Düzeltildi: tepsi menüsünde Çık'tan sonra Reality Hop'u açmak arka plan izleyicisini (ve tepsi simgesini) yeniden başlatmıyordu. Artık "oturum açılışında arka planda çalış" açıkken başlatıyor.
- Düzeltildi: Adaylar'daki 6'sını da değiştir, daha az aday hızlı olsa bile her yuvayı değiştiriyor ve hız testinde hiçbir şey göndermeyen düğümler koyabiliyordu. Artık yalnızca en düşük hıza ulaşan düğümleri kullanıyor ve yalnızca o kadar yuvayı değiştiriyor; yanıt vermeyen düğüm 0 Mbps sayılıyor.
- Düzeltildi: kontrol, yeniden başlatılan tünel hâlâ açılırken çalıştığında Hepsini değiştir'den sonra Adaylar kapanmıyordu. Artık tüneli bekliyor, her zaman kapanıyor ve başarısız bir yuvayı ana pencerede gösteriyor.
- Düzeltildi: pencere bazen bir işlemden sonra PC tünelini iki veya üç kez kontrol ediyordu: izleyici, pencerenin kendi önceki sonucunu ona geri gönderiyordu.
- Değişti: hız testi önce aynı anda en fazla 8 düğüm çalıştırıyor; yalnızca karar veremediği düğümler kendi testlerini alıyor. 40 düğümlük tarama 41-56 sn yerine yaklaşık 35 sn sürüyor.
- Değişti: rh-core.exe için PIA Split Tunnel kuralı yalnızca All Other Apps, Use VPN olarak ayarlandığında gerekiyor. Kurulum ve kılavuzlar artık bunu söylüyor.

## 1.5.1 (2026-11-09)

**Neden güncellemeli:** Reality Hop artık düğümleri yalnızca ping'e göre değil indirme hızına göre seçiyor, bu yüzden VPN'iniz artık 1-5 Mbps veren bir düğüme binmiyor.

- Düzeltildi: en düşük ping'li düğüm 1-5 Mbps ile indirse bile trafiği hep o alıyordu. Her düğüm araması (Değiştir, Hepsini değiştir, Adaylar, Kurtarma, ilk kurulum) artık çalışan her düğüm üzerinden indirme hızını da ölçüyor ve en az 100 Mbps'ye ulaşan düğümleri öne koyuyor.
- Değişti: hattınız 100 Mbps'den yavaşsa bir düğümün son 24 saatte görülen en hızlı düğümün %70'ine ulaşması gerekir (en az 50 Mbps). 100 Mbps'lik bir hatta en iyi düğüm yaklaşık 93 Mbps verir, bu yüzden sabit 100 her düğümü reddederdi.
- Değişti: arka plan kontrolü 6 saatte bir kullanımdaki düğümleri de ölçüyor. Art arda iki testte en düşük değerin altında kalan düğüm, ona ulaşan bir yedekle değiştiriliyor; böyle bir yedek yoksa hiçbir şey değişmiyor. Her test düğüm başına yaklaşık 75 MB'a kadar indiriyor.
- Değişti: en düşük değer settings.json içindeki `min_mbps` (varsayılan 100; 0 hız testini kapatır).
- Değişti: kurulum ve VPN kılavuzu artık PIA Split Tunnel kuralını gösteriyor: rh-core.exe, Bypass VPN olarak ayarlı. Onsuz VPN bağlanamaz.

## 1.5.0 (2026-11-09)

**Neden güncellemeli:** kurulumdaki bir komut enjeksiyonunu kapatıyor, site adlarını sorun raporlarının dışında tutuyor ve tünel yeniden başlatmalarını ve kontrolleri hızlandırıyor.

- Güvenlik: tipografik kesme işareti (’) içeren bir klasör veya kullanıcı adı, tırnaklı bir PowerShell komutunu sonlandırıyordu. Kurulum bu durumda "the UAC prompt was declined" ile başarısız oluyordu ve özel hazırlanmış bir klasör adı kendi komutunu yönetici haklarıyla çalıştırabiliyordu. Artık her tırnak karakteri kaçışlı yazılıyor.
- Güvenlik: sorun raporu .sh, .md, .py, .zip, .pub veya .new ile biten site adlarını okunur bırakıyordu (örneğin crt.sh). Artık diğer tüm siteler gibi değiştiriliyorlar.
- Düzeltildi: Router'a anahtar ekle, kurulum klasörünün yolunda boşluk olduğunda (varsayılan C:\Program Files) router'ın ana makine anahtarını kaydetmiyor, adında & olan bir klasörden ise hiç çalışmıyordu.
- Düzeltildi: yeni Windows derlemelerinde Reality Hop, 2080 numaralı portu hangi programın tuttuğunu anlayamıyordu. Artık Windows'un kendi dinlenen port listesini okuyor.
- Düzeltildi: router özellikleri açık ve rh-core eksikken ölü bir düğümü değiştirmek 'ms' hatasıyla duruyordu.
- Düzeltildi: yavaş bir başlangıçta "Tüneli önyüklemede başlat" anahtarı kapalı görünüyor ve sing-box sürümü boş kalıyordu.
- Düzeltildi: Güncellemeleri denetle, GitHub yanıt verene kadar Ayarlar penceresini donduruyordu.
- Değişti: tünelin yeniden başlatılması daha hızlı (önyükleme başlatması olmayan bir testte 5.5 sn'den 0.5 sn'ye).
- Değişti: Şimdi kontrol et artık çıkış adresini düğümler test edilirken bir kez sorguluyor (bir testte yaklaşık 3 sn'den 1 sn'ye).
- Değişti: arka plan kontrolü her düğümü iki kez değil bir kez test ediyor ve artık çıkış adresini sorgulamıyor.
- Değişti: Güncelle düğmesinin animasyonu öncekinin yaklaşık üçte biri kadar işlemci süresi kullanıyor.

## 1.4.4 (2026-11-06)

**Neden güncellemeli:** günlük artık bir işlemin ne zaman bittiğini gösteriyor.

- Değişti: penceredeki her işlem "done (N s)" veya "cancelled" günlük satırıyla bitiyor, bu yüzden bitmiş bir kontrol artık takılmış görünmüyor.

## 1.4.3 (2026-11-05)

**Neden güncellemeli:** pencere ve tepsi simgesi artık her zaman aynı düğüm durumunu gösteriyor.

- Düzeltildi: pencere açıkken, izleyici düğümleri yeniden test ettikten veya tüneli yeniden başlattıktan sonra görev çubuğu simgesi eski bir sonucu koruyordu; bu yüzden tepsi yeşilken kırmızı görünebiliyordu. Pencere artık tepsi farklı bir şey gösterir göstermez yeniden kontrol ediyor.
- Düzeltildi: pencere son kapatıldıktan sonra düğümler değiştiyse pencere eski düğümlerin sonuçlarıyla açılıyordu. Artık "kontrol ediliyor" ile başlıyor.
- Değişti: Ayarlar'ın altındaki düğmelerin (Güncellemeleri denetle, Kurulumu yeniden çalıştır, Router'ı değiştir, Kaldır) üzerine gelince kırmızı olan bir çerçevesi var.
- Değişti: exe'nin dosya özelliklerinde artık bir açıklama var.

## 1.4.2 (2026-11-04)

**Neden güncellemeli:** bazı kişilerin 1.4.1'e güncellerken gördüğü çökme iletişim kutusunu düzeltiyor, bir onarımdan sonra tepsi simgesini güncel tutuyor ve antivirüs korumalı alanlarının işaretlediği şeyleri daha az yapıyor.

- Düzeltildi: 1.4.0'dan güncelleme "Error -5 while decompressing data" gösterebiliyordu. Kurulumu program klasörüne geçiren kopya artık önce diğer Reality Hop işlemlerini durduruyor ve onları yeni exe'den yeniden başlatıyor. Artık her güncelleme, exe değiştirilmeden önce onları durduruyor.
- Düzeltildi: izleyici ölü bir düğümü değiştirdikten veya PC tünelini yeniden başlattıktan sonra tepsi simgesi sonraki saatlik kontrole kadar eski, ölü düğümleri gösteriyordu. Artık çalışan düğümleri test edip simgeyi hemen güncelliyor.
- Düzeltildi: bazı bilgisayarlarda kurulum, yeni program klasörünü yerine taşırken "Access is denied" ile başarısız oluyordu (bir virüs tarayıcı yeni dosyaları hâlâ okuyordu). Reality Hop artık taramayı bekliyor ve gerekirse dosyaları tek tek taşıyor.
- Düzeltildi: Denetim Masası girişinin onarımı artık eski dosyaların temizliğinin başarısına bağlı değil.
- Güvenlik araçlarının işaretleyeceği daha az şey var:
  - rh-core sertifikaları sing-box'ın kendi Mozilla kök listesine göre denetliyor (sing-box 1.12 veya üstü), bu yüzden Windows artık onun adına kök sertifika eklemiyor.
  - İndirmeler, yeni kurulmuş bir Windows'ta PowerShell web isteğini değil, Reality Hop ile gelen Mozilla kök listesini kullanıyor.
  - Yönetici hakkı gerektiren adımlar kodlanmış bir komut olarak değil, okunabilir PowerShell metni olarak çalışıyor.
  - Tünel işlemi `tasklist` ve `taskkill` ile değil, doğrudan denetlenip durduruluyor. Denetim de daha hızlı.

## 1.4.1 (2026-11-04)

**Neden güncellemeli:** Reality Hop oturum açıldıktan sonra yaklaşık 90 saniye daha erken başlıyor, saniyenin küçük bir bölümünde açılıyor ve temiz kaldırılıyor.

- Oturum açılışında daha hızlı başlangıç: arka plan izleyicisi artık Başlangıç klasöründen (meşgul bir bilgisayarda yaklaşık 90 sn sonra) değil, oturum açıldıktan birkaç saniye sonra bir Görev Zamanlayıcı görevinden başlıyor. Yükseltilmiş olarak değil, sizin adınıza çalışıyor. İlk düğüm kontrolü yine 90 sn bekliyor, bu yüzden henüz hazır olmayan bir ağ ölü düğüm sayılmıyor.
- Daha hızlı açılış: Reality Hop artık program klasöründen çalışıyor (`RealityHop.exe` ve `app-<version>`), bu yüzden her başlangıçta `%TEMP%` içine hiçbir şey açılmıyor. Bir pencere 1 sn veya daha uzun yerine yaklaşık 0.3 sn'de açılıyor ve güncellemeden sonraki ilk başlangıç, açılan dosyaların antivirüs taraması için artık yaklaşık 13 sn beklemiyor.
- Düzeltildi: uzun süre çalışan bir izleyici açılmış dosyalarını bir geçici dosya temizleyicisine kaptırabiliyor ve router güncellemeleri "No such file or directory" ile başarısız oluyordu.
- Güncellemeler yine tek bir `RealityHop.exe` olarak geliyor. Reality Hop SHA-256'sını denetliyor, sonra yeni exe program klasörünü çalışanın yanına koyuyor. Bu güncellemeden sonraki ilk başlangıç kurulumunuzu kendiliğinden geçiriyor.
- PC tüneli artık normalin altında değil, normal öncelikte çalışıyor. Var olan kurulumlara bir kez soruluyor (tek bir UAC istemi).
- Düzeltildi: Reality Hop'un penceresi açıkken kaldırmak program klasörünü geride bırakıyordu. Kaldırma artık önce tüm Reality Hop işlemlerini durduruyor ve Windows'un uygulama hakkında tuttuklarını da siliyor (tepsi simgesi girişi, Başlat menüsü kutucuk önbelleği, ad önbelleği, kullanım sayacı).
- Düzeltildi: 1.0.x ile yapılan bir kurulum, artık olmayan bir klasörü gösteren bir Denetim Masası girişi tutuyordu, bu yüzden "Program kaldır" başarısız oluyordu. Giriş, pencere ilk açıldığında onarılıyor.
- Düzeltildi: yeni kurulmuş bir Windows'ta kurulum "CERTIFICATE_VERIFY_FAILED" ile başarısız olabiliyordu. Reality Hop artık Windows'un eksik kök sertifikayı almasını sağlıyor ve yeniden deniyor.
- Kaldırma iletişim kutuları Tk tüyünü değil, Reality Hop simgesini gösteriyor.
- Belgeler: Denetim Masası > Programlar > Program kaldır, bir kaldırma yolu olarak listeleniyor.

## 1.4.0 (2026-11-02)

**Neden güncellemeli:** bir düğümü değiştirmek artık her zaman PC tünelini yeniden başlatıyor ve tünelinizde az önce ölen bir düğüm yeniden sunulmuyor.

- Düzeltildi: router'a ulaşılamadığında "Bu düğümü düzelt", "Hepsini değiştir" ve Adaylar düğmeleri PC tünelini yeniden başlatmadan duruyordu. PC tüneli artık yine de yeniden başlıyor ve durum router'ın güncellenmediğini söylüyor.
- Düzeltildi: PC tünelinizde başarısız olan bir düğüm, siz onu değiştirdikten hemen sonra aday olarak geri gelebiliyordu. Böyle düğümler artık 12 saat veya tünelinizde yeniden çalışana kadar atlanıyor.
- Adaylar açıldığında kendiliğinden ping atıyor ve en hızlı 40'ı test ediyor. "En hızlı 40'ı test et" düğmesi kalktı; "Yeniden ping at ve test et" ikisini de yapıyor.
- "Seçilenleri yuvalara koy" artık diğer değiştirme düğmeleri gibi tüneli yeniden başlatıyor, yuvaları kontrol ediyor ve çalıştıklarında Adaylar'ı kapatıyor.
- Adaylar'daki seçilenler listesi gerçek oklar gösteriyor (vless-1 ← düğüm).

## 1.3.9 (2026-11-02)

**Neden güncellemeli:** Adaylar'dan bir yuvaya tek düğüm koymak artık hemen etkili oluyor.

- Düzeltildi: "Bunu vless-N'e koy" (Adaylar'da sağ tık) ve vless-1 ile vless-6 arasındaki düğmeler yalnızca yapılandırmaları yazıyordu. Artık tüneli yeniden başlatıyor, yuvayı kontrol ediyor ve düğüm çalıştığında pencereyi kapatıyorlar.

## 1.3.8 (2026-11-02)

**Neden güncellemeli:** dokunmatik yüzeyle kaydırma çalışıyor ve Adaylar'dan düğüm değiştirmek yalnızca çalışan düğümleri koyuyor.

- Düzeltildi: pencere içeriği için çok küçük olduğunda dokunmatik yüzey onu kaydıramıyordu.
- Düzeltildi: Adaylar'daki "6'sını da en iyi 6 ile değiştir" çalışmayan, test edilmemiş düğümler koyabiliyordu. Artık yalnızca test edilmiş, çalışan düğümleri kullanıyor ve çok azı geçtiyse önce test ediyor.
- Düzeltildi: "6'sını da en iyi 6 ile değiştir" artık tüneli yeniden başlatıyor, her yuvayı kontrol ediyor, başarısız olan düğümü bir kez daha değiştiriyor ve hepsi çalıştığında pencereyi kapatıyor.

## 1.3.7 (2026-10-31)

**Neden güncellemeli:** pencere yanıp sönmeden açılıyor.

- Düzeltildi: pencere ve iletişim kutuları açılırken iki kez yanıp sönüyordu. Artık bir kez, tamamen çizilmiş olarak görünüyorlar.

## 1.3.6 (2026-10-31)

**Neden güncellemeli:** daha derli toplu bir kurulum klasörü.

- Tepsi simgeleri artık kendi `tray-icons` klasöründe duruyor. Ana klasördeki eskiler otomatik olarak siliniyor.

## 1.3.5 (2026-10-30)

**Neden güncellemeli:** router bağlantısı ve kurucu için güvenlik düzeltmeleri, işlemler sırasını bekliyor ve arka plan izleyicisi daha az bellek kullanıyor.

- Güvenlik: router'ın SSH ana makine anahtarı artık gerçekten denetleniyor. Program Files gibi adında boşluk olan bir klasörde hiç kaydedilmiyordu, bu yüzden router'ın adresindeki farklı bir cihaz fark edilmiyordu.
- Güvenlik: başka bir bilgisayar veya router, router'ın düğümlerini değiştirdiğinde bu bilgisayar yalnızca herkese açık düğüm listesiyle aynı denetimleri geçen düğümleri izliyor ve router'ın yapılandırmasından başka hiçbir şey almıyor.
- Güvenlik: Windows programları tam yollarıyla başlatılıyor, bu yüzden İndirilenler klasöründeki aynı adlı bir dosya onların yerine çalışamıyor.
- Güvenlik: sorun raporları portsuz site adlarını, joker adları, kısa kimlikleri ve diğer kullanıcıların klasörlerini de gizliyor.
- Güvenlik: sürüm derlemesi sabitlenmiş araçlar ve action'lar kullanıyor.
- İşlemler artık sıraya giriyor. Bir kontrol sırasında Güncelle'ye veya başka bir şeye basın; kontrol bitince çalışır.
- Bir düğümün dışına tıklamak vurgusunu kaldırıyor.
- Arka plan izleyicisi hiç pencere kodu yüklemiyor ve boştayken belleğini Windows'a geri veriyor.
- "Ayarlarımı koru" ile kaldırmak artık programı siliyor ve sonraki bir kurulum normal başlıyor.
- Verileriniz silinerek ve router tüneli kapalıyken kaldırmak bu bilgisayarın anahtarını router'dan da siliyor.
- Düzeltildi: diğer işlem aynı dosyayı okurken kaydetme başarısız olabiliyordu, router'ın kendini onarması yeniden başlatmaya kadar kilitli kalabiliyordu, Başlat İngilizce olmayan Windows'ta önyükleme başlatmasını kapalı bırakabiliyordu ve tepsi simgesi önbelleği sınırsız büyüyebiliyordu.

## 1.3.4 (2026-10-30)

**Neden güncellemeli:** tepsi simgesi artık pencereyle uyuşuyor.

- Pencere açıkken tepsi simgesi pencereyle aynı düğüm halkasını ve durumu gösteriyor ve pencereyi kapattıktan sonra bu sonucu koruyor. Önceden son saatlik kontrolü göstermeye devam ediyordu.

## 1.3.3 (2026-10-30)

**Neden güncellemeli:** pencereyi yeniden boyutlandırmak akıcı ve pencere darken hiçbir şey kesilmiyor.

- Yeniden boyutlandırma artık takılmıyor. Sürüklemeyi durdurduğunuzda içerik yerine oturuyor.
- Dar bir pencerede kutucuk ipuçları alt satıra geçiyor, düğüm tabloları durumu okunur tutuyor ve 24 saatlik sayaçlar kendi satırlarına iniyor. Başlık düğmelerine yer gerektiğinde durum etiketi gizleniyor. En küçük pencere genişliği artık 1060.
- Güncelle düğmesinin çevresinde bir RGB yılanı dolaşıyor ve üzerinden bir parıltı geçiyor.
- Uygulamanın her yerinde daha koyu bir kırmızı. Bağlantılar ve hata durumları daha parlak renklerini koruyor, bu yüzden okunması kolay kalıyor.
- Güncelle düğmesi ipucunu yeniden gösteriyor.

## 1.3.2 (2026-10-29)

**Neden güncellemeli:** ana pencere artık daha küçük yapılabiliyor.

- Pencere 1000x560'a kadar küçülüyor. İçeriğinden kısa olduğunda kenar çubuğu ve ana alan, fare tekerleği veya kaydırma çubuğuyla ayrı ayrı kayıyor.

## 1.3.1 (2026-10-29)

**Neden güncellemeli:** kurulumun karşılama sayfası Reality Hop'un nerede işe yaradığını daha iyi açıklıyor.

- Karşılama sayfası VPN'leri engelleyen daha çok yer sayıyor: halka açık Wi-Fi ve Çin, Rusya veya İran gibi interneti filtreleyen ülkeler. Örnek ön sitesi cloudflare.com.
- Ayrıca bulunduğunuz ülkede VPN'e izin verilip verilmediğini kontrol etmenizi hatırlatıyor.

## 1.3.0 (2026-10-29)

**Neden güncellemeli:** router adımları yalnızca kendi router'ınızın ağında çalışıyor, güncellemeler neyin değiştiğini açık bir pencerede gösteriyor ve her düğme kendini açıklıyor.

- **Yalnızca sizin router'ınız.** Her router adımından önce (Gönder, Router'da test et, Şimdi kontrol et, arka plan onarımları) Reality Hop bu bilgisayarın kendi router'ının ağında olduğunu denetliyor: router'ın adresi, kurulumdaki donanım adresiyle yanıt vermeli. Evden uzaktayken router adımları zaman aşımını beklemeden hemen atlanıyor ve başka bir ağın router'ına hiçbir şey gönderilmiyor. PC tüneli çalışmaya devam ediyor.
- Ayarlar'da **Router'ı değiştir**: yeni veya sıfırlanmış bir router için. Eskisini unutuyor ve kurulumun router adımlarını açıyor.
- **Güncelleme penceresi.** Yeni bir sürüm, açılışta sizinkinden bu yana her sürümde neyin değiştiğini ve **Güncellemeyi kur** ile **Sonra** düğmelerini gösteren bir pencere açıyor. Güncelle düğmesi üstte kalıyor.
- **Üzerine gelince yardım.** Fareyi üzerinde tuttuğunuzda her düğme ne yaptığını gösteriyor.
- Adaylar'da **PC tünelini test et**: düğümleri yuvalara koyup yeniden başlattıktan sonra ana pencereye dönmeden PC tünelini test edin.
- Uygulamadaki menü yolları ok kullanıyor (Ayarlar → Multi-Hop).

## 1.2.0 (2026-10-28)

**Neden güncellemeli:** Reality Hop artık en yeni Python ve derleme araçlarıyla derleniyor ve her sürüm çıkmadan önce bunun için denetleniyor.

- Python 3.15 (önceden 3.14), en yeni PyInstaller ve Pillow ile en yeni GitHub Actions (Node.js 24) kullanılarak derlendi.
- Bir sürüm artık eski araçlarla çıkamıyor: derleme araçlarının denetimi sürüm iş akışında ilk olarak ve bir sürüm etiketi gönderilmeden önce çalışıyor ve araçlar güncellenene kadar sürümü durduruyor.

## 1.1.4 (2026-10-28)

**Neden güncellemeli:** sorun raporlarını okumak hem sizin için hem de issue'ya bakan kişi için daha kolay.

- **Sorun bildir** açık bölümlere ayrıldı: bir kurulum tablosu, ardından günlüklerde bulunan her sorun zaman sırasıyla, sonra izleyici, pencere ve tünel motoru günlükleri, en sonda da gizlenenlerin açıklaması.
- Tünel motoru günlüğü, neredeyse aynı birçok satır yerine yinelenen her hatayı bir kez, kaç kez ve ne zamandan beri olduğunu belirterek gösteriyor. Bağlantı kimlikleri ve yerel port numaraları yazılmıyor.
- Rapor penceresi çıkardığı kişisel veriler için "redacted" diyor.

## 1.1.3 (2026-10-28)

**Neden güncellemeli:** birkaç bilgisayar birbirinin üzerine yazmadan bir router'ı paylaşabiliyor ve 2080 numaralı portu engelleyen program hemen adıyla söyleniyor.

- **Birkaç bilgisayar, tek router.** Router artık çalışan düğüm kümesini ve cihaz listesini tutuyor. Başka bir bilgisayar gönderim yaptığında (veya router kendini onardığında) Şimdi kontrol et, Router'da test et, bir düzeltme ve her arka plan kontrolü, bu bilgisayarın eski kümesini üzerlerine göndermek yerine router'ın düğümlerini iki yapılandırmaya ve PC tüneline alıyor. Bir gönderim router'daki 6 düğümü değiştirir; hiçbir şey iki kez eklenmez. Cihaz listesi de paylaşılıyor: herhangi bir bilgisayarda bir kez ayarlayın.
- Router kutucuğu yalnızca bu bilgisayarda router'ın henüz çalıştırmadığı değişiklikler varken "Eski yapılandırma" diyor.
- **PC tüneli 2080 numaralı portta başka bir program tarafından engelleniyor.** Yeniden başlat artık bir dakika dönüp "did not come back" ile bitmiyor; portu hangi programın tuttuğunu ve ne yapılacağını hemen söylüyor. 1.0'dan önceki test derlemelerinin tüneli (`sb-core.exe`, önyüklemede kendi zamanlanmış göreviyle başlardı) artık kurulum tarafından aynı UAC isteminde kaldırılıyor.

## 1.1.2 (2026-10-28)

**Neden güncellemeli:** bulunduğunuz yerde GitHub engelliyken Reality Hop düğüm bulmayı sürdürüyor ve genel bakış daha rahat okunuyor.

- **GitHub engelliyken düğüm listesi.** Kaynaklar şu sırayla deneniyor: doğrudan GitHub, kendi tüneliniz üzerinden GitHub (çalışan tek bir düğüm yeter), jsDelivr aynaları, router (yalnızca router özellikleri açıkken), sonra diske kaydedilen son iyi kopya. DPI filtrelerinin yaptığı gibi yarıda takılan bir indirmeyi de kapsıyor.
- **sing-box ve uygulama güncellemeleri** de tünel üzerinden yeniden deneniyor. SHA-256 denetimi değişmedi.
- **Düzelt: çevrimiçi düğümleri test et**, çevrimiçi listeye ulaşılamadığında veya listede çalışan düğüm olmadığında hatayla durmak yerine daha önce çalışan düğümlere dönüyor.
- **Yalnızca PC:** başarısız bir düğüm listesi indirmesi artık router'a SSH ile ulaşmayı denemiyor (10 sn'ye kadar boşa gidiyordu).
- Her tarama 18 MB'lık düğüm listesinin yalnızca kullanılabilir satırlarını tutuyor (yaklaşık 4.5 MB).
- **Genel bakış:** router kutucuğundaki "Router'da test et'e bas" artık testi çalıştıran bir bağlantı; "Router'a gönder'e bas" gönderimi çalıştırıyor. Açıklama ve sayaçlar büyük harfle başlıyor (PIA koptu, Düğüm değişti, Tünel yeniden başladı; PIA kopmaları, Değişimler, Yeniden başlatmalar, Kurtarmalar), kutucuk ipuçları da öyle (Bu pencere açıkken saatlik kontroller bekler).

## 1.1.1 (2026-10-28)

**Neden güncellemeli:** daha açık düğüm düzeltme işlemleri, daha önce çalışan düğümlerden yeni bir düzeltme, okunabilir bir 24 saat açıklaması ve yeni lisans.

- **Lisans:** PolyForm Noncommercial 1.0.0 yerine artık CC BY-NC-ND 4.0. Reality Hop'u değiştirmeden ve kaynak göstererek paylaşabilirsiniz (Reality Hop: KillerKingSolo, sing-box: SagerNet, FastNodes: rtwo2); değiştirilmiş sürümlere ve ticari kullanıma izin verilmez. Bkz. [LICENSE](../../../LICENSE).
- **Bir düğümü düzeltmek ne yaptığını söylüyor.** Bir düğüme sağ tıklayın veya Düğümler bölümünü kullanın:
  - **Düzelt: çevrimiçi düğümleri test et**: çevrimiçi listedeki en hızlı düğümleri test eder ve en iyisini koyar.
  - **Düzelt: daha önce çalışan düğümler** (yeni): kasayı yeniden test eder ve en iyisini koyar. Çevrimiçi listeye ulaşılamadığında işe yarar.
  - **Düzelt: hızlı değişim, test yok**: en hızlı yanıt veren düğümü test etmeden ve yeniden başlatmadan yalnızca yapılandırmalara koyar.

  Bunlar "Seçileni değiştir · yalnızca yapılandırmalar / test edilmiş" seçeneğinin yerini alıyor.
- **Pencere boyutu:** pencere tüm kenar çubuğuna yetecek yükseklikte açılıyor, bu yüzden Ayarlar düğmesi artık kesilmiyor (ekrandan hiçbir zaman daha yüksek değil).
- **Son 24 saat:** Kurtarma artık mor, bu yüzden PIA koptu (kırmızı) gibi görünmüyor. Açıklama büyük harfle başlıyor.

## 1.1.0 (2026-10-28)

**Neden güncellemeli:** Reality Hop'un tuttuğu her şey artık yalnızca sizin açabildiğiniz tek bir klasörde, herkese açık düğüm listesindeki bozuk bir satır artık her taramayı durduramıyor ve birkaç çökme ile yanlış yönerge düzeltildi.

- **Her şey için tek klasör.** Ayarlar, yapılandırmalar, düğüm kasası, günlükler ve tünel motoru (`rh-core.exe`) artık `%LOCALAPPDATA%\RealityHop` içinde değil, `RealityHop.exe` ile birlikte kurulum klasöründe (varsayılan `C:\Program Files\RealityHop`). Kurulum **başka bir klasöre** kurabilir (Kur adımı → Değiştir...). Güncelledikten sonra pencere var olan bir kurulumu oraya bir kez taşımayı öneriyor (tek bir yönetici istemi; tünel birkaç saniye durur ve önyükleme başlatması taşınmayı izler).
- **Kurulum klasörü yalnızca sizin.** Onu yalnızca Windows kullanıcınız, SYSTEM ve yöneticiler açabilir, çünkü içinde router SSH anahtarı, düğüm anahtarları ve API sırrı var. Önceden bilgisayardaki her hesap Program Files'ı okuyabiliyordu.
- **Ad:** gördüğünüz her yerde boşlukla Reality Hop: pencere, tepsi, Başlat menüsü, Windows araması ve Uygulamalar ve özellikler. Başlat menüsü, masaüstü ve oturum açma kısayolları da buna göre yeniden adlandırılıyor. Görev Yöneticisi de adı gösteriyor. Dosya ve klasör adları `RealityHop` kalıyor (`RealityHop.exe`, kurulum klasörü, GitHub deposu).
- **Yalnızca router (yeni):** kurulumun router sorusunun üçüncü bir yanıtı var: **Yalnızca router**; Ayarlar'da da var. O zaman bu bilgisayarın bağlantısında hiçbir şey çalışmaz: router, işaretlediğiniz cihazları veya yeni **Ana ağdaki tüm cihazlar** anahtarıyla (kurulum ve Router → Cihazlar) bu bilgisayar dahil router'ın ana Wi-Fi ve LAN'ındaki her cihazı tünelden geçirir. Konuk ve IoT ağları olduğu gibi kalır. Bu modda düğüm testleri router'da çalışır, çünkü bu bilgisayarın kendi trafiği tünelden geçebilir; hiçbir şey tüneli atlamasın diye ana ağın IPv6'sı reddedilir.
- **Pencerede sing-box sürümü:** adın altında, örneğin `sing-box 1.13.2 · stable` veya `sing-box 1.15.0-alpha.13 · test build`.
- **Router güvenlik düzeltmesi:** router'daki sing-box yönlendirilen trafiği her adreste dinliyordu, bu yüzden ağınızdaki herhangi bir cihaz router'ın 7895 numaralı portuna bağlanıp sing-box'ın kendini aramasına yol açabiliyordu. Router'ın güvenlik duvarı kuralı artık o porta doğrudan gönderilen her paketi düşürüyor (yönlendirilen trafik gerçek portunu koruyor). Kurmak için güncelledikten sonra bir kez **Router'a gönder**'e basın.
- **Kenar çubuğu simgeleri:** Düğümler (küre), PC tüneli (bilgisayar), Router (router) ve Yardım (soru işareti) baklava, kare, üçgen ve nokta yerine Windows'un kendi simge yazı tipini kullanıyor.
- **Kaydırma çubukları:** sürgü, ortasındaki gri tutma çizgileri olmadan imlecin altında tamamen kırmızı oluyor.
- **Router → Cihazlar ve kurulum:** adres ayırma adımları yanlıştı. Doğrusu GL.iNet web paneli → **CLIENTS**, ardından cihazın yanındaki **Reserved IP** kaydırıcısı.
- **Düzeltildi:** düğüm listesindeki bozuk tek bir satır (99999 gibi bir port) her taramayı, değişimi ve kurtarmayı durduruyordu.
- **Düzeltildi:** Batı Avrupa harfleri dışında harf içeren bir düğüm konumu (Łódź gibi) bir değişimi yarıda, yapılandırmalar yazılmış ama dağıtılmamış halde durduruyordu.
- **Düzeltildi:** kullanımda 6'dan az düğüm varken bir adayı vless-5 veya vless-6'ya koymak başarısız oluyordu.
- **Düzeltildi:** Kurulumu yeniden çalıştır içindeki Yeniden kur (onar), programı kendi üzerine kopyalayarak kurulumu bozabiliyordu.
- **Düzeltildi:** Reality Hop zaten açıkken onu açmak ikinci bir pencere başlatıyordu; artık açık olanı öne getiriyor.
- **Düzeltildi:** kesme işareti içeren bir hesap veya klasör adı (O'Brien gibi) kurulumu, önyükleme başlatmasını ve kısayolları bozuyordu. Yönetici olarak çalışan kurulum adımında böyle bir ad komut olarak bile çalışabiliyordu.
- **Düzeltildi:** kullanıcı adındaki ASCII dışı bir karakter veya `%`, Router'a anahtar ekle'yi bozuyordu.
- **Daha güvenli düğüm listesi işleme:** bu bilgisayarı veya yerel ağı gösteren düğümler yok sayılıyor ve bilinmeyen TLS parmak izleri chrome'a dönüyor.
- **Daha güvenli ayarlar:** aralık dışındaki sayılar (0 dakikada bir kontrol gibi) sınırlanıyor; ayarlar, yapılandırmalar ve kasa atomik olarak yazılıyor, bu yüzden pencere ve izleyici hiçbir zaman yarım yazılmış bir dosyayı okumuyor.
- **Denetim API'si:** artık hiçbir web sayfası PC tünelinin yerel API'sini çağıramaz (sır her zaman gerekiyordu). Sonraki tünel yeniden başlatmasından itibaren geçerli.
- **Router cihazları:** yalnızca yerel ağdaki adresler kabul ediliyor (999.1.1.1 yok). Kaydet ve gönder, sessizce başarısız olmak yerine çalışan bir işlemi bekliyor.
- **Sorun bildir** artık sing-box günlüğündeki siteleri (host-N), saat dilimi farkını ve aabb.ccdd.eeff biçiminde yazılmış MAC adreslerini de değiştiriyor.
- README: bir **Star History** grafiği ve Cihazlar penceresi ile Ayarlar'ın ekran görüntüleri.

## 1.0.4 (2026-10-27)

**Neden güncellemeli:** tepsi simgesi artık gizlenmek yerine görev çubuğunda görünüyor ve kurulumu yeniden çalıştırmadan router tünelini hangi cihazların kullandığını değiştirebiliyorsunuz.

- **Tepsi simgesi görünür:** Windows 11 her yeni tepsi simgesini `^` okunun arkasına gizler ve 1.0.2'de Reality Hop'un Program Files'a taşınması yeni sayıldığından simge kaybolmuş gibi görünüyordu. Reality Hop artık ilk çalıştığında simgesini görev çubuğunda gösteriyor. Sonradan kendiniz gizlerseniz (Windows Ayarları → Kişiselleştirme → Görev çubuğu → Diğer sistem tepsisi simgeleri) seçiminiz korunur.

- **Router → Cihazlar** (yeni pencere): router'ın bildiği her cihaz, tüneldekiler işaretli olarak. Eklemek için işaretleyin, çıkarmak için işareti kaldırın veya bir adres yazın. **Kaydet ve gönder** listeyi router'a gönderir.
- Aynı pencere, router'ın esas aldığı adreste bir cihazın nasıl tutulacağını açıklıyor. Telefonda ağınız için değişen ("özel" veya "rastgele") Wi-Fi MAC adresini kapatın, sonra adresini GL.iNet panelinde ayırın (CLIENTS, cihazın yanındaki Reserved IP kaydırıcısı). Bir bağlantı paneli açar.
- README: trafiğin nasıl aktığını gösteren daha açık bir resim ve uygulamanın ekran görüntüleri.

## 1.0.3 (2026-10-27)

**Neden güncellemeli:** Reality Hop'u bulmak daha kolay ve artık düğümlerinin nereden geldiğini açıkça söylüyor.

- **Başlat menüsü ve Windows araması:** kurulumda (Kur adımı) ve Ayarlar'da varsayılan olarak açık bir seçenek. Windows tuşuna basıp Reality Hop yazın. İsteğe bağlı bir **masaüstü simgesi** de var. İkisi de program taşındığında veya güncellendiğinde onu izler ve Kaldır onları siler.
- **Düğümlerin nereden geldiği** artık Reality Hop'la karşılaştığınız her yerde bağlantılı: kurulumun karşılama sayfası, Ayarlar, README ve her sürüm sayfası. Reality Hop düğümlerini herkese açık [rtwo2/FastNodes](https://github.com/rtwo2/FastNodes) listesinden alır ve kullanmadan önce her birini kendisi test eder. Tünel motoru [SagerNet/sing-box](https://github.com/SagerNet/sing-box).
- **Ayarlar** bu değişiklik günlüğüne ("Yenilikler") ve proje sayfasına bağlantı veriyor.

## 1.0.2 (2026-10-27)

**Neden güncellemeli:** 1.0.0 veya 1.0.1'de **Güncelle**'ye basmak, yeniden başlatana kadar Reality Hop'u yarı bozuk bırakabiliyordu: pencere simgesi varsayılan Python tüyüne dönüyor, PC tüneli kutucuğu "Yeniden başlatma gerekli" diyor, **Tüneli yeniden başlat** (çalıştığı halde) tünelin geri gelmediğini bildiriyor ve Windows "Failed to remove temporary directory" gösteriyordu. Bu sürüm bunu düzeltiyor ve Reality Hop'u Program Files'a taşıyor.

- **Güncelleme düzeltmesi:** RealityHop.exe, başlarken kendini geçici bir klasöre açan tek dosyalık bir programdır. Eski sürüm yenisini başlattığında yenisi kendi klasörünü açmak yerine eskisinin geçici klasörünü devralıyor, eski sürüm kapanınca Windows bu klasörü altından siliyordu. Reality Hop'un kendi yaptığı her yeniden başlatma (güncellemeden sonra, tepsiden, Ayarlar'dan) artık yeni işleme temiz bir başlangıç veriyor.
- `%LOCALAPPDATA%\Programs\RealityHop` yerine **`C:\Program Files\RealityHop` içine kuruluyor**. Kurulum bir UAC istemi gösteriyor. Ayrıca Windows kullanıcınıza yalnızca o klasörde değiştirme hakkı veriyor, bu yüzden sonraki güncellemeler yine sessizce kuruluyor. Program hiçbir zaman yönetici olarak çalışmıyor.
- **1.0.0 veya 1.0.1'den geçiş:** bu güncellemeden sonra pencereyi ilk açtığınızda Reality Hop kendini Program Files'a taşımayı öneriyor (tek bir UAC istemi). Başlat menüsü girişini, oturum açma başlatmasını ve Uygulamalar listesini de güncelliyor ve eski klasörü siliyor. Ayarlarınız, düğümleriniz ve çalışan tünel korunuyor. 1.0.2 güncellemesi arka plan izleyicisinden geldiyse, düzeltilen sürümün temiz devralması için Reality Hop'u bir kez yeniden başlatın (tepsi → Çık, sonra Başlat menüsünden açın).
- **Sürüm sayfası:** `RealityHop.exe` dosyasının SHA-256 sağlama toplamı artık sürüm notlarında yazıyor. Ayrı `RealityHop.exe.sha256` indirmesinin yerini alıyor. GitHub da sağlama toplamını indirmenin yanında gösteriyor ve yerleşik güncelleyici bir şey kurmadan önce onu denetliyor, bu yüzden güncelleme tam olarak eskisi gibi çalışıyor.
- **Sürüm notları** artık bu değişiklik günlüğünden geliyor: commit listesi yerine neyin değiştiği ve neden önemli olduğu.

## 1.0.1 (2026-10-27)

**Neden güncellemeli:** VPN'iniz Reality Hop üzerinden bağlanmıyorduysa olası neden bu. Kurulum hangi VPN protokolünün kullanılacağını söylemiyordu.

- **VPN yönergeleri:** kurulum sihirbazı, README ve belgeler artık VPN'inizi **TCP üzerinden OpenVPN, port 443** olarak ayarlamanızı söylüyor. VPN, Reality Hop'a bir SOCKS5 proxy üzerinden ulaşır ve SOCKS5 proxy yalnızca TCP taşır, bu yüzden UDP ve WireGuard bağlantıları geçemez. Port 443 normal HTTPS portudur ve engellenme olasılığı en düşük olandır.
- **PIA'yı kontrol et** (kurulum sihirbazı, VPN adımı) artık dört PIA ayarının hepsini kontrol ediyor: protokol OpenVPN, aktarım TCP, uzak port 443 ve 127.0.0.1:2080 adresindeki SOCKS5 proxy. Yalnızca proxy'yi kontrol etmek yerine hangisinin yanlış olduğunu söylüyor.
- **OpenVPN yapılandırma dosyaları:** örnek artık gereken üç satırın hepsini gösteriyor: `proto tcp`, `remote <server> 443`, `socks-proxy 127.0.0.1 2080`.

## 1.0.0 (2026-10-27)

Herkese açık ilk sürüm.

**Kurulum**
- Tek dosya: `RealityHop.exe` dosyasını indirip çalıştırın; kurulum sihirbazı onu `%LOCALAPPDATA%\Programs\RealityHop` içine kurar (1.0.2'de Program Files'a taşındı). Tünelin önyüklemede başlamasını istiyorsanız çıkan tek bir UAC istemi dışında yönetici hakkı gerekmez.
- Sihirbaz sing-box'ı indirir (resmi sürümler, sağlama toplamı denetlenir), herkese açık [rtwo2/FastNodes](https://github.com/rtwo2/FastNodes) listesinden ilk 6 düğümü bulup test eder, tüneli başlatır ve VPN uygulamanızı nasıl ayarlayacağınızı gösterir.
- sing-box için **kararlı** (varsayılan) veya **test derlemeleri** (beta, alfa) seçin.

**Bağlı kalmak**
- Arka plan izleyicisi (tepsi simgesi) her düğümü 60 dakikada bir canlı tünel üzerinden kontrol eder. Ölü bir düğüm değiştirilmeden önce iki kez daha kontrol edilir, bu yüzden kaybolan tek bir test size çalışan bir düğüme mal olmaz.
- Her düğüm ölü olduğunda **Kurtarma**, kasadan, yani daha önce çalışan düğümlerin listesinden doldurur. Herkese açık düğüm listesi indirilemediğinde bile çalışır.
- PIA ile Reality Hop, PIA'nın kendi bağlantı durumunu izler ve PIA yeniden bağlanamadığında hemen onarır.
- Oturum açılışında tepsi simgesi gri beklemek yerine bilinen son durumu hemen gösterir, ardından tünel yanıt verir vermez kontrol eder.
- **Durdur / Başlat**, siz uzaktayken önyüklemede başlatma dahil her şeyi kapatır.

**Router (isteğe bağlı, GL.iNet)**
- Bir telefonu, konsolu veya TV'yi üzerine hiçbir şey kurmadan tünelden geçirin. Sihirbaz size adım adım yol gösterir: SSH anahtarı, router'da sing-box, cihaz seçimi. Router parolanız Windows'un kendi `ssh` programına yazılır; Reality Hop onu hiç görmez.
- Bilgisayarınız kapalıyken router kendini kasadan onarır.
- Router özelliklerini kapatın, router bölümü kaybolur.

**Güncellemeler**
- Reality Hop kendini GitHub Releases üzerinden günceller ve programı değiştirmeden önce sağlama toplamını denetler.
- sing-box, Reality Hop sürümlerinden ayrı olarak kanalınızda her gün kendini günceller.

**Görmek ve bildirmek**
- **Arka uç dosyalarını göster**, `PC`, `Router` ve `logs` klasörleri için düğmeler ekler: canlı yapılandırmalar, router betikleri ve üç günlük.
- **Sorun bildir**, günlüklerin adresleri, adları, anahtarları ve sırları işaretlerle değiştirilmiş, GitHub issue'ya eklenmeye hazır anonim bir kopyasını oluşturur. Hiçbir şey otomatik gönderilmez.

**Lisans:** PolyForm Noncommercial 1.0.0. Kullanmak, değiştirmek ve paylaşmak serbesttir; satış veya ticari kullanım için değildir.
