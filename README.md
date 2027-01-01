# Pırıl

[![CI](https://github.com/Ardaa24/PIRIL/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Ardaa24/PIRIL/actions/workflows/ci.yml)

**Türkçe** · [English](README.en.md)

Pırıl, Windows 10/11 için açık kaynak, hafif ve şeffaf bir performans aracıdır. Bilgisayarınızda neyin kaynak tükettiğini gösterir; başlangıç uygulamalarını, geçici dosyaları, hazır gelen uygulamaları ve servisleri **ne yapacağını önceden göstererek** ve **geri alınabilir şekilde** düzenlemenize yardım eder.

> **Durum:** Erken geliştirme aşamasında... 

## Gizlilik

Pırıl **hiçbir veriyi bilgisayarınızın dışına göndermez.** 

- Telemetri yok.
- Analitik ya da kullanım istatistiği yok.
- İnternet isteği yok: güncelleme kontrolü, reklam ya da uzaktan yapılandırma yok.

Bu bir söz olarak bırakılmıyor, kodla da güvence altına alınıyor: arayüzün içerik güvenlik politikası (CSP) dış adreslere bağlantıyı engeller ve uygulamanın izinleri (Tauri capabilities) en dar şekilde tanımlanır. Kod açık olduğu için bunu herkes doğrulayabilir.

## Güvenlik ilkeleri

Sisteminizi değiştiren her işlem (başlangıç öğesini kapatmak, uygulama kaldırmak, servisin başlangıç türünü değiştirmek) şu kurallara uyar:

1. **Önce kuru çalıştırma:** Önce sadece ne yapılacağı gösterilir, hiçbir şey değişmez.
2. **Onay ekranı:** Ne olacağını açıkça görüp onaylamadan işlem yapılmaz.
3. **Geri yükleme noktası:** Mümkün olduğunda işlemden önce Windows sistem geri yükleme noktası oluşturulur.
4. **Geri Al:** Yapılan her değişiklik yerel bir kayda (JSON) yazılır ve geri alınabilir.
5. **Dokunulmaz liste:** Kritik Windows servisleri ve sistem uygulamaları korunur, Pırıl bunlara dokunmaz.

## Performans hedefleri

| Ölçüt | Hedef | Ölçülen (v0.1.0) |
|---|---|---|
| Açılış (pencere görünene kadar) | < 1 sn | ilk soğuk açılış ~0,75 sn, sonraki açılışlar ~0,35 sn |
| Boşta RAM | mümkün olduğunca düşük | Pırıl süreci ~5 MB; WebView2 dahil toplam ~170 MB özel bellek |
| Boşta CPU | ~%0 | ~%0 (10 sn ölçümde %0,03) |
| Uygulama dosyası | küçük | 3,8 MB (kurulum paketi 3,3 MB) |
| İzleme ekranı açıkken | düşük | toplam CPU %0,2–1; Pırıl süreci ~12 MB |
| Pencere küçültülmüşken | ~%0 | Pırıl süreci 0 ms CPU (izleme tamamen durur) |

Ölçüm: Windows 11, 12 çekirdekli dizüstü, release derlemesi, 3 deneme. RAM'in büyük kısmı Windows'un ortak WebView2 bileşenine aittir (çoğu ekran kartı süreci).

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
- [ ] Sürüm derlemesi ve otomatik yayın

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
