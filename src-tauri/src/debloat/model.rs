use serde::{Deserialize, Serialize};

/// Ekrandaki gruplar; her grubun Windows'ta okunma ve değiştirilme yolu farklıdır.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DebloatGroup {
    /// Başlat ve Ayarlar'daki öneriler: bu kullanıcının kayıt defteri değerleri.
    Suggestions,
    /// Edge'in arka planda çalışmasına izin veren ilkeler.
    Background,
    /// Zamanlanmış görevler.
    Tasks,
    /// İsteğe bağlı Windows özellikleri.
    Features,
}

impl DebloatGroup {
    /// Öneriler bu kullanıcının kendi ayarıdır; diğerleri tüm bilgisayarı etkiler.
    pub fn requires_admin(self) -> bool {
        self != Self::Suggestions
    }
}

/// Öğenin Windows'ta tam olarak neye karşılık geldiği.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// `ContentDeliveryManager` anahtarındaki DWORD değerleri; hepsi 0 ise öğe kapalıdır.
    Suggestions(&'static [&'static str]),
    /// Edge ilkesinin adı; değeri 0 ise izin kapalıdır.
    EdgePolicy(&'static str),
    /// Görevin Görev Zamanlayıcı'daki tam yolu.
    Task(&'static str),
    /// Özelliğin DISM'deki adı.
    Feature(&'static str),
}

impl Target {
    pub fn group(self) -> DebloatGroup {
        match self {
            Self::Suggestions(_) => DebloatGroup::Suggestions,
            Self::EdgePolicy(_) => DebloatGroup::Background,
            Self::Task(_) => DebloatGroup::Tasks,
            Self::Feature(_) => DebloatGroup::Features,
        }
    }

    /// Onay penceresinde gösterilen yer: kayıt defteri anahtarı, görev yolu ya da özellik adı.
    pub fn location(self) -> &'static str {
        match self {
            Self::Suggestions(_) => super::suggestions::DISPLAY_PATH,
            Self::EdgePolicy(_) => super::edge::DISPLAY_PATH,
            Self::Task(path) => path,
            Self::Feature(name) => name,
        }
    }
}

/// Kapatılan öğe Geri Al ile ne ölçüde eski hâline döner?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reversibility {
    Full,
    /// Özellik geri açılır ama onunla silinen veriler geri gelmez.
    DataLost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SwitchState {
    On,
    Off,
}

/// Bir öğeyi Windows'tan okumanın sonucu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    Present(SwitchState),
    /// Bu Windows'ta yok; listelenmez.
    Missing,
    /// Okunamadı. "Yok" demekle karıştırılmaz: arayüz grubun eksik olduğunu söyler.
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DebloatItem {
    pub id: &'static str,
    pub group: DebloatGroup,
    pub name: &'static str,
    /// Ne işe yarar?
    pub purpose: &'static str,
    /// Kapatınca ne olur?
    pub effect: &'static str,
    pub reversibility: Reversibility,
    pub requires_admin: bool,
    pub state: SwitchState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DebloatReport {
    pub items: Vec<DebloatItem>,
    /// En az bir öğe okunamadıysa `true`; liste eksik olabilir.
    pub incomplete: bool,
}

/// Kayıt defterindeki bir DWORD değerinin değişimi. `None`: değer yok / silinecek.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValueChange {
    pub name: String,
    pub before: Option<u32>,
    pub after: Option<u32>,
}

/// Kuru çalıştırma sonucu: Onaylanırsa tam olarak neyin değişeceği.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DebloatPlan {
    pub items: Vec<PlannedDebloat>,
    /// İstenip de değiştirilmeyecek olanlar, nedeniyle.
    pub rejected: Vec<DebloatResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedDebloat {
    pub id: &'static str,
    pub name: &'static str,
    pub group: DebloatGroup,
    pub location: &'static str,
    pub reversibility: Reversibility,
    /// Kayıt defteri ayarlarında dolu; görev ve özellikler yalnızca açık ya da kapalıdır.
    pub values: Vec<ValueChange>,
}

/// Bir öğeyi kapatmanın ya da geri açmanın sonucu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DebloatOutcome {
    Changed,
    /// Windows kabul etti; bilgisayar yeniden başlatılınca tamamlanacak.
    PendingRestart,
    /// Kullanıcı UAC onayını vermedi; hiçbir şey değişmedi.
    Declined,
    /// Zaten kapalı.
    AlreadyOff,
    /// Katalogda ya da bu Windows'ta yok.
    NotFound,
    /// Windows değişikliği yapmadı; öğe eski hâlinde.
    Failed,
    /// Değişiklik yarım kalmış ya da sonucu okunamamış olabilir.
    Unverified,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DebloatResult {
    pub id: String,
    /// Öğe bulunamadıysa kimliği.
    pub name: String,
    pub outcome: DebloatOutcome,
    pub message: Option<String>,
}

/// `debloat.changed` kaydı: Değişiklikten ÖNCE yazılır. Geri Al önerilerde `before`
/// değerlerine döner, diğer öğeleri yeniden açar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebloatChangeRecord {
    pub id: String,
    pub name: String,
    pub group: DebloatGroup,
    /// Değişiklikten sonraki durum: kapatmada `Off`, geri almada `On`.
    pub state: SwitchState,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<ValueChange>,
}

/// `debloat.changeFailed` kaydı: Önceden yazılan değişiklik gerçekleşmedi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebloatChangeFailedRecord {
    /// Gerçekleşmeyen değişikliğin kayıt kimliği.
    pub change_id: usize,
    pub id: String,
    pub name: String,
    pub outcome: DebloatOutcome,
    pub message: Option<String>,
}
