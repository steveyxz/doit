// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

struct Task {
    id: String,
    point_val: i32,
    completed: bool
}

struct Reward {
    id: String,
    point_cost: i32
}

#[tauri::command]
fn calculate_points(task_set: &[Task]) -> i32 {
    let mut total: i32 = 0;
    for val in task_set {
        total += val.point_val;
    }
    return total;
}

#[tauri::command]
fn get_reward(id: String, shop_data: tauri::State<'_, Vec<Reward>>) -> Result<Reward, String> {
    Err("No such reward".into())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
