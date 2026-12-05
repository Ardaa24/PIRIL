// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Yönetici kopyası (UAC ile tek bir görev için başlatılan) pencere açmadan işini yapıp çıkar.
    if let Some(code) = piril_lib::run_elevated_task() {
        std::process::exit(code as i32);
    }
    piril_lib::run()
}
