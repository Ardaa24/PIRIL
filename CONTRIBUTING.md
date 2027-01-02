# Katkı Rehberi

Pırıl'a katkıda bulunmak istediğiniz için teşekkürler! Bu rehber süreci kısaca anlatır.

> *English summary: Issues and pull requests in English are welcome too. Please open an issue before larger changes, keep commits small, and follow the principles below. Never add telemetry or network requests.*

## Başlamadan önce

- Küçük düzeltmeler (yazım hatası, açık bir hata) için doğrudan pull request açabilirsiniz.
- Daha büyük değişiklikler için önce bir **issue** açın ve yaklaşımı konuşalım. Böylece emeğiniz boşa gitmez.
- Güvenlik açıklarını issue olarak **açmayın**; [SECURITY.md](SECURITY.md) dosyasındaki adımları izleyin.

## Geliştirme ortamı

Gereksinimler ve çalıştırma komutları için [README](README.md#geliştirme) dosyasına bakın. Kısaca:

```bash
npm install
npm run tauri dev
```

Göndermeden önce kodun derlendiğinden ve kontrollerden geçtiğinden emin olun:

```bash
npm run build                                   # TypeScript kontrolü + arayüz derlemesi
cargo fmt --manifest-path src-tauri/Cargo.toml   # Rust biçimlendirme
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml   # Rust testleri
```

Aynı denetimler her pull request'te otomatik olarak da çalışır (CI).

## Değişmez kurallar

Bu kurallara uymayan katkılar kabul edilemez:

1. **Veri dışarı gitmez.** Telemetri, analitik, reklam ya da herhangi bir internet isteği eklenmez.
2. **Sistemi değiştiren her işlem** kuru çalıştırma, onay ekranı ve Geri Al kaydı ile birlikte gelir.
3. **Dokunulmaz liste** küçültülmez. Bir öğeyi listeden çıkarmak için güçlü bir gerekçe ve tartışma gerekir.
4. **İzinler en dar tutulur.** Yeni bir Tauri izni (capability) eklerken pull request açıklamasında nedenini yazın.
5. **Kişisel bilgi ya da gizli anahtar** (token, kişisel dosya yolu vb.) repoya girmez.

## Kod ilkeleri

- **Clean Code, SOLID, DRY:** Küçük ve tek işi olan fonksiyonlar, anlamlı isimler, tekrar yerine paylaşılan yardımcılar.
- **Performans projenin kimliğidir:** Ağır işler Rust tarafında ve arka planda yapılır; arayüz donmaz. Gereksiz bağımlılık eklemeyin.
- **Arayüz:** Ağır UI kütüphaneleri kullanılmaz; bileşenler proje içinde yazılır ve tasarım sistemindeki CSS değişkenlerini kullanır.
- **Rust:** `cargo fmt` ile biçimlendirilir, `cargo clippy` uyarısı bırakılmaz. Hatalar `unwrap()` ile yutulmaz, `Result` ile ele alınır.

## Commit mesajları

- Türkçe, kısa, tek satır ve geçmiş zaman: `Başlangıç uygulamaları listesi eklendi`
- İlgili issue numarasını ekleyin: `Geçici dosya taraması eklendi (#6)`
- Her commit tek bir anlamlı değişiklik içersin.

## Pull request süreci

1. Repoyu fork'layın ve `main` dalından yeni bir dal açın (`ozellik/servis-listesi`, `duzeltme/tema-gecisi` gibi).
2. Değişikliğinizi yapın, yukarıdaki kontrolleri çalıştırın.
3. Pull request açın ve şablondaki maddeleri doldurun.
4. Arayüzü değiştiren katkılarda açık ve koyu tema ekran görüntüsü ekleyin.

Katkılarınız [MIT lisansı](LICENSE) altında yayımlanır.
