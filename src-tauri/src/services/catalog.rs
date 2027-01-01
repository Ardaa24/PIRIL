//! Servisler için iki liste:
//! - Dokunulmaz liste: Windows'un açılması, güvenliği, güncellenmesi ya da ağa bağlanması
//!   için gereken servisler. Kilitli görünür; Pırıl onları hiçbir koşulda değiştirmez.
//! - Katalog: Pırıl'ın başlangıç türünü değiştirmeyi önerdiği servisler; her birinde
//!   önerilen tür ve kullanıcıya gösterilen açıklama vardır. Önerilen tür genelde
//!   "El ile"dir: Windows gerektiğinde servisi yine başlatabilir.
//!
//! Eşleştirme kısa ada (örn. "DiagTrack") göre ve büyük/küçük harf duyarsızdır. Görünen ad
//! dile göre değiştiği için kullanılmaz.

use serde::Serialize;

use super::model::{CatalogInfo, StartType};

/// Bir servisin korunma nedeni. Arayüz bunu kullanıcının dilinde açıklar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ProtectedReason {
    /// Windows'un açılması ve çalışması için temel servisler.
    Core,
    /// Güvenlik duvarı, Defender, oturum açma, şifreleme.
    Security,
    /// Windows Update ve güncelleme altyapısı.
    Update,
    /// Ağ bağlantısı.
    Network,
    /// Ses, güç, aygıtlar.
    Hardware,
    /// Program ve Store uygulaması kurma altyapısı.
    Installer,
    /// Kullanıcı başına servis: Windows her oturum için kopyasını kendisi yönetir.
    PerUser,
    /// Donanım üreticisinin (ses kartı, ekran kartı, dokunmatik yüzey) sürücüsüne eşlik
    /// eden servis; açılışta başlamazsa aygıt eksik çalışabilir.
    DeviceSupport,
}

/// Aygıt sürücüsü üreten şirketler (sürüm bilgisindeki şirket adında aranır, küçük harf).
/// Yanlış eşleşme yalnızca bir servisi korumaya alır; yani hata güvenli tarafa düşer.
const DEVICE_VENDORS: &[&str] = &[
    "intel",
    "nvidia",
    "advanced micro devices",
    "amd",
    "realtek",
    "elan",
    "synaptics",
    "dts",
    "dolby",
    "waves",
    "conexant",
    "qualcomm",
    "mediatek",
    "broadcom",
    "cirrus logic",
    "alps",
    "goodix",
    "a-volute",
    "nahimic",
    "fortemedia",
    "tobii",
];

/// Şirket bir aygıt sürücüsü üreticisi mi?
pub fn is_device_vendor(company: &str) -> bool {
    let company = company.to_lowercase();
    DEVICE_VENDORS.iter().any(|vendor| company.contains(vendor))
}

use ProtectedReason::{Core, Hardware, Installer, Network, Security, Update};

const PROTECTED: &[(&str, ProtectedReason)] = &[
    ("RpcSs", Core),
    ("RpcEptMapper", Core),
    ("DcomLaunch", Core),
    ("Winmgmt", Core),
    ("EventLog", Core),
    ("EventSystem", Core),
    ("LSM", Core),
    ("PlugPlay", Core),
    ("BrokerInfrastructure", Core),
    ("CoreMessagingRegistrar", Core),
    ("SystemEventsBroker", Core),
    ("TimeBrokerSvc", Core),
    ("StateRepository", Core),
    ("Schedule", Core),
    ("ProfSvc", Core),
    ("UserManager", Core),
    ("gpsvc", Core),
    ("SENS", Core),
    ("FontCache", Core),
    ("Themes", Core),
    ("camsvc", Core),
    ("TokenBroker", Core),
    ("DispBrokerDesktopSvc", Core),
    ("StorSvc", Core),
    ("mpssvc", Security),
    ("BFE", Security),
    ("WinDefend", Security),
    ("WdNisSvc", Security),
    ("Sense", Security),
    ("SecurityHealthService", Security),
    ("wscsvc", Security),
    ("SgrmBroker", Security),
    ("webthreatdefsvc", Security),
    ("SamSs", Security),
    ("KeyIso", Security),
    ("VaultSvc", Security),
    ("CryptSvc", Security),
    ("EFS", Security),
    ("NgcSvc", Security),
    ("NgcCtnrSvc", Security),
    ("WbioSrvc", Security),
    // Yönetici onayı (UAC) bu servisle çalışır; Pırıl'ın kendisi de ona muhtaçtır.
    ("Appinfo", Security),
    ("wuauserv", Update),
    ("UsoSvc", Update),
    ("WaaSMedicSvc", Update),
    ("BITS", Update),
    ("DoSvc", Update),
    ("TrustedInstaller", Update),
    ("Dhcp", Network),
    ("Dnscache", Network),
    ("nsi", Network),
    ("NlaSvc", Network),
    ("netprofm", Network),
    ("Wcmsvc", Network),
    ("WlanSvc", Network),
    ("LanmanWorkstation", Network),
    ("WinHttpAutoProxySvc", Network),
    ("Audiosrv", Hardware),
    ("AudioEndpointBuilder", Hardware),
    ("Power", Hardware),
    ("DeviceInstall", Hardware),
    ("DsmSvc", Hardware),
    ("ShellHWDetection", Hardware),
    ("msiserver", Installer),
    ("AppXSvc", Installer),
    ("ClipSVC", Installer),
    ("AppReadiness", Installer),
    ("InstallService", Installer),
    ("sppsvc", Installer),
    ("wlidsvc", Installer),
];

struct Entry {
    name: &'static str,
    recommended: StartType,
    purpose: &'static str,
    effect: &'static str,
}

const ON_DEMAND: &str =
    "El ile olunca açılışta başlamaz; bir uygulama gerektiğinde Windows onu yine başlatır.";

const CATALOG: &[Entry] = &[
    Entry {
        name: "DiagTrack",
        recommended: StartType::Manual,
        purpose: "Kullanım ve tanılama verilerini toplayıp Microsoft'a gönderir (telemetri).",
        effect: "Açılışta başlamaz, arka planda daha az veri gönderilir. Windows'un çalışması etkilenmez.",
    },
    Entry {
        name: "dmwappushservice",
        recommended: StartType::Manual,
        purpose: "Kurumsal cihaz yönetimi iletilerini taşır; telemetriye de yardım eder.",
        effect: ON_DEMAND,
    },
    Entry {
        name: "MapsBroker",
        recommended: StartType::Manual,
        purpose: "Çevrimdışı kullanım için indirilen haritaları günceller.",
        effect: "Haritalar uygulaması açılınca gerekirse başlar.",
    },
    Entry {
        name: "Fax",
        recommended: StartType::Manual,
        purpose: "Bilgisayardan faks gönderip almayı sağlar.",
        effect: ON_DEMAND,
    },
    Entry {
        name: "RetailDemo",
        recommended: StartType::Manual,
        purpose: "Mağazalardaki vitrin bilgisayarları için tanıtım modu.",
        effect: "Ev ve iş kullanımında bir etkisi yoktur.",
    },
    Entry {
        name: "XblAuthManager",
        recommended: StartType::Manual,
        purpose: "Xbox hesabıyla oturum açmayı yönetir.",
        effect: "Xbox uygulaması ya da oyunlar istediğinde Windows başlatır.",
    },
    Entry {
        name: "XblGameSave",
        recommended: StartType::Manual,
        purpose: "Xbox oyun kayıtlarını bulutla eşitler.",
        effect: "Oyun kaydı eşitlemesi gerektiğinde Windows başlatır.",
    },
    Entry {
        name: "XboxNetApiSvc",
        recommended: StartType::Manual,
        purpose: "Xbox Live çok oyunculu ağ bağlantısına yardım eder.",
        effect: "Oyunlar istediğinde Windows başlatır.",
    },
    Entry {
        name: "XboxGipSvc",
        recommended: StartType::Manual,
        purpose: "Xbox aksesuarlarını (kol, kulaklık) yönetir ve günceller.",
        effect: "Bir Xbox aksesuarı takıldığında Windows başlatır.",
    },
    Entry {
        name: "lfsvc",
        recommended: StartType::Manual,
        purpose: "Konum isteyen uygulamalar için bilgisayarın konumunu izler.",
        effect: "Konum kullanan bir uygulama açılınca Windows başlatır.",
    },
    Entry {
        name: "PhoneSvc",
        recommended: StartType::Manual,
        purpose: "Telefon ve internet üzerinden arama durumunu yönetir.",
        effect: ON_DEMAND,
    },
    Entry {
        name: "WMPNetworkSvc",
        recommended: StartType::Manual,
        purpose: "Windows Media Player kitaplığını ağdaki diğer cihazlarla paylaşır.",
        effect: ON_DEMAND,
    },
    Entry {
        name: "wisvc",
        recommended: StartType::Manual,
        purpose: "Windows Insider (önizleme sürümleri) programını yönetir.",
        effect: "Insider programında değilsen fark edilmez.",
    },
    Entry {
        name: "WerSvc",
        recommended: StartType::Manual,
        purpose: "Çöken programların hata raporlarını hazırlayıp Microsoft'a gönderir.",
        effect: ON_DEMAND,
    },
    Entry {
        name: "TrkWks",
        recommended: StartType::Manual,
        purpose: "Ağdaki NTFS dosyalarına verilen kısayolların bağlantısını izler.",
        effect: "Taşınan dosyaların kısayolları otomatik onarılmayabilir; ev kullanımında nadiren fark edilir.",
    },
    Entry {
        name: "SEMgrSvc",
        recommended: StartType::Manual,
        purpose: "NFC ile ödeme ve güvenli öğeleri yönetir.",
        effect: ON_DEMAND,
    },
    Entry {
        name: "icssvc",
        recommended: StartType::Manual,
        purpose: "Bilgisayarın internetini mobil etkin nokta olarak paylaşır.",
        effect: "Mobil etkin nokta açıldığında Windows başlatır.",
    },
    Entry {
        name: "RemoteRegistry",
        recommended: StartType::Disabled,
        purpose: "Ağdaki başka bilgisayarların bu bilgisayarın kayıt defterini okuyup değiştirmesine izin verir.",
        effect: "Devre dışı olunca uzaktan kayıt defteri erişimi kapanır; Windows'un varsayılanı da budur.",
    },
];

/// Servis dokunulmaz listedeyse nedenini döndürür.
pub fn protection(name: &str) -> Option<ProtectedReason> {
    PROTECTED
        .iter()
        .find(|(protected, _)| protected.eq_ignore_ascii_case(name))
        .map(|(_, reason)| *reason)
}

/// Servis katalogdaysa önerisini döndürür. Dokunulmaz liste her zaman önce gelir.
pub fn entry(name: &str) -> Option<CatalogInfo> {
    if protection(name).is_some() {
        return None;
    }
    CATALOG
        .iter()
        .find(|entry| entry.name.eq_ignore_ascii_case(name))
        .map(|entry| CatalogInfo {
            recommended: entry.recommended,
            purpose: entry.purpose,
            effect: entry.effect,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_services_are_protected() {
        assert_eq!(protection("RpcSs"), Some(Core));
        assert_eq!(protection("rpcss"), Some(Core));
        assert_eq!(protection("WinDefend"), Some(Security));
        assert_eq!(protection("wuauserv"), Some(Update));
        assert_eq!(protection("Appinfo"), Some(Security));
        assert_eq!(protection("RpcSsX"), None);
    }

    #[test]
    fn device_vendors() {
        assert!(is_device_vendor("Realtek Semiconductor Corp."));
        assert!(is_device_vendor("NVIDIA Corporation"));
        assert!(is_device_vendor("Intel Corporation"));
        assert!(is_device_vendor("ELAN Microelectronic Corp."));
        assert!(!is_device_vendor("HP Inc."));
        assert!(!is_device_vendor("TeamViewer Germany GmbH"));
    }

    #[test]
    fn catalog_entries() {
        let telemetry = entry("diagtrack").unwrap();
        assert_eq!(telemetry.recommended, StartType::Manual);
        assert_eq!(
            entry("RemoteRegistry").unwrap().recommended,
            StartType::Disabled
        );
        assert!(entry("Spooler").is_none());
    }

    #[test]
    fn no_service_is_both_protected_and_in_catalog() {
        for item in CATALOG {
            assert_eq!(protection(item.name), None, "{}", item.name);
        }
    }

    #[test]
    fn catalog_only_recommends_weaker_types() {
        // Katalog bir servisi otomatik başlamaya zorlamamalı.
        for item in CATALOG {
            assert!(item.recommended.strength() < 2, "{}", item.name);
        }
    }

    #[test]
    fn lists_have_no_duplicates() {
        let mut names: Vec<String> = PROTECTED
            .iter()
            .map(|(name, _)| name.to_ascii_lowercase())
            .chain(CATALOG.iter().map(|item| item.name.to_ascii_lowercase()))
            .collect();
        let total = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), total);
    }
}
