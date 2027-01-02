//! Yalınlaştırma için iki liste:
//! - Katalog: Pırıl'ın kapatabildiği öğeler. Yalnızca Microsoft'un belgelediği ayar, görev
//!   ve özellikler girer. Öneri ayarları ve görevler "Optimizing Windows configuration for
//!   VDI desktops", Recall "Manage Recall for Windows clients", Edge ilkeleri "Microsoft
//!   Edge Browser Policy Documentation" belgesinden gelir.
//! - Dokunulmaz liste: Kataloğa yanlışlıkla eklense bile Pırıl'ın kapatmayacağı görev
//!   klasörleri ve özellikler.

use super::model::Reversibility::{self, DataLost, Full};
use super::model::Target::{self, EdgePolicy, Feature, Suggestions, Task};

pub struct Entry {
    /// Kayıtta ve yönetici isteğinde kullanılan kalıcı kimlik; değiştirilmez.
    pub id: &'static str,
    pub target: Target,
    pub name: &'static str,
    pub purpose: &'static str,
    pub effect: &'static str,
    pub reversibility: Reversibility,
}

const CATALOG: &[Entry] = &[
    Entry {
        id: "settings-suggestions",
        target: Suggestions(&[
            "SubscribedContent-338393Enabled",
            "SubscribedContent-353694Enabled",
            "SubscribedContent-353696Enabled",
        ]),
        name: "Ayarlar'daki öneriler",
        purpose: "Ayarlar uygulamasında Microsoft'un önerdiği içerik ve uygulamaları gösterir.",
        effect: "Ayarlar'da önerilen içerik gösterilmez; ayarların kendisi etkilenmez.",
        reversibility: Full,
    },
    Entry {
        id: "start-suggestions",
        target: Suggestions(&[
            "SubscribedContent-338388Enabled",
            "SystemPaneSuggestionsEnabled",
        ]),
        name: "Başlat'taki uygulama önerileri",
        purpose: "Başlat menüsünde yüklü olmayan uygulamaları önerir.",
        effect: "Başlat'ta uygulama tanıtımı gösterilmez; sabitlediğin uygulamalar yerinde kalır.",
        reversibility: Full,
    },
    Entry {
        id: "windows-tips",
        target: Suggestions(&["SubscribedContent-338389Enabled"]),
        name: "Windows ipuçları",
        purpose: "Windows'u kullanırken ipucu ve öneri bildirimleri gösterir.",
        effect: "İpucu bildirimleri gelmez; diğer bildirimler etkilenmez.",
        reversibility: Full,
    },
    Entry {
        id: "edge-startup-boost",
        target: EdgePolicy("StartupBoostEnabled"),
        name: "Edge'in önceden yüklenmesi",
        purpose: "Edge'in işlemlerini Windows açılırken ve son pencere kapandıktan sonra arka planda hazır tutabilir; böylece Edge daha hızlı açılır.",
        effect: "Edge önceden yüklenmez, ilk açılışı biraz yavaşlayabilir. Edge'deki bu ayar kilitlenir.",
        reversibility: Full,
    },
    Entry {
        id: "edge-background-mode",
        target: EdgePolicy("BackgroundModeEnabled"),
        name: "Edge'in kapatıldıktan sonra çalışması",
        purpose: "Son Edge penceresi kapansa da uzantı ve web uygulamalarının çalışmayı sürdürmesine izin verebilir.",
        effect: "Edge kapalıyken uzantıları çalışmaz ve siteleri bildirim gönderemeyebilir. Edge'deki bu ayar kilitlenir.",
        reversibility: Full,
    },
    Entry {
        id: "ceip-consolidator",
        target: Task(r"\Microsoft\Windows\Customer Experience Improvement Program\Consolidator"),
        name: "Kullanım verisi gönderimi",
        purpose: "Müşteri Deneyimini Geliştirme Programı'na katıldıysan kullanım verilerini toplayıp Microsoft'a gönderir.",
        effect: "Görev arka planda çalışmaz; Windows'un çalışması etkilenmez.",
        reversibility: Full,
    },
    Entry {
        id: "autochk-proxy",
        target: Task(r"\Microsoft\Windows\Autochk\Proxy"),
        name: "Disk denetimi verisi gönderimi",
        purpose: "Aynı programa katıldıysan açılıştaki disk denetiminin verilerini Microsoft'a gönderir.",
        effect: "Veri gönderilmez; disk denetiminin kendisi çalışmaya devam eder.",
        reversibility: Full,
    },
    Entry {
        id: "disk-diagnostic-collector",
        target: Task(
            r"\Microsoft\Windows\DiskDiagnostic\Microsoft-Windows-DiskDiagnosticDataCollector",
        ),
        name: "Disk bilgisi gönderimi",
        purpose: "Aynı programa katıldıysan genel disk ve sistem bilgilerini Microsoft'a gönderir.",
        effect: "Veri gönderilmez; diskin çalışması etkilenmez.",
        reversibility: Full,
    },
    Entry {
        id: "error-report-queue",
        target: Task(r"\Microsoft\Windows\Windows Error Reporting\QueueReporting"),
        name: "Bekleyen hata raporlarının gönderimi",
        purpose: "Çöken programlar için sırada bekleyen hata raporlarını Microsoft'a gönderir.",
        effect: "Bekleyen raporlar bu görevle gönderilmez. Sık çöken bir programın çözümünü arıyorsan açık bırak.",
        reversibility: Full,
    },
    Entry {
        id: "recall",
        target: Feature("Recall"),
        name: "Recall",
        purpose: "Ekranın düzenli anlık görüntülerini bu bilgisayarda saklar ve içlerinde arama yaptırır.",
        effect: "Recall kapanır ve kayıtlı anlık görüntüler silinebilir; silinenler Geri Al ile geri gelmez.",
        reversibility: DataLost,
    },
    Entry {
        id: "work-folders",
        target: Feature("WorkFolders-Client"),
        name: "Work Folders istemcisi",
        purpose: "Dosyaları bir iş yerinin Work Folders sunucusuyla eşitler.",
        effect: "Work Folders eşitlemesi durur. İş yerin bu özelliği kullanmıyorsa fark edilmez.",
        reversibility: Full,
    },
    Entry {
        id: "legacy-media-player",
        target: Feature("WindowsMediaPlayer"),
        name: "Eski Windows Media Player",
        purpose: "Yeni Medya Oynatıcı'dan önceki oynatıcıdır.",
        effect: "Eski oynatıcı açılmaz; onu kullanan eski programlar video ya da ses oynatamayabilir.",
        reversibility: Full,
    },
    Entry {
        id: "internet-printing",
        target: Feature("Printing-Foundation-InternetPrinting-Client"),
        name: "İnternet yazdırma istemcisi",
        purpose: "İnternet ya da ağ üzerindeki yazıcılara web adresiyle (IPP) bağlanır.",
        effect: "Web adresiyle eklenmiş yazıcılar çalışmayabilir. Böyle bir yazıcın varsa açık bırak.",
        reversibility: Full,
    },
];

/// Bu klasörlerdeki görevler güvenlik, güncelleme ya da bakım içindir.
const PROTECTED_TASK_FOLDERS: &[&str] = &[
    r"\Microsoft\Windows\Windows Defender\",
    r"\Microsoft\Windows\ExploitGuard\",
    r"\Microsoft\Windows\Windows Firewall\",
    r"\Microsoft\Windows\WindowsUpdate\",
    r"\Microsoft\Windows\UpdateOrchestrator\",
    r"\Microsoft\Windows\WaaSMedic\",
    r"\Microsoft\Windows\InstallService\",
    r"\Microsoft\Windows\Servicing\",
    r"\Microsoft\Windows\SystemRestore\",
    r"\Microsoft\Windows\Registry\",
    r"\Microsoft\Windows\Defrag\",
];

/// Başka programların ya da Windows'un kendisinin dayandığı özellikler.
const PROTECTED_FEATURES: &[&str] = &[
    "Windows-Defender-Default-Definitions",
    "Windows-Defender-ApplicationGuard",
    "SearchEngine-Client-Package",
    "Printing-Foundation-Features",
    "Printing-PrintToPDFServices-Features",
    "MediaPlayback",
    "NetFx3",
    "NetFx4-AdvSrvs",
    // WSL, Docker ve sanal makineler.
    "VirtualMachinePlatform",
    "HypervisorPlatform",
    "Microsoft-Windows-Subsystem-Linux",
    "Microsoft-Hyper-V-All",
];

/// Dokunulmaz listeye takılmayan katalog öğeleri.
pub fn entries() -> impl Iterator<Item = &'static Entry> {
    CATALOG.iter().filter(|entry| !is_protected(entry.target))
}

/// Kimliği verilen öğe; dokunulmaz listeye takılan bulunmaz.
pub fn find(id: &str) -> Option<&'static Entry> {
    entries().find(|entry| entry.id == id)
}

pub fn is_protected(target: Target) -> bool {
    match target {
        Suggestions(_) | EdgePolicy(_) => false,
        Task(path) => PROTECTED_TASK_FOLDERS.iter().any(|folder| {
            path.get(..folder.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(folder))
        }),
        Feature(name) => PROTECTED_FEATURES
            .iter()
            .any(|protected| protected.eq_ignore_ascii_case(name)),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn security_and_update_targets_are_protected() {
        assert!(is_protected(Task(
            r"\microsoft\windows\windows defender\Windows Defender Scheduled Scan"
        )));
        assert!(is_protected(Task(
            r"\Microsoft\Windows\UpdateOrchestrator\Schedule Scan"
        )));
        assert!(is_protected(Feature("virtualmachineplatform")));
        assert!(!is_protected(Task(r"\Microsoft\Windows\Autochk\Proxy")));
        assert!(!is_protected(Feature("WorkFolders-Client")));
    }

    #[test]
    fn nothing_in_the_catalog_is_protected() {
        assert_eq!(entries().count(), CATALOG.len());
    }

    #[test]
    fn ids_are_unique_and_safe_on_a_command_line() {
        let ids: HashSet<&str> = CATALOG.iter().map(|entry| entry.id).collect();
        assert_eq!(ids.len(), CATALOG.len());
        for id in ids {
            assert!(
                id.bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte == b'-'),
                "{id}"
            );
        }
    }

    #[test]
    fn targets_are_not_listed_twice() {
        let mut seen = HashSet::new();
        for entry in CATALOG {
            let names: &[&str] = match &entry.target {
                Suggestions(values) => values,
                Task(name) | Feature(name) | EdgePolicy(name) => std::slice::from_ref(name),
            };
            assert!(!names.is_empty(), "{}", entry.id);
            for name in names {
                assert!(seen.insert(name.to_ascii_lowercase()), "{name}");
            }
        }
    }

    #[test]
    fn only_recall_loses_data() {
        let lossy: Vec<&str> = CATALOG
            .iter()
            .filter(|entry| entry.reversibility == DataLost)
            .map(|entry| entry.id)
            .collect();
        assert_eq!(lossy, ["recall"]);
    }
}
