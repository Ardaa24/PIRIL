use std::fs;
use std::path::Path;

use super::catalog;
use super::model::{AppGroup, AppPackage, RawPackage, Signature};
use super::system;
use crate::error::AppResult;

/// Bu kullanıcıya kurulu hazır uygulamaları gruplara ayrılmış ve sıralanmış olarak döndürür.
pub fn list_apps() -> AppResult<Vec<AppPackage>> {
    let mut apps = current_apps()?;
    measure_sizes(&mut apps);
    sort(&mut apps);
    Ok(apps)
}

/// Listedeki uygulamaların o anki hâli, boyutlar ölçülmeden. Kaldırma bunu kullanarak
/// arayüzden gelen her adı işlem anında yeniden doğrular.
pub fn current_apps() -> AppResult<Vec<AppPackage>> {
    Ok(system::read_user_packages()?
        .into_iter()
        .filter(is_listed)
        .map(classify)
        .collect())
}

/// Boyutları birkaç thread'e bölerek hesaplar; iş çoğunlukla diskte beklemek olduğu için
/// sıralı hesaplamadan belirgin şekilde hızlıdır.
fn measure_sizes(apps: &mut [AppPackage]) {
    const WORKERS: usize = 4;
    let chunk_size = apps.len().div_ceil(WORKERS).max(1);

    std::thread::scope(|scope| {
        for chunk in apps.chunks_mut(chunk_size) {
            scope.spawn(move || {
                for app in chunk {
                    app.size_bytes = app
                        .install_location
                        .as_deref()
                        .and_then(|location| folder_size(Path::new(location)));
                }
            });
        }
    });
}

/// Listeye hiç girmeyenler: çalışma zamanları (framework), dil/kaynak paketleri, paket
/// demetleri, Windows'un kendi parçası olan (sistem imzalı) paketler ve hazır uygulama
/// olmayan, masaüstü programlarına ait kimlik paketleri ile geliştirici paketleri.
fn is_listed(package: &RawPackage) -> bool {
    !package.is_framework
        && !package.is_resource
        && !package.is_bundle
        && !package.has_external_location
        && !package.is_development
        && package.signature != Signature::System
}

fn classify(package: RawPackage) -> AppPackage {
    let protected_reason = catalog::protection(&package.name);
    let group = if protected_reason.is_some() {
        AppGroup::Protected
    } else if catalog::is_recommended(&package.name) {
        AppGroup::Recommended
    } else {
        AppGroup::Other
    };

    AppPackage {
        from_store: package.signature == Signature::Store,
        family_name: package.family_name,
        full_name: package.full_name,
        name: package.name,
        display_name: package.display_name,
        publisher: package.publisher,
        version: package.version,
        install_location: package.install_location,
        size_bytes: None,
        group,
        protected_reason,
    }
}

/// Önce grup (Önerilen, Diğer, Korunan), sonra görünen ada göre.
fn sort(apps: &mut [AppPackage]) {
    apps.sort_by_cached_key(|app| (app.group, app.display_name.to_lowercase()));
}

/// Klasördeki dosyaların toplam boyutu. Bağlantılar (symlink / junction) izlenmez, böylece
/// başka bir klasör iki kez sayılmaz. Kök klasör okunamazsa `None`.
pub fn folder_size(root: &Path) -> Option<u64> {
    let mut total = 0;
    let mut pending = vec![fs::read_dir(root).ok()?];

    while let Some(entries) = pending.pop() {
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                if let Ok(children) = fs::read_dir(entry.path()) {
                    pending.push(children);
                }
            } else if let Ok(metadata) = entry.metadata() {
                total += metadata.len();
            }
        }
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::catalog::ProtectedReason;

    fn raw(name: &str) -> RawPackage {
        RawPackage {
            name: name.to_owned(),
            family_name: format!("{name}_8wekyb3d8bbwe"),
            full_name: format!("{name}_1.0.0.0_x64__8wekyb3d8bbwe"),
            display_name: name.to_owned(),
            publisher: "Microsoft Corporation".to_owned(),
            version: "1.0.0.0".to_owned(),
            install_location: None,
            is_framework: false,
            is_resource: false,
            is_bundle: false,
            has_external_location: false,
            is_development: false,
            signature: Signature::Store,
        }
    }

    #[test]
    fn hides_frameworks_resources_bundles_and_system_packages() {
        assert!(is_listed(&raw("Microsoft.BingNews")));
        assert!(!is_listed(&RawPackage {
            is_framework: true,
            ..raw("A")
        }));
        assert!(!is_listed(&RawPackage {
            is_resource: true,
            ..raw("A")
        }));
        assert!(!is_listed(&RawPackage {
            is_bundle: true,
            ..raw("A")
        }));
        assert!(!is_listed(&RawPackage {
            has_external_location: true,
            ..raw("A")
        }));
        assert!(!is_listed(&RawPackage {
            is_development: true,
            ..raw("A")
        }));
        assert!(!is_listed(&RawPackage {
            signature: Signature::System,
            ..raw("A")
        }));
        assert!(is_listed(&RawPackage {
            signature: Signature::Other,
            ..raw("A")
        }));
    }

    #[test]
    fn classifies_into_groups() {
        let news = classify(raw("Microsoft.BingNews"));
        assert_eq!(news.group, AppGroup::Recommended);
        assert_eq!(news.protected_reason, None);

        let store = classify(raw("Microsoft.WindowsStore"));
        assert_eq!(store.group, AppGroup::Protected);
        assert_eq!(store.protected_reason, Some(ProtectedReason::Store));

        let calculator = classify(raw("Microsoft.WindowsCalculator"));
        assert_eq!(calculator.group, AppGroup::Other);
    }

    #[test]
    fn sorts_by_group_then_name() {
        let mut apps = vec![
            classify(raw("Microsoft.WindowsStore")),
            classify(raw("zeta")),
            classify(raw("Microsoft.BingNews")),
            classify(raw("Alpha")),
        ];
        sort(&mut apps);
        let names: Vec<_> = apps.iter().map(|app| app.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Microsoft.BingNews",
                "Alpha",
                "zeta",
                "Microsoft.WindowsStore"
            ]
        );
    }

    #[test]
    fn folder_size_counts_nested_files() {
        let root = std::env::temp_dir().join(format!("piril-apps-size-{}", std::process::id()));
        let nested = root.join("a").join("b");
        fs::create_dir_all(&nested).unwrap();
        fs::write(root.join("one.bin"), [0u8; 10]).unwrap();
        fs::write(nested.join("two.bin"), [0u8; 32]).unwrap();

        assert_eq!(folder_size(&root), Some(42));
        assert_eq!(folder_size(&root.join("yok")), None);

        fs::remove_dir_all(&root).unwrap();
    }

    /// Bu makinedeki gerçek paket listesini SADECE OKUR; hiçbir şeyi kaldırmaz.
    /// Elle çalıştırılır: `cargo test lists_this_machines_apps -- --ignored --nocapture`
    #[test]
    #[ignore = "gerçek sistem verisi okur"]
    fn lists_this_machines_apps() {
        let started = std::time::Instant::now();
        let apps = list_apps().unwrap();
        for app in &apps {
            println!(
                "{:<12} {:<48} {:<32} boyut={:?} neden={:?}",
                format!("{:?}", app.group),
                app.name,
                app.display_name,
                app.size_bytes,
                app.protected_reason
            );
        }
        println!("{} uygulama, {:?}", apps.len(), started.elapsed());
    }
}
