use super::catalog::{self, Entry};
use super::edge;
use super::features::Features;
use super::model::{DebloatGroup, DebloatItem, DebloatReport, Reading, Target};
use super::suggestions;
use super::tasks::Tasks;
use crate::com::ComScope;
use crate::error::{AppError, AppResult};

/// Bir gruptaki katalog öğelerinin bu bilgisayardaki durumu. Hiçbir şeyi değiştirmez;
/// yönetici izni gerekmez. Gruplar ayrı okunur, çünkü Windows özellikleri listelemeyi
/// birkaç saniyede tamamlar; diğer gruplar onu beklememelidir.
pub fn list_items(group: DebloatGroup) -> AppResult<DebloatReport> {
    let _com = ComScope::enter().map_err(system_error)?;
    let source = Source::open(group).map_err(system_error)?;
    Ok(report(group, |target| source.read(target)))
}

/// Verilen öğelerin şu anki durumu, aynı sırayla. Açılamayan kaynağın öğeleri `Unreadable`
/// döner.
pub fn read_entries(entries: &[&Entry]) -> Vec<Reading> {
    let Ok(_com) = ComScope::enter() else {
        return vec![Reading::Unreadable; entries.len()];
    };
    let mut sources: Vec<(DebloatGroup, Option<Source>)> = Vec::new();
    entries
        .iter()
        .map(|entry| {
            let group = entry.target.group();
            if !sources.iter().any(|(opened, _)| *opened == group) {
                sources.push((group, Source::open(group).ok()));
            }
            sources
                .iter()
                .find(|(opened, _)| *opened == group)
                .and_then(|(_, source)| source.as_ref())
                .map_or(Reading::Unreadable, |source| source.read(entry.target))
        })
        .collect()
}

/// Bir grubun Windows'ta okunduğu yer. Çağıran thread'de COM açık olmalıdır.
enum Source {
    Suggestions,
    Background,
    Tasks(Tasks),
    Features(Features),
}

impl Source {
    fn open(group: DebloatGroup) -> windows::core::Result<Self> {
        Ok(match group {
            DebloatGroup::Suggestions => Self::Suggestions,
            DebloatGroup::Background => Self::Background,
            DebloatGroup::Tasks => Self::Tasks(Tasks::connect()?),
            DebloatGroup::Features => Self::Features(Features::read_all()?),
        })
    }

    fn read(&self, target: Target) -> Reading {
        match self {
            Self::Suggestions => suggestions::read(target),
            Self::Background => edge::read(target),
            Self::Tasks(tasks) => tasks.read(target),
            Self::Features(features) => features.read(target),
        }
    }
}

fn system_error(error: windows::core::Error) -> AppError {
    AppError::System(error.message())
}

/// Grubun kataloğunu `read` ile okunan durumlarla birleştirir; testlerde sahte `read` verilir.
fn report(group: DebloatGroup, read: impl Fn(Target) -> Reading) -> DebloatReport {
    let mut items = Vec::new();
    let mut incomplete = false;

    for entry in catalog::entries().filter(|entry| entry.target.group() == group) {
        match read(entry.target) {
            Reading::Present(state) => items.push(DebloatItem {
                id: entry.id,
                group,
                name: entry.name,
                purpose: entry.purpose,
                effect: entry.effect,
                reversibility: entry.reversibility,
                requires_admin: group.requires_admin(),
                state,
            }),
            Reading::Missing => {}
            Reading::Unreadable => incomplete = true,
        }
    }
    DebloatReport { items, incomplete }
}

#[cfg(test)]
mod tests {
    use super::super::model::SwitchState;
    use super::*;

    const ON: Reading = Reading::Present(SwitchState::On);

    #[test]
    fn missing_items_are_not_listed() {
        let report = report(DebloatGroup::Features, |target| match target {
            Target::Feature("Recall") => Reading::Missing,
            _ => ON,
        });
        assert!(!report.items.is_empty());
        assert!(report.items.iter().all(|item| item.id != "recall"));
        assert!(!report.incomplete);
    }

    #[test]
    fn an_unreadable_item_marks_the_list_incomplete() {
        let all = report(DebloatGroup::Tasks, |_| ON);
        let some = report(DebloatGroup::Tasks, |target| match target {
            Target::Task(path) if path.ends_with("Proxy") => Reading::Unreadable,
            _ => ON,
        });
        assert!(some.incomplete);
        assert_eq!(some.items.len(), all.items.len() - 1);
    }

    #[test]
    fn groups_hold_only_their_items_and_only_suggestions_skip_admin() {
        for group in [
            DebloatGroup::Suggestions,
            DebloatGroup::Background,
            DebloatGroup::Tasks,
            DebloatGroup::Features,
        ] {
            for item in report(group, |_| ON).items {
                assert_eq!(item.group, group);
                assert_eq!(item.requires_admin, group != DebloatGroup::Suggestions);
            }
        }
    }

    /// Bu makinenin gerçek durumunu SADECE OKUR; hiçbir şeyi değiştirmez.
    /// Elle çalıştırılır: `cargo test reads_this_machine -- --ignored --nocapture`
    #[test]
    #[ignore = "gerçek sistem verisi okur"]
    fn reads_this_machine() {
        for group in [
            DebloatGroup::Suggestions,
            DebloatGroup::Background,
            DebloatGroup::Tasks,
            DebloatGroup::Features,
        ] {
            let started = std::time::Instant::now();
            let report = list_items(group).unwrap();
            for item in &report.items {
                println!("{:<28} {:?}", item.id, item.state);
            }
            println!(
                "{group:?}: eksik={}, {:?}",
                report.incomplete,
                started.elapsed()
            );
        }
    }
}
