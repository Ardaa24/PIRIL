//! Windows'un başlangıç uygulamalarını tuttuğu yerler ve her birinin "açık/kapalı"
//! bilgisinin saklandığı `StartupApproved` anahtarı.

use serde::{Deserialize, Serialize};
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN32_KEY: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
const APPROVED_ROOT: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";
const STARTUP_SUBFOLDER: &str = r"Microsoft\Windows\Start Menu\Programs\Startup";

/// Kayıt defterinin kök bölümü.
#[derive(Debug, Clone, Copy)]
pub enum Hive {
    /// HKCU: Sadece bu kullanıcı. Yönetici izni gerektirmez.
    CurrentUser,
    /// HKLM: Bilgisayardaki tüm kullanıcılar. Yazmak için yönetici izni gerekir.
    LocalMachine,
}

impl Hive {
    pub fn key(self) -> &'static Key {
        match self {
            Self::CurrentUser => CURRENT_USER,
            Self::LocalMachine => LOCAL_MACHINE,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::CurrentUser => "HKCU",
            Self::LocalMachine => "HKLM",
        }
    }
}

/// Başlangıç öğesinin nereden geldiği.
pub enum Source {
    /// Kayıt defterindeki bir `Run` anahtarı.
    Registry(&'static str),
    /// Bir Başlangıç klasörü; yolu bu ortam değişkeninin altındadır.
    Folder { base_env_var: &'static str },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StartupLocation {
    UserRegistry,
    MachineRegistry,
    MachineRegistry32,
    UserFolder,
    MachineFolder,
}

impl StartupLocation {
    pub const ALL: [Self; 5] = [
        Self::UserRegistry,
        Self::MachineRegistry,
        Self::MachineRegistry32,
        Self::UserFolder,
        Self::MachineFolder,
    ];

    /// Öğe kimliklerinde kullanılan kısa ad (örn. "userRegistry:OneDrive").
    pub fn id_prefix(self) -> &'static str {
        match self {
            Self::UserRegistry => "userRegistry",
            Self::MachineRegistry => "machineRegistry",
            Self::MachineRegistry32 => "machineRegistry32",
            Self::UserFolder => "userFolder",
            Self::MachineFolder => "machineFolder",
        }
    }

    pub fn hive(self) -> Hive {
        match self {
            Self::UserRegistry | Self::UserFolder => Hive::CurrentUser,
            Self::MachineRegistry | Self::MachineRegistry32 | Self::MachineFolder => {
                Hive::LocalMachine
            }
        }
    }

    pub fn source(self) -> Source {
        match self {
            Self::UserRegistry | Self::MachineRegistry => Source::Registry(RUN_KEY),
            Self::MachineRegistry32 => Source::Registry(RUN32_KEY),
            Self::UserFolder => Source::Folder {
                base_env_var: "APPDATA",
            },
            Self::MachineFolder => Source::Folder {
                base_env_var: "PROGRAMDATA",
            },
        }
    }

    /// Bu konumdaki öğelerin açık/kapalı bilgisinin tutulduğu anahtar (Görev Yöneticisi ile aynı).
    pub fn approved_subkey(self) -> String {
        let leaf = match self {
            Self::UserRegistry | Self::MachineRegistry => "Run",
            Self::MachineRegistry32 => "Run32",
            Self::UserFolder | Self::MachineFolder => "StartupFolder",
        };
        format!(r"{APPROVED_ROOT}\{leaf}")
    }

    /// Kullanıcıya gösterilecek tam kayıt defteri yolu (kuru çalıştırma ekranı için).
    pub fn approved_display_path(self) -> String {
        format!(r"{}\{}", self.hive().label(), self.approved_subkey())
    }
}

/// Başlangıç klasörünün ortam değişkeni altındaki göreli yolu.
pub fn startup_subfolder() -> &'static str {
    STARTUP_SUBFOLDER
}
