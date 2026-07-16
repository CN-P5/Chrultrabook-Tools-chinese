use tauri::Manager;

pub async fn new_window(
    handle: &tauri::AppHandle,
    label: &str,
    angular_path: &str, //same as routing path in app.routes.ts
    width: f64,
    height: f64,
    resizeable: bool,
) -> tauri::WebviewWindow<tauri::Wry> {
    let windows = Manager::webview_windows(handle);
    let window_exists = windows.get(label);
    match window_exists {
        None => {
            // 尝试恢复已保存的窗口大小，失败则用传入的默认值
            let (w, h) = crate::window_geometry::load_geometry(label)
                .unwrap_or((width, height));

            tauri::WebviewWindowBuilder::new(
                handle,
                label, //the unique window label
                tauri::WebviewUrl::App(angular_path.parse().unwrap()),
            )
            .inner_size(w, h)
            .title(&label.replace("-", " "))
            .resizable(resizeable)
            .maximizable(resizeable)
            .build()
            .unwrap()
        }
        Some(x) => x.clone(),
    }
}
