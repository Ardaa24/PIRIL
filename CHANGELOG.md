# Değişiklik Günlüğü / Changelog

Bu dosya her sürümde neyin değiştiğini anlatır. Biçim [Keep a Changelog](https://keepachangelog.com/), sürüm numaraları [Semantic Versioning](https://semver.org/) kurallarını izler.

## [Yayımlanmadı]

### Eklenenler

- **Ölçüm:** bir değişiklikten önceki ve sonraki açılış süresini, RAM kullanımını, işlem ve başlangıç programı sayısını yan yana gösterme. Küçük farklar "belirgin değişiklik yok" diye gösterilir. Ölçümler yalnızca bu bilgisayarda saklanır.
- **Yalınlaştırma:** Başlat ve Ayarlar'daki önerileri, Microsoft'a veri gönderen bazı zamanlanmış görevleri ve kullanılmayan Windows özelliklerini (Work Folders, eski Media Player, internet yazdırma, varsa Recall) kapatma. Hepsi Geçmiş ekranından yeniden açılabilir; Recall'un silinen anlık görüntüleri geri gelmez.
- **OneDrive ve widget rehberi:** OneDrive'ı kaldırmadan önce yedeklenen klasörler ve yalnızca çevrimiçi dosyalar için uyarı. Pırıl OneDrive'ı kaldırmaz, Windows'un ilgili ayar sayfasını açar.

### English summary

Before/after measurement: compares boot time, RAM use, process count and startup item count around a change. Small differences are reported as no clear change, and measurements stay on this computer.

Debloating: turns off suggestions in Start and Settings, some scheduled tasks that send data to Microsoft, and unused Windows features (Work Folders, legacy Media Player, internet printing, and Recall where present). Everything can be turned back on from the history, but deleted Recall snapshots do not come back. A guide warns about backed-up folders and online-only files before you remove OneDrive yourself.

## [0.1.0] - Yayımlanmadı

İlk sürüm.

### Eklenenler

- **Genel bakış:** işlemci, bellek, disk ve en çok kaynak kullanan uygulamalar, canlı.
- **Başlangıç:** Windows açılırken kendiliğinden başlayan uygulamaları açma ve kapatma.
- **Temizlik:** 24 saatten eski geçici dosyaları, hata raporlarını ve çökme dökümlerini silme.
- **Uygulamalar:** hazır gelen uygulamaları yalnızca sizin kullanıcınız için kaldırma.
- **Servisler:** gereksiz servislerin açılışta kendiliğinden başlamasını önleme.
- **Geçmiş:** yapılan her değişikliğin kaydı, Geri Al ve Windows geri yükleme noktası.
- Kritik servisler ve sistem uygulamaları için dokunulmaz liste.
- Açık ve koyu tema.
- Telemetri yok; uygulama kendiliğinden internete bağlanmaz.

### English summary

First release: live system overview, startup apps, temporary file cleanup, preinstalled app removal, service startup types, and a change history with Undo and restore points. No telemetry, and the app makes no network requests of its own. The interface is in Turkish.
