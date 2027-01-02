use super::model::PerformanceReport;
use super::power::{self, PowerSource};
use super::{gaming, visual};

/// Ayarların şu anki durumu. Hiçbir şeyi değiştirmez; biri okunamasa da diğerleri döner.
pub fn report() -> PerformanceReport {
    PerformanceReport {
        has_battery: power::has_battery(),
        plugged_in_mode: power::read_mode(PowerSource::PluggedIn),
        on_battery_mode: power::read_mode(PowerSource::Battery),
        power_plan: power::read_plan(),
        animations: visual::read_animations(),
        transparency: visual::read_transparency(),
        game_mode: gaming::read_game_mode(),
        background_recording: gaming::read_background_recording(),
    }
}

#[cfg(test)]
mod machine_tests {
    /// Bu makinedeki ayarları SADECE OKUR.
    /// Elle çalıştırılır: `cargo test reads_this_machines_performance -- --ignored --nocapture`
    #[test]
    #[ignore = "gerçek ayarları okur"]
    fn reads_this_machines_performance_settings() {
        let started = std::time::Instant::now();
        println!("{:#?}", super::report());
        println!("süre: {:?}", started.elapsed());
    }
}
