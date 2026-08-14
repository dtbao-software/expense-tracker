mod db;

use db::Db;
use std::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let path = db::db_path().expect("không xác định được đường dẫn tệp dữ liệu");
    let conn = db::open(&path).expect("không mở được tệp dữ liệu");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Db(Mutex::new(conn)))
        .invoke_handler(tauri::generate_handler![
            db::list_month,
            db::add_expense,
            db::delete_expense,
            db::list_categories,
            db::add_category,
            db::update_category,
            db::delete_category,
            db::get_settings,
            db::set_setting,
            db::data_file_path,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
