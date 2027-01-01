use std::collections::HashSet;

use super::catalog::{self, ProtectedReason};
use super::model::{
    CatalogInfo, Publisher, RawService, RunState, ServiceGroup, ServiceInfo, StartType,
    USER_SERVICE, USER_SERVICE_INSTANCE,
};
use super::system;
use crate::error::AppResult;

/// Bu bilgisayardaki Win32 servislerini gruplara ayrılmış ve sıralanmış olarak döndürür.
/// Hiçbir şeyi değiştirmez.
pub fn list_services() -> AppResult<Vec<ServiceInfo>> {
    let mut services = classify_all(system::read_services()?);
    sort(&mut services);
    Ok(services)
}

/// Bir servis için Pırıl'ın kuralı: hangi grupta, neden korunuyor, katalogda ne yazıyor ve
/// seçilirse hangi türe çekilir. Ana uygulama da yönetici kopyası da aynı kuralı kullanır.
pub struct Policy {
    pub publisher: Publisher,
    pub group: ServiceGroup,
    pub protected_reason: Option<ProtectedReason>,
    pub catalog: Option<CatalogInfo>,
    /// Pırıl'ın bu servise uygulayabileceği tür; `None` ise hiç değiştirilemez.
    pub target: Option<StartType>,
}

/// Şirket adından yayıncı.
pub fn publisher(company: Option<&str>) -> Publisher {
    match company {
        Some(company) if company.to_lowercase().contains("microsoft") => Publisher::Microsoft,
        Some(_) => Publisher::ThirdParty,
        None => Publisher::Unknown,
    }
}

pub fn policy(name: &str, service_type: u32, company: Option<&str>) -> Policy {
    let publisher = publisher(company);
    let per_user = service_type & (USER_SERVICE | USER_SERVICE_INSTANCE) != 0;
    let device_support =
        publisher == Publisher::ThirdParty && company.is_some_and(catalog::is_device_vendor);
    let protected_reason = catalog::protection(name)
        .or_else(|| per_user.then_some(ProtectedReason::PerUser))
        .or_else(|| device_support.then_some(ProtectedReason::DeviceSupport));
    let catalog = match protected_reason {
        Some(_) => None,
        None => catalog::entry(name),
    };

    let (group, target) = match (protected_reason, &catalog, publisher) {
        (Some(_), _, _) => (ServiceGroup::Protected, None),
        (None, Some(entry), _) => (ServiceGroup::Recommended, Some(entry.recommended)),
        // Üçüncü taraf servisler (güncelleyiciler vb.) uyarıyla yalnızca "El ile" yapılabilir.
        (None, None, Publisher::ThirdParty) => (ServiceGroup::Other, Some(StartType::Manual)),
        // Katalog dışı Microsoft servisleri ve yayıncısı okunamayanlar yalnızca görüntülenir.
        (None, None, _) => (ServiceGroup::Other, None),
    };

    Policy {
        publisher,
        group,
        protected_reason,
        catalog,
        target,
    }
}

/// Hedef tür, servisin şu anki türünden daha zayıfsa onu döndürür. Pırıl bir servisi hiçbir
/// zaman daha sık başlar hâle getirmez (örn. "Devre dışı"dan "El ile"ye çekmez).
pub fn change_to(target: Option<StartType>, current: StartType) -> Option<StartType> {
    target.filter(|target| target.strength() < current.strength())
}

fn is_instance(service: &RawService) -> bool {
    service.service_type & USER_SERVICE_INSTANCE != 0
}

fn is_template(service: &RawService) -> bool {
    service.service_type & USER_SERVICE != 0 && !is_instance(service)
}

/// `CDPUserSvc_1a2b3c` → `cdpusersvc`.
fn template_key(instance_name: &str) -> Option<String> {
    instance_name
        .rsplit_once('_')
        .map(|(template, _)| template.to_lowercase())
}

/// Kullanıcı başına servis kopyaları şablonlarıyla tek satırda birleşir: Kopya listeden
/// çıkar, kopyalardan biri çalışıyorsa şablon "çalışıyor" görünür.
fn classify_all(raw: Vec<RawService>) -> Vec<ServiceInfo> {
    let templates: HashSet<String> = raw
        .iter()
        .filter(|service| is_template(service))
        .map(|service| service.name.to_lowercase())
        .collect();
    let merged = |service: &RawService| {
        is_instance(service)
            && template_key(&service.name).is_some_and(|key| templates.contains(&key))
    };
    let running_templates: HashSet<String> = raw
        .iter()
        .filter(|service| merged(service) && RunState::from_raw(service.state) == RunState::Running)
        .filter_map(|service| template_key(&service.name))
        .collect();

    raw.iter()
        .filter(|service| !merged(service))
        .filter_map(|service| {
            let mut info = classify(service.clone())?;
            if running_templates.contains(&info.name.to_lowercase()) {
                info.state = RunState::Running;
            }
            Some(info)
        })
        .collect()
}

/// Ham servisi arayüz bilgisine çevirir. Başlangıç türü bir sürücü türüyse (Win32
/// servislerinde olmaz) servis listeye girmez.
pub fn classify(service: RawService) -> Option<ServiceInfo> {
    let start_type = StartType::from_raw(service.start_type, service.delayed)?;
    let policy = policy(
        &service.name,
        service.service_type,
        service.company.as_deref(),
    );

    Some(ServiceInfo {
        change_to: change_to(policy.target, start_type),
        name: service.name,
        display_name: service.display_name,
        description: service.description,
        state: RunState::from_raw(service.state),
        start_type,
        publisher: policy.publisher,
        group: policy.group,
        protected_reason: policy.protected_reason,
        catalog: policy.catalog,
    })
}

/// Önce grup (Önerilen, Diğer, Korunan), sonra görünen ada göre.
fn sort(services: &mut [ServiceInfo]) {
    services.sort_by_cached_key(|service| (service.group, service.display_name.to_lowercase()));
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN_PROCESS: u32 = 0x10;
    const SHARED: u32 = 0x20;

    const MICROSOFT: Option<&str> = Some("Microsoft Corporation");
    const THIRD_PARTY: Option<&str> = Some("Example Software Ltd.");
    const UNKNOWN: Option<&str> = None;

    fn raw(name: &str, start_type: u32, company: Option<&str>) -> RawService {
        RawService {
            name: name.to_owned(),
            display_name: name.to_owned(),
            description: None,
            service_type: SHARED,
            state: 1,
            start_type,
            delayed: false,
            company: company.map(str::to_owned),
        }
    }

    #[test]
    fn publisher_from_company() {
        assert_eq!(publisher(MICROSOFT), Publisher::Microsoft);
        assert_eq!(publisher(Some("MICROSOFT CORP")), Publisher::Microsoft);
        assert_eq!(publisher(THIRD_PARTY), Publisher::ThirdParty);
        assert_eq!(publisher(UNKNOWN), Publisher::Unknown);
    }

    #[test]
    fn device_vendor_services_are_protected() {
        let audio = classify(raw(
            "RtkAudioUniversalService",
            2,
            Some("Realtek Semiconductor"),
        ))
        .unwrap();
        assert_eq!(audio.group, ServiceGroup::Protected);
        assert_eq!(audio.protected_reason, Some(ProtectedReason::DeviceSupport));
        assert_eq!(audio.change_to, None);
    }

    #[test]
    fn protected_services_cannot_change() {
        let info = classify(raw("RpcSs", 2, MICROSOFT)).unwrap();
        assert_eq!(info.group, ServiceGroup::Protected);
        assert_eq!(info.protected_reason, Some(ProtectedReason::Core));
        assert_eq!(info.change_to, None);
    }

    #[test]
    fn catalog_services_are_recommended() {
        let info = classify(raw("DiagTrack", 2, MICROSOFT)).unwrap();
        assert_eq!(info.group, ServiceGroup::Recommended);
        assert_eq!(info.change_to, Some(StartType::Manual));
        assert!(info.catalog.is_some());
    }

    #[test]
    fn never_moves_to_a_stronger_or_equal_type() {
        // Zaten "El ile" ya da "Devre dışı" olan servis için öneri yok.
        assert_eq!(
            classify(raw("DiagTrack", 3, MICROSOFT)).unwrap().change_to,
            None
        );
        assert_eq!(
            classify(raw("DiagTrack", 4, MICROSOFT)).unwrap().change_to,
            None
        );
        // Önerisi "Devre dışı" olan servis "El ile"den de çekilebilir.
        assert_eq!(
            classify(raw("RemoteRegistry", 3, MICROSOFT))
                .unwrap()
                .change_to,
            Some(StartType::Disabled)
        );
    }

    #[test]
    fn microsoft_services_outside_catalog_are_view_only() {
        let info = classify(raw("Spooler", 2, MICROSOFT)).unwrap();
        assert_eq!(info.group, ServiceGroup::Other);
        assert_eq!(info.change_to, None);

        let unknown = classify(raw("Something", 2, UNKNOWN)).unwrap();
        assert_eq!(unknown.change_to, None);
    }

    #[test]
    fn third_party_services_can_only_become_manual() {
        let info = classify(raw("SomeUpdater", 2, THIRD_PARTY)).unwrap();
        assert_eq!(info.group, ServiceGroup::Other);
        assert_eq!(info.change_to, Some(StartType::Manual));

        // Dosya kendini üçüncü taraf gösterse bile dokunulmaz liste önce gelir.
        let spoofed = classify(raw("WinDefend", 2, THIRD_PARTY)).unwrap();
        assert_eq!(spoofed.group, ServiceGroup::Protected);
    }

    #[test]
    fn delayed_automatic_is_separate() {
        let info = classify(RawService {
            delayed: true,
            ..raw("DiagTrack", 2, MICROSOFT)
        })
        .unwrap();
        assert_eq!(info.start_type, StartType::DelayedAutomatic);
        assert_eq!(info.change_to, Some(StartType::Manual));
    }

    #[test]
    fn driver_start_types_are_skipped() {
        assert!(classify(raw("Odd", 0, MICROSOFT)).is_none());
        assert!(classify(raw("Odd", 1, MICROSOFT)).is_none());
    }

    #[test]
    fn per_user_instances_merge_into_template() {
        let template = RawService {
            service_type: USER_SERVICE | SHARED,
            ..raw("CDPUserSvc", 2, MICROSOFT)
        };
        let instance = RawService {
            service_type: USER_SERVICE | USER_SERVICE_INSTANCE | SHARED,
            state: 4,
            ..raw("CDPUserSvc_1a2b3c", 2, MICROSOFT)
        };
        let orphan = RawService {
            service_type: USER_SERVICE | USER_SERVICE_INSTANCE | OWN_PROCESS,
            ..raw("Lonely_9f9f", 2, THIRD_PARTY)
        };

        let services = classify_all(vec![template, instance, orphan]);
        assert_eq!(services.len(), 2);

        let merged = &services[0];
        assert_eq!(merged.name, "CDPUserSvc");
        assert_eq!(merged.state, RunState::Running);
        assert_eq!(merged.group, ServiceGroup::Protected);
        assert_eq!(merged.protected_reason, Some(ProtectedReason::PerUser));
        assert_eq!(merged.change_to, None);

        // Şablonu bulunamayan kopya yine korunur.
        assert_eq!(services[1].protected_reason, Some(ProtectedReason::PerUser));
    }

    #[test]
    fn sorts_by_group_then_name() {
        let mut services = classify_all(vec![
            raw("RpcSs", 2, MICROSOFT),
            raw("zeta", 2, MICROSOFT),
            raw("DiagTrack", 2, MICROSOFT),
            raw("Alpha", 2, THIRD_PARTY),
        ]);
        sort(&mut services);
        let names: Vec<_> = services
            .iter()
            .map(|service| service.name.as_str())
            .collect();
        assert_eq!(names, ["DiagTrack", "Alpha", "zeta", "RpcSs"]);
    }

    /// Bu makinedeki gerçek servis listesini SADECE OKUR; hiçbir şeyi değiştirmez.
    /// Elle çalıştırılır: `cargo test lists_this_machines_services -- --ignored --nocapture`
    #[test]
    #[ignore = "gerçek sistem verisi okur"]
    fn lists_this_machines_services() {
        let started = std::time::Instant::now();
        let services = list_services().unwrap();
        for service in &services {
            println!(
                "{:<12} {:<32} {:<18} {:<8} {:<11} -> {:<10} neden={:?}",
                format!("{:?}", service.group),
                service.name,
                format!("{:?}", service.start_type),
                format!("{:?}", service.state),
                format!("{:?}", service.publisher),
                service
                    .change_to
                    .map(|target| format!("{target:?}"))
                    .unwrap_or_default(),
                service.protected_reason
            );
        }
        println!("{} servis, {:?}", services.len(), started.elapsed());
    }
}
