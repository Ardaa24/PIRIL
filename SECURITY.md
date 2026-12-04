# Güvenlik Politikası / Security Policy

## Desteklenen sürümler / Supported versions

Pırıl henüz erken geliştirme aşamasında. Güvenlik düzeltmeleri yalnızca en son sürüme ve `main` dalına yapılır.

*Pırıl is in early development. Security fixes are applied only to the latest release and the `main` branch.*

## Güvenlik açığı bildirme / Reporting a vulnerability

Lütfen güvenlik açıklarını **herkese açık issue olarak bildirmeyin.**

Bunun yerine GitHub'ın gizli bildirim özelliğini kullanın: repodaki **Security** sekmesi → **Report a vulnerability**. Bildiriminiz yalnızca proje yöneticilerine görünür.

Bildiriminizde şunlar olursa çok yardımcı olur:

- Açığın kısa açıklaması ve olası etkisi
- Yeniden üretme adımları
- Etkilenen sürüm ve Windows sürümü

Bildirimi en geç 7 gün içinde yanıtlamayı hedefliyoruz. Düzeltme yayımlandıktan sonra, isterseniz katkınızı adınızla anarız.

*Please **do not report security issues in public issues.** Use GitHub's private reporting instead: the repository's **Security** tab → **Report a vulnerability**. We aim to respond within 7 days.*

## Kapsam / Scope

Pırıl sisteminizi değiştirebilen bir araç olduğu için özellikle şu konulardaki bildirimler önemlidir:

- Onay ekranı, kuru çalıştırma ya da dokunulmaz liste korumasının atlatılması
- Geri Al kaydının bozulması veya yanlış geri yükleme yapması
- Uygulamanın beklenmedik bir ağ isteği yapması
- Arayüzden Rust tarafına yetkisiz komut çalıştırılması (IPC / capability açıkları)

*Especially relevant: bypassing the confirmation screen, dry run or protected list; corrupted or incorrect undo logs; any unexpected network request; unauthorized command execution through IPC or capabilities.*
