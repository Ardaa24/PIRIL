# Pırıl

[![CI](https://github.com/Ardaa24/PIRIL/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Ardaa24/PIRIL/actions/workflows/ci.yml)

**Türkçe** · [English](README.en.md)

Pırıl, Windows 10/11 için açık kaynak, hafif ve şeffaf bir performans aracıdır. Bilgisayarınızda neyin kaynak tükettiğini gösterir; başlangıç uygulamalarını, geçici dosyaları, hazır gelen uygulamaları ve servisleri **ne yapacağını önceden göstererek** ve **geri alınabilir şekilde** düzenlemenize yardım eder.

> **Durum:** Erken geliştirme aşamasında. İlk sürüm (v0.1.0) hazırlanıyor.

![Genel bakış ekranı: işlemci, bellek ve disk kullanımı](docs/images/genel-bakis.png)

![Servisler ekranı, koyu tema: önerilen servisler ve ne değişeceği](docs/images/servisler.png)

## İndirme ve kurulum

1. [Releases](https://github.com/Ardaa24/PIRIL/releases) sayfasından en son `Piril_…_x64-setup.exe` dosyasını indirin.
2. Çalıştırın. Yönetici izni istemez, yalnızca sizin kullanıcınıza kurulur.

Kaldırmak için: Ayarlar > Uygulamalar > Yüklü uygulamalar > Piril. "Uygulama verilerini sil" kutusunu işaretlerseniz değişiklik kaydı ve Geri Al bilgileri de silinir.

**"Windows kişisel bilgisayarınızı korudu" uyarısı:** Kurulum dosyası dijital olarak imzalı değildir, çünkü imza sertifikası ücretlidir. Bu yüzden Windows SmartScreen uyarı gösterebilir. Dosyayı yalnızca yukarıdaki sayfadan indirin ve isterseniz önce özetini denetleyin; sonra **Ek bilgi > Yine de çalıştır** ile devam edin.

**Dosyayı denetleme:** PowerShell'de, dosyayı indirdiğiniz klasörde şu komutu çalıştırın. Çıkan değer, aynı sayfadaki `SHA256SUMS.txt` içindekiyle aynı olmalıdır (büyük/küçük harf fark etmez).

```powershell
Get-FileHash .\Piril_*_x64-setup.exe -Algorithm SHA256
```

**Windows 10:** Pırıl'ın arayüzü Microsoft WebView2 ile çizilir. Windows 11'de hazır gelir; bilgisayarınızda yoksa kurulum onu Microsoft'tan indirir ve o an internet gerekir.

Yeni sürümler kendiliğinden yüklenmez; Releases sayfasından indirip üzerine kurabilirsiniz. Değişiklikler [CHANGELOG.md](CHANGELOG.md) dosyasındadır.

## Gizlilik

Pırıl **hiçbir veriyi bilgisayarınızın dışına göndermez.** 

- Telemetri yok.
- Analitik ya da kullanım istatistiği yok.
- İnternet isteği yok: güncelleme kontrolü, reklam ya da uzaktan yapılandırma yok. (Tek istisna uygulamanın değil kurulumundur: eksikse WebView2'yi Microsoft'tan indirir.)

Bu bir söz olarak bırakılmıyor, kodla da güvence altına alınıyor: arayüzün içerik güvenlik politikası (CSP) dış adreslere bağlantıyı engeller ve uygulamanın izinleri (Tauri capabilities) en dar şekilde tanımlanır. Kod açık olduğu için bunu herkes doğrulayabilir.

## Güvenlik ilkeleri

Sisteminizi değiştiren her işlem (başlangıç öğesini kapatmak, uygulama kaldırmak, servisin başlangıç türünü değiştirmek, bir Windows özelliğini kapatmak) şu kurallara uyar:

1. **Önce kuru çalıştırma:** Önce sadece ne yapılacağı gösterilir, hiçbir şey değişmez.
2. **Onay ekranı:** Ne olacağını açıkça görüp onaylamadan işlem yapılmaz.
3. **Geri yükleme noktası:** Mümkün olduğunda işlemden önce Windows sistem geri yükleme noktası oluşturulur.
4. **Geri Al:** Yapılan her değişiklik yerel bir kayda (JSON) yazılır ve geri alınabilir.
5. **Dokunulmaz liste:** Kritik Windows servisleri ve sistem uygulamaları korunur, Pırıl bunlara dokunmaz.

## Performans hedefleri

| Ölçüt | Hedef | Ölçülen (v0.1.0) |
|---|---|---|
| Açılış (pencere görünene kadar) | < 1 sn | ilk soğuk açılış ~0,75 sn, sonraki açılışlar ~0,37 sn |
| Boşta CPU (pencere küçültülmüş) | ~%0 | Pırıl süreci %0; WebView2 dahil toplam ~%0,1 |
| İzleme ekranı açıkken CPU | düşük | toplam ~%0,6 (Pırıl süreci %0,07) |
| RAM | mümkün olduğunca düşük | Pırıl süreci ~12 MB; WebView2 dahil toplam ~190 MB özel bellek |
| Uygulama dosyası | küçük | ~3,7 MB (kurulum paketi ~3,3 MB) |

Ölçüm: Windows 11, 12 çekirdekli dizüstü, release derlemesi; açılış 10 denemenin ortancası, CPU 10 saniyelik ölçüm. Soğuk açılış Adım 3'te ölçüldü. RAM'in büyük kısmı Windows'un ortak WebView2 bileşenine aittir (çoğu ekran kartı süreci).

Sürüm derlemesi `opt-level = "s"` kullanır. `3` ile karşılaştırıldığında dosya yaklaşık %27 küçüldü (5,1 → 3,8 MB); 12'şer açılışta süre aynı kaldı (ortanca 353 ve 352 ms), Pırıl sürecinin CPU ve bellek kullanımında fark çıkmadı.

Sistem verileri sadece ilgili ekran açıkken, 2 saniyede bir toplanır. Pencere küçültülünce WebView2'ye görünmez olduğu bildirilir; izleme ve çizim durur.

## Yol haritası

- [x] Proje iskeleti (Tauri 2 + Rust + Vue 3)
- [x] Repo düzeni ve belgeler
- [x] Tasarım sistemi ve açılış ekranı
- [x] Sistem izleme paneli (CPU, RAM, disk, işlemler)
- [x] Başlangıç uygulamaları yöneticisi
- [x] Geçici dosya temizliği
- [x] Değişiklik kaydı, Geri Al ve geri yükleme noktası altyapısı
- [x] Hazır gelen uygulamaları kaldırma (koruma listesiyle)
- [x] Servis yöneticisi
- [x] Sürüm derlemesi ve otomatik yayın
- [x] Önce/sonra performans ölçümü ([#28](https://github.com/Ardaa24/PIRIL/issues/28))
- [x] Windows'u yalınlaştırma ([#29](https://github.com/Ardaa24/PIRIL/issues/29))
- [x] Arka plan ve RAM ([#30](https://github.com/Ardaa24/PIRIL/issues/30))
- [x] Performans ve oyun ayarları ([#31](https://github.com/Ardaa24/PIRIL/issues/31))
- [ ] Derin disk temizliği ([#32](https://github.com/Ardaa24/PIRIL/issues/32))

## Geliştirme

**Gereksinimler**

- [Rust](https://www.rust-lang.org/tools/install) (stable, `x86_64-pc-windows-msvc`)
- [Node.js](https://nodejs.org/) 20 veya üstü
- Visual Studio Build Tools, "Desktop development with C++" iş yüküyle
- WebView2 (Windows 11'de hazır gelir)

**Çalıştırma**

```bash
npm install
npm run tauri dev
```

**Sürüm derlemesi**

```bash
npm run tauri build
```

Kurulum paketi `src-tauri/target/release/bundle/nsis/` klasöründe oluşur. Sürüm numarası yalnızca `src-tauri/Cargo.toml` dosyasında tutulur.

Katkıda bulunmak isterseniz [CONTRIBUTING.md](CONTRIBUTING.md) dosyasına, bir güvenlik açığı bildirmek için [SECURITY.md](SECURITY.md) dosyasına bakın.

## Teknolojiler

[Tauri 2](https://tauri.app/) · [Rust](https://www.rust-lang.org/) · [Vue 3](https://vuejs.org/) · [Vite](https://vite.dev/) · TypeScript

## Lisans

[MIT](LICENSE)
