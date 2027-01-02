//! Hazır uygulamalar için iki liste:
//! - Dokunulmaz liste: Windows'un güvenliği ya da düzgün çalışması için gereken paketler.
//!   Listede kilitli görünür, Pırıl onları hiçbir koşulda kaldırmaz.
//! - Önerilen liste: Kaldırılması güvenli, yaygın hazır gelen uygulamalar. Arayüzde
//!   varsayılan seçili gelir; kullanıcı yine de tek tek değiştirebilir.
//!
//! Eşleştirme paket adına (`PackageId.Name`, örn. "Microsoft.BingNews") göre ve büyük/küçük
//! harf duyarsızdır. Görünen ad dile göre değiştiği için kullanılmaz.

use serde::Serialize;

/// Bir paketin korunma nedeni. Arayüz bunu kullanıcının dilinde açıklar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ProtectedReason {
    /// Microsoft Store ve App Installer: uygulamaları kurmak ve Geri Al için gerekir.
    Store,
    /// Windows Güvenliği ve oturum açma bileşenleri.
    Security,
    /// Başlat menüsü, görev çubuğu gibi kabuk bileşenleri.
    Shell,
    /// Diğer uygulamaların çalışmak için kullandığı ortak çalışma zamanları.
    Runtime,
    /// Fotoğraf ve video biçimlerini açan medya uzantıları.
    Media,
    /// Microsoft Edge: sistemin bazı parçaları ona bağlıdır.
    Browser,
}

/// Tam ad mı, ön ek mi? Ön ekler, sürüme ya da mimariye göre adı değişen ailelerde kullanılır
/// (örn. "Microsoft.VCLibs.140.00.UWPDesktop").
#[derive(Clone, Copy)]
enum Pattern {
    Exact(&'static str),
    Prefix(&'static str),
}

impl Pattern {
    fn matches(self, name: &str) -> bool {
        match self {
            Self::Exact(exact) => name.eq_ignore_ascii_case(exact),
            Self::Prefix(prefix) => name
                .get(..prefix.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(prefix)),
        }
    }
}

use Pattern::{Exact, Prefix};

const PROTECTED: &[(Pattern, ProtectedReason)] = &[
    (Exact("Microsoft.WindowsStore"), ProtectedReason::Store),
    (Exact("Microsoft.StorePurchaseApp"), ProtectedReason::Store),
    // winget de bunun içindedir.
    (
        Exact("Microsoft.DesktopAppInstaller"),
        ProtectedReason::Store,
    ),
    (Prefix("Microsoft.Winget."), ProtectedReason::Store),
    (Exact("Microsoft.SecHealthUI"), ProtectedReason::Security),
    (
        Exact("Microsoft.AAD.BrokerPlugin"),
        ProtectedReason::Security,
    ),
    (
        Exact("Microsoft.AccountsControl"),
        ProtectedReason::Security,
    ),
    (
        Exact("Microsoft.Windows.ShellExperienceHost"),
        ProtectedReason::Shell,
    ),
    (
        Exact("Microsoft.Windows.StartMenuExperienceHost"),
        ProtectedReason::Shell,
    ),
    (Prefix("MicrosoftWindows.Client."), ProtectedReason::Shell),
    (
        Prefix("Microsoft.LanguageExperiencePack"),
        ProtectedReason::Shell,
    ),
    // Windows 11 Başlat menüsünün yardımcı uygulaması.
    (
        Exact("Microsoft.StartExperiencesApp"),
        ProtectedReason::Shell,
    ),
    (
        Exact("Microsoft.WidgetsPlatformRuntime"),
        ProtectedReason::Runtime,
    ),
    (
        Exact("Microsoft.ApplicationCompatibilityEnhancements"),
        ProtectedReason::Runtime,
    ),
    (Prefix("Microsoft.VCLibs"), ProtectedReason::Runtime),
    (Prefix("Microsoft.NET."), ProtectedReason::Runtime),
    (Prefix("Microsoft.UI.Xaml"), ProtectedReason::Runtime),
    (
        Prefix("Microsoft.WindowsAppRuntime"),
        ProtectedReason::Runtime,
    ),
    (
        Prefix("MicrosoftCorporationII.WinAppRuntime"),
        ProtectedReason::Runtime,
    ),
    (
        Prefix("Microsoft.Services.Store.Engagement"),
        ProtectedReason::Runtime,
    ),
    (
        Exact("Microsoft.WebMediaExtensions"),
        ProtectedReason::Media,
    ),
    (
        Exact("Microsoft.HEIFImageExtension"),
        ProtectedReason::Media,
    ),
    (
        Exact("Microsoft.HEVCVideoExtension"),
        ProtectedReason::Media,
    ),
    (
        Exact("Microsoft.AVCEncoderVideoExtension"),
        ProtectedReason::Media,
    ),
    (Exact("Microsoft.AV1VideoExtension"), ProtectedReason::Media),
    (
        Exact("Microsoft.VP9VideoExtensions"),
        ProtectedReason::Media,
    ),
    (
        Exact("Microsoft.WebpImageExtension"),
        ProtectedReason::Media,
    ),
    (Exact("Microsoft.RawImageExtension"), ProtectedReason::Media),
    (
        Exact("Microsoft.MPEG2VideoExtension"),
        ProtectedReason::Media,
    ),
    (Prefix("Microsoft.MicrosoftEdge"), ProtectedReason::Browser),
];

const RECOMMENDED: &[Pattern] = &[
    // Microsoft'un tanıtım ve haber uygulamaları.
    Exact("Microsoft.BingNews"),
    Exact("Microsoft.BingWeather"),
    Exact("Microsoft.BingFinance"),
    Exact("Microsoft.BingSports"),
    Exact("Microsoft.Getstarted"),
    Exact("Microsoft.WindowsFeedbackHub"),
    Exact("Microsoft.MicrosoftOfficeHub"),
    Exact("Microsoft.MicrosoftSolitaireCollection"),
    Exact("Microsoft.People"),
    Exact("Microsoft.WindowsMaps"),
    Exact("Microsoft.ZuneVideo"),
    Exact("Microsoft.MixedReality.Portal"),
    Exact("Microsoft.Microsoft3DViewer"),
    Exact("Microsoft.SkypeApp"),
    Exact("Microsoft.PowerAutomateDesktop"),
    Exact("Microsoft.GetHelp"),
    // Microsoft'un desteğini sonlandırdığı Dev Home.
    Exact("Microsoft.Windows.DevHome"),
    // Microsoft'un belgelediği kaldırma yolu da bu paketi kaldırmaktır (#29).
    Exact("Microsoft.Copilot"),
    // Cortana.
    Exact("Microsoft.549981C3F5F10"),
    Exact("MicrosoftTeams"),
    Exact("Clipchamp.Clipchamp"),
    // Üçüncü taraf tanıtım uygulamaları ve oyunlar.
    Prefix("king.com."),
    Prefix("Disney."),
    Prefix("Facebook."),
    Prefix("BytedancePte.Ltd.TikTok"),
    Prefix("AmazonVideo.PrimeVideo"),
    Prefix("SpotifyAB.SpotifyMusic"),
    Prefix("4DF9E0F8.Netflix"),
    // Bilgisayar üreticisinin eklediği Dropbox tanıtımı.
    Exact("C27EB4BA.DropboxOEM"),
];

/// Paket dokunulmaz listedeyse nedenini döndürür.
pub fn protection(name: &str) -> Option<ProtectedReason> {
    PROTECTED
        .iter()
        .find(|(pattern, _)| pattern.matches(name))
        .map(|(_, reason)| *reason)
}

/// Paket önerilen listede mi? Dokunulmaz liste her zaman önce gelir.
pub fn is_recommended(name: &str) -> bool {
    protection(name).is_none() && RECOMMENDED.iter().any(|pattern| pattern.matches(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_and_runtimes_are_protected() {
        assert_eq!(
            protection("Microsoft.WindowsStore"),
            Some(ProtectedReason::Store)
        );
        assert_eq!(
            protection("microsoft.desktopappinstaller"),
            Some(ProtectedReason::Store)
        );
        assert_eq!(
            protection("Microsoft.VCLibs.140.00.UWPDesktop"),
            Some(ProtectedReason::Runtime)
        );
        assert_eq!(
            protection("Microsoft.UI.Xaml.2.8"),
            Some(ProtectedReason::Runtime)
        );
        assert_eq!(
            protection("Microsoft.SecHealthUI"),
            Some(ProtectedReason::Security)
        );
    }

    #[test]
    fn exact_patterns_do_not_match_longer_names() {
        // "Microsoft.WindowsStore" tam ad; benzer başlayan başka bir paket korunmaz.
        assert_eq!(protection("Microsoft.WindowsStoreDemo"), None);
        assert!(!is_recommended("Microsoft.BingNewsExtra"));
    }

    #[test]
    fn recommended_apps() {
        assert!(is_recommended("Microsoft.BingNews"));
        assert!(is_recommended("microsoft.getstarted"));
        assert!(is_recommended("king.com.CandyCrushSaga"));
        assert!(is_recommended("Clipchamp.Clipchamp"));
        assert!(is_recommended("Microsoft.Copilot"));
        assert!(!is_recommended("Microsoft.WindowsCalculator"));
        assert!(!is_recommended("Microsoft.WindowsStore"));
    }

    #[test]
    fn no_package_is_both_protected_and_recommended() {
        for pattern in RECOMMENDED {
            let name = match *pattern {
                Exact(name) | Prefix(name) => name,
            };
            assert_eq!(protection(name), None, "{name}");
        }
    }

    #[test]
    fn short_names_do_not_panic_on_prefix() {
        assert_eq!(protection("M"), None);
        assert_eq!(protection(""), None);
        // Çok baytlı karakterlerin ortasından kesmek panik yerine eşleşmeme olmalı.
        assert_eq!(protection("Mıcrosoft.VCLibs"), None);
    }
}
