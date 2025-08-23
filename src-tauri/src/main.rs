mod orm;
mod schema;

use orm::{add_word_cmd, delete_word_cmd, find_word_cmd, list_words_cmd};
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
// #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // wordbook_gui_lib::run();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            add_word_cmd,
            find_word_cmd,
            list_words_cmd,
            delete_word_cmd
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
