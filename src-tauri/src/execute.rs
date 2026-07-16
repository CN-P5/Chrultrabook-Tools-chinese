//execute shell commands
use tauri_plugin_shell::ShellExt;

//location of ectool excuteable
#[cfg(target_os = "linux")]
const ECTOOL: &str = "ectool";
#[cfg(target_os = "macos")]
const ECTOOL: &str = "/usr/local/bin/ectool";

// Windows: 优先检测程序自身目录下的 ectool.exe，找不到则回退到默认安装位置
#[cfg(windows)]
fn ectool_path() -> &'static str {
    use std::sync::OnceLock;
    static PATH: OnceLock<String> = OnceLock::new();
    PATH.get_or_init(|| {
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                let local_ectool = exe_dir.join("ectool.exe");
                if local_ectool.exists() {
                    return local_ectool.to_string_lossy().to_string();
                }
            }
        }
        "C:\\Program Files\\crosec\\ectool.exe".to_string()
    })
    .as_str()
}

//location of cbmem excuteable
#[cfg(target_os = "linux")]
const CBMEM: &str = "cbmem";
#[cfg(windows)]
const CBMEM: &str = "C:\\Program Files\\crosec\\cbmem";
#[cfg(target_os = "macos")]
const CBMEM: &str = "echo";

//executeable to get system information
#[cfg(any(target_os = "linux", target_os = "macos"))]
const GETSYSINFO: &str = "cat";
#[cfg(windows)]
const GETSYSINFO: &str = "wmic";

// croskbreload
const KEYBOARD: &str = "C:\\Program Files\\crosec\\croskbreload";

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
        // Windows 下动态解析 ectool 路径（优先同目录，其次 Program Files）
        if wanted_program == "ectool" {
            // ponytail: OnceLock 确保只解析一次
            let s = ectool_path();
            return tauri::async_runtime::block_on(async {
                execute(&handle, s, arguments, reply).await
            })
            .unwrap_or_else(|e| e);
        }
    }
    program = match wanted_program {
        #[cfg(not(windows))]
        "ectool" => ECTOOL,
        "cbmem" => CBMEM,
        "wmic" | "cat" => GETSYSINFO,
        "keyboard" => KEYBOARD,
        _ => "echo",
    };
    let output =
        tauri::async_runtime::block_on(async { execute(&handle, program, arguments, reply).await });

    output.unwrap_or_else(|e| e)
}
