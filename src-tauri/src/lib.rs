mod augments_db;
mod engine;
mod items_db;
mod replay;
mod update_check;

/// 桌面与移动端共用入口。
/// iOS/Android 构建时 tauri 的 mobile_entry_point 宏导出移动端启动符号；
/// 桌面端由 main.rs 调用本函数。
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![engine::recommend, engine::augments_list, engine::items_list, engine::apply_craft, replay::replay_parse, replay::replay_recommend, update_check::check_data_update])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
