mod commands;
mod notify;
mod storage;

use commands::{start_auto_protect_loop, AppState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = AppState::new();
    let bg_state = app_state.clone();

    tauri::Builder::default()
        .manage(app_state)
        .setup(move |app| {
            start_auto_protect_loop(app.handle().clone(), bg_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_provider_mode,
            commands::set_provider_mode,
            commands::get_signal_sample,
            commands::scan_channel_report,
            commands::measure_spot,
            commands::get_spot_comparison,
            commands::delete_spot,
            commands::clear_spots,
            commands::scan_lan_security,
            commands::reset_gateway_baseline,
            commands::get_auto_protect_settings,
            commands::set_auto_protect_settings,
            commands::run_dns_benchmark,
            commands::apply_dns_server,
            commands::flush_dns,
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan aplikasi WifiPulse");
}
