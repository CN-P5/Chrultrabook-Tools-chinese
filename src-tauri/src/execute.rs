//execute shell commands
use tauri_plugin_shell::ShellExt;

//location of ectool excuteable
#[cfg(target_os = "linux")]
const ECTOOL: &str = "ectool";
#[cfg(target_os = "macos")]
const ECTOOL: &str = "/usr/local/bin/ectool";

// Windows: 优先检测程序自身目录下的 exe，找不到则回退到默认安装位置
#[cfg(windows)]
fn resolve_exe_relative(bin: &str, fallback: &str) -> String {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let local = exe_dir.join(bin);
            if local.exists() {
                return local.to_string_lossy().to_string();
            }
        }
    }
    fallback.to_string()
}

#[cfg(windows)]
fn ectool_path() -> &'static str {
    use std::sync::OnceLock;
    static PATH: OnceLock<String> = OnceLock::new();
    PATH.get_or_init(|| resolve_exe_relative("ectool.exe", r"C:\Program Files\crosec\ectool.exe"))
        .as_str()
}

#[cfg(windows)]
fn cbmem_path() -> &'static str {
    use std::sync::OnceLock;
    static PATH: OnceLock<String> = OnceLock::new();
    PATH.get_or_init(|| resolve_exe_relative("cbmem.exe", r"C:\Program Files\crosec\cbmem.exe"))
        .as_str()
}

#[cfg(windows)]
fn keyboard_path() -> &'static str {
    use std::sync::OnceLock;
    static PATH: OnceLock<String> = OnceLock::new();
    PATH.get_or_init(|| resolve_exe_relative("croskbreload.exe", r"C:\Program Files\crosec\croskbreload.exe"))
        .as_str()
}

// 非 Windows 常量
#[cfg(not(windows))]
const KEYBOARD: &str = "C:\\Program Files\\crosec\\croskbreload";

//location of cbmem excuteable
#[cfg(target_os = "linux")]
const CBMEM: &str = "cbmem";
#[cfg(target_os = "macos")]
const CBMEM: &str = "echo";

//executeable to get system information
#[cfg(any(target_os = "linux", target_os = "macos"))]
const GETSYSINFO: &str = "cat";
#[cfg(windows)]
const GETSYSINFO: &str = "wmic";

pub async fn execute(
    app: &tauri::AppHandle,
    program: &str,
    arguments: Vec<String>,
    reply: bool,
) -> Result<String, String> {
    let shell = app.shell();

    let output = shell.command(program).args(arguments).output().await;

    if reply {
        match output {
            Ok(out) => {
                if out.status.success() {
                    return Ok(String::from_utf8(out.stdout)
                        .unwrap_or_else(|_| "execute_failure: invalid utf8".to_string()));
                } else {
                    return Err(String::from_utf8(out.stderr).unwrap_or_else(|_| "N/A".to_string()));
                }
            }
            Err(e) => {
                return Err(format!("Shell command error: {}", e));
            }
        }
    }

    Ok(String::new())
}

pub fn execute_relay(
    handle: tauri::AppHandle,
    wanted_program: &str,
    arguments: Vec<String>,
    reply: bool,
) -> String {
    let program: &str;
    #[cfg(windows)]
    {
        // Windows 下动态解析路径（优先同目录 exe，其次 Program Files）
        match wanted_program {
            "ectool" => {
                return tauri::async_runtime::block_on(async {
                    execute(&handle, ectool_path(), arguments, reply).await
                })
                .unwrap_or_else(|e| e);
            }
            "cbmem" => {
                return tauri::async_runtime::block_on(async {
                    execute(&handle, cbmem_path(), arguments, reply).await
                })
                .unwrap_or_else(|e| e);
            }
            "keyboard" => {
                return tauri::async_runtime::block_on(async {
                    execute(&handle, keyboard_path(), arguments, reply).await
                })
                .unwrap_or_else(|e| e);
            }
            _ => {}
        }
    }
    program = match wanted_program {
        #[cfg(not(windows))]
        "ectool" => ECTOOL,
        #[cfg(not(windows))]
        "cbmem" => CBMEM,
        "wmic" | "cat" => GETSYSINFO,
        #[cfg(not(windows))]
        "keyboard" => KEYBOARD,
        _ => "echo",
    };
    let output =
        tauri::async_runtime::block_on(async { execute(&handle, program, arguments, reply).await });

    output.unwrap_or_else(|e| e)
}
