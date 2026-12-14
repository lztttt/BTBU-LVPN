use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::ptr::null_mut;

use crate::winapi::*;

pub const VPN_NAME: &str = "BTBU_LVPN";
pub const DEFAULT_SERVER: &str = "lvpn.btbu.edu.cn";
pub const VPN_PSK: &str = "BTBU";
pub const SELF_SERVICE_URL: &str = "https://self.btbu.edu.cn";
pub const GITHUB_URL: &str = "https://github.com/lztttt/BTBU-LVPN";
const RUN_REG_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_REG_NAME: &str = "BTBU_LVPN";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug)]
pub struct Config {
    pub username: String,
    pub password: String,
    pub server: String,
    pub auto_connect: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            username: String::new(),
            password: String::new(),
            server: DEFAULT_SERVER.to_string(),
            auto_connect: false,
        }
    }
}

pub fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn config_path() -> PathBuf {
    home_dir().join(".btbu_lvpn.json")
}

pub fn log_path() -> PathBuf {
    home_dir().join(".btbu_lvpn.log")
}

pub fn write_log(msg: &str) {
    let p = log_path();
    if let Ok(meta) = fs::metadata(&p) {
        if meta.len() > 32768 {
            if let Ok(content) = fs::read_to_string(&p) {
                let lines: Vec<&str> = content.lines().collect();
                let tail = if lines.len() > 100 {
                    &lines[lines.len() - 100..]
                } else {
                    &lines[..]
                };
                let _ = fs::write(&p, format!("{}\n", tail.join("\n")));
            }
        }
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&p) {
        let _ = writeln!(f, "[btbu-lvpn] {msg}");
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn extract_json_str(src: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let pos = src.find(&pat)?;
    let rest = &src[pos + pat.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = after[1..].chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => out.push(other),
            }
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}

fn extract_json_bool(src: &str, key: &str) -> Option<bool> {
    let pat = format!("\"{key}\"");
    let pos = src.find(&pat)?;
    let rest = &src[pos + pat.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if after.starts_with("true") {
        Some(true)
    } else if after.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

pub fn load_config() -> Config {
    let Ok(text) = fs::read_to_string(config_path()) else {
        return Config::default();
    };
    let username = extract_json_str(&text, "username").unwrap_or_default();
    let enc_pw = extract_json_str(&text, "password_dpapi").unwrap_or_default();
    let password = if enc_pw.is_empty() {
        String::new()
    } else {
        dpapi_unprotect(&enc_pw).unwrap_or_default()
    };
    let server = extract_json_str(&text, "server")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_SERVER.to_string());
    let auto_connect = extract_json_bool(&text, "auto_connect").unwrap_or(false);
    Config {
        username,
        password,
        server,
        auto_connect,
    }
}

pub fn save_config(cfg: &Config) -> Result<(), String> {
    let enc = if cfg.password.is_empty() {
        String::new()
    } else {
        dpapi_protect(&cfg.password)?
    };
    let server = if cfg.server.trim().is_empty() {
        DEFAULT_SERVER
    } else {
        cfg.server.trim()
    };
    let body = format!(
        "{{\n  \"username\": \"{}\",\n  \"password_dpapi\": \"{}\",\n  \"server\": \"{}\",\n  \"auto_connect\": {}\n}}\n",
        json_escape(cfg.username.trim()),
        json_escape(&enc),
        json_escape(server),
        cfg.auto_connect
    );
    fs::write(config_path(), body).map_err(|e| e.to_string())
}

pub fn is_autostart_enabled() -> bool {
    unsafe {
        let sub = to_wide(RUN_REG_PATH);
        let name = to_wide(RUN_REG_NAME);
        let mut hkey: HKEY = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut hkey) == 0 {
            let mut sz: DWORD = 0;
            let rc = RegQueryValueExW(hkey, name.as_ptr(), null_mut(), null_mut(), null_mut(), &mut sz);
            RegCloseKey(hkey);
            return rc == 0 && sz > 2;
        }
    }
    false
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    unsafe {
        let sub = to_wide(RUN_REG_PATH);
        let name = to_wide(RUN_REG_NAME);
        let mut hkey: HKEY = 0;
        let rc = RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_SET_VALUE, &mut hkey);
        if rc != 0 {
            return Err(format!("RegOpenKeyExW failed: {rc}"));
        }
        let res = if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let cmd = format!("\"{}\" --tray", exe.display());
            let wide = to_wide(&cmd);
            RegSetValueExW(
                hkey,
                name.as_ptr(),
                0,
                REG_SZ,
                wide.as_ptr() as *const BYTE,
                (wide.len() * 2) as DWORD,
            )
        } else {
            let r = RegDeleteValueW(hkey, name.as_ptr());
            if r == 2 { 0 } else { r }
        };
        RegCloseKey(hkey);
        if res == 0 {
            Ok(())
        } else {
            Err(format!("RegSet/Delete failed: {res}"))
        }
    }
}

pub fn run_cmd(program: &str, args: &[&str]) -> (i32, String) {
    let out = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) => {
            let code = o.status.code().unwrap_or(-1);
            let mut raw = o.stdout;
            raw.extend_from_slice(&o.stderr);
            let text = acp_to_string(&raw).trim().to_string();
            (code, text)
        }
        Err(e) => (-1, format!("执行失败: {e}")),
    }
}

pub fn run_powershell(script: &str) -> (i32, String) {
    run_cmd(
        "powershell",
        &["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script],
    )
}

pub fn get_vpn_connect_duration_sec() -> Option<f64> {
    unsafe {
        let mut buf: [RASCONNW; 8] = std::mem::zeroed();
        buf[0].dwSize = std::mem::size_of::<RASCONNW>() as DWORD;
        let mut cb = std::mem::size_of_val(&buf) as DWORD;
        let mut cnt: DWORD = 0;
        if RasEnumConnectionsW(buf.as_mut_ptr(), &mut cb, &mut cnt) != 0 {
            return None;
        }
        for i in 0..(cnt as usize).min(8) {
            let name = from_wide_buf(&buf[i].szEntryName);
            if name.eq_ignore_ascii_case(VPN_NAME) {
                let mut stats: RAS_STATS = std::mem::zeroed();
                stats.dwSize = std::mem::size_of::<RAS_STATS>() as DWORD;
                if RasGetConnectionStatistics(buf[i].hrasconn, &mut stats) == 0 {
                    return Some(stats.dwConnectDuration as f64 / 1000.0);
                }
                return Some(0.0);
            }
        }
    }
    None
}

pub fn is_connected() -> bool {
    if get_vpn_connect_duration_sec().is_some() {
        return true;
    }
    let (code, out) = run_cmd("rasdial", &[]);
    if code == 0 && out.to_ascii_lowercase().contains(&VPN_NAME.to_ascii_lowercase()) {
        return true;
    }
    let ps = format!(
        "(Get-VpnConnection -Name \"{VPN_NAME}\" -ErrorAction SilentlyContinue).ConnectionStatus -eq 'Connected'"
    );
    let (c2, o2) = run_powershell(&ps);
    c2 == 0 && o2.trim().eq_ignore_ascii_case("true")
}

pub fn ensure_vpn_profile(server: &str) -> Result<(), String> {
    let pbk = home_dir().join(r"AppData\Roaming\Microsoft\Network\Connections\Pbk\rasphone.pbk");
    if let Ok(text) = fs::read_to_string(&pbk) {
        let sec = format!("[{VPN_NAME}]");
        if let Some(pos) = text.find(&sec) {
            let rest = &text[pos + sec.len()..];
            let block = rest.split("\n[").next().unwrap_or(rest);
            if block.contains(&format!("PhoneNumber={server}")) {
                return Ok(());
            }
        }
    }

    let ps_get = format!(
        "Get-VpnConnection -Name \"{VPN_NAME}\" -ErrorAction SilentlyContinue | Select-Object -ExpandProperty ServerAddress"
    );
    let (code, out) = run_powershell(&ps_get);
    if code == 0 && !out.trim().is_empty() {
        if out.trim().eq_ignore_ascii_case(server.trim()) {
            return Ok(());
        }
        let ps_set = format!(
            "Set-VpnConnection -Name \"{VPN_NAME}\" -ServerAddress \"{server}\" -Force"
        );
        let (c2, o2) = run_powershell(&ps_set);
        return if c2 == 0 { Ok(()) } else { Err(o2) };
    }

    let ps_create = format!(
        "Add-VpnConnection -Name \"{VPN_NAME}\" -ServerAddress \"{server}\" -TunnelType L2tp -L2tpPsk \"{VPN_PSK}\" -AuthenticationMethod Pap,Chap,MSChapv2 -EncryptionLevel Optional -Force"
    );
    let (c3, o3) = run_powershell(&ps_create);
    if c3 == 0 { Ok(()) } else { Err(o3) }
}

pub fn disconnect_vpn() -> (bool, String) {
    let (code, out) = run_cmd("rasdial", &[VPN_NAME, "/disconnect"]);
    (code == 0, out)
}

pub fn short_ras_error(out: &str) -> String {
    if out.contains("868") || out.contains("800") || out.contains("678") {
        return "无法访问 LVPN 服务器，请检查网络或确认是否已连接校园网".into();
    }
    if out.contains("809") {
        return "错误 809：NAT 穿透受限，需设置 PolicyAgent 注册表并重启".into();
    }
    if out.contains("789") {
        return "错误 789：L2TP/IPsec 协商失败（端口受限或服务未启动）".into();
    }
    if out.contains("691") {
        return "错误 691：账号、密码或验证码错误".into();
    }
    out.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("连接失败")
        .chars()
        .take(48)
        .collect()
}
