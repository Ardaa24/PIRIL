//! Yönetici kopyasının yapabildiği işler. Argümanları yazan ve çözen kod aynı yerde durur
//! ki iki taraf ayrışmasın. Bu listede olmayan hiçbir iş yönetici olarak yapılamaz.

const RESTORE_POINT: &str = "--restore-point";
const CHANGE_SERVICES: &str = "--change-services";
const RESTORE_SERVICES: &str = "--restore-services";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Task {
    /// Sistem geri yükleme noktası oluştur.
    CreateRestorePoint,
    /// Servislerin başlangıç türünü değiştir. Öğeler `services::request` ile kodlanmıştır;
    /// içerikleri burada değil, servis modülünde doğrulanır.
    ChangeServices(Vec<String>),
    /// Servisleri, Pırıl'ın değiştirmesinden önceki başlangıç türüne döndür.
    RestoreServices(Vec<String>),
}

impl Task {
    /// Görevin komut satırı. Öğeler boşluk ve tırnak içermeyecek şekilde kodlanmış olmalıdır.
    pub fn arguments(&self) -> String {
        match self {
            Self::CreateRestorePoint => RESTORE_POINT.to_owned(),
            Self::ChangeServices(items) => format!("{CHANGE_SERVICES} {}", items.join(" ")),
            Self::RestoreServices(items) => format!("{RESTORE_SERVICES} {}", items.join(" ")),
        }
    }

    /// Program bir görev için başlatıldıysa o görev; normal açılışta `None`.
    pub fn parse(args: &[String]) -> Option<Self> {
        match args {
            [only] if only == RESTORE_POINT => Some(Self::CreateRestorePoint),
            // Liste boş ya da bozuk olsa bile görev sayılır: Görev modülü reddeder. Aksi
            // hâlde Pırıl'ın penceresi yönetici olarak açılırdı.
            [first, items @ ..] if first == CHANGE_SERVICES => {
                Some(Self::ChangeServices(items.to_vec()))
            }
            [first, items @ ..] if first == RESTORE_SERVICES => {
                Some(Self::RestoreServices(items.to_vec()))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Task;

    fn args(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn tasks_round_trip_through_the_command_line() {
        for task in [
            Task::CreateRestorePoint,
            Task::ChangeServices(vec!["DiagTrack:a:m".into(), "MapsBroker:d:m".into()]),
            Task::ChangeServices(Vec::new()),
            Task::RestoreServices(vec!["DiagTrack:m:a".into()]),
            Task::RestoreServices(Vec::new()),
        ] {
            assert_eq!(Task::parse(&args(&task.arguments())), Some(task));
        }
    }

    #[test]
    fn normal_start_and_unknown_arguments_are_not_tasks() {
        assert_eq!(Task::parse(&[]), None);
        assert_eq!(Task::parse(&args("--baska")), None);
        assert_eq!(Task::parse(&args("--restore-point fazladan")), None);
        assert_eq!(Task::parse(&args("x --change-services a")), None);
    }
}
