use std::path::PathBuf;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardwareInfo {
    pub cpu_brand: String,
    pub os_version: String,
    pub total_ram_mb: u64,
    pub free_ram_mb: u64,
}

pub trait StudioEnv {
    fn today_iso(&self) -> String;
    fn unix_millis(&self) -> u128;
    fn data_dir(&self) -> PathBuf;
    fn hardware_info(&self) -> HardwareInfo;
    fn check_command(&self, program: &str, args: &[&str]) -> bool;
}

pub struct WindowsStudioEnv {
    override_dir: Option<PathBuf>,
}

impl WindowsStudioEnv {
    pub fn new(override_dir: Option<PathBuf>) -> Self {
        Self { override_dir }
    }
}

#[cfg(windows)]
#[repr(C)]
struct SystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[cfg(windows)]
#[repr(C)]
struct MemoryStatusEx {
    length: u32,
    memory_load: u32,
    total_phys: u64,
    avail_phys: u64,
    total_page_file: u64,
    avail_page_file: u64,
    total_virtual: u64,
    avail_virtual: u64,
    avail_extended_virtual: u64,
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(lp_system_time: *mut SystemTime);
    fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
}

impl StudioEnv for WindowsStudioEnv {
    fn today_iso(&self) -> String {
        #[cfg(windows)]
        {
            let mut st = SystemTime {
                year: 0,
                month: 0,
                day_of_week: 0,
                day: 0,
                hour: 0,
                minute: 0,
                second: 0,
                milliseconds: 0,
            };
            unsafe { GetLocalTime(&mut st) };
            if st.year >= 1970 {
                return format!("{:04}-{:02}-{:02}", st.year, st.month, st.day);
            }
        }
        // Fallback using UNIX epoch civil calendar calculation
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        civil_from_days((secs / 86400) as i64)
    }

    fn unix_millis(&self) -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    }

    fn data_dir(&self) -> PathBuf {
        if let Some(dir) = &self.override_dir {
            return dir.clone();
        }
        if let Ok(env_dir) = std::env::var("HOMEOPATHY_DATA_DIR") {
            let trimmed = env_dir.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed);
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("HomeopathyStudio");
        }
        std::env::temp_dir().join("HomeopathyStudio")
    }

    fn hardware_info(&self) -> HardwareInfo {
        let (total_ram_mb, free_ram_mb) = query_ram_mb();
        let cpu_brand = query_reg_sz(
            r"HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0",
            "ProcessorNameString",
        )
        .unwrap_or_else(|| "x86_64 Processor".into());
        let prod = query_reg_sz(
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "ProductName",
        )
        .unwrap_or_else(|| "Windows".into());
        let build = query_reg_sz(
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "CurrentBuild",
        )
        .unwrap_or_default();
        let os_version = if build.is_empty() {
            prod
        } else {
            format!("{prod} (Build {build})")
        };
        HardwareInfo {
            cpu_brand,
            os_version,
            total_ram_mb,
            free_ram_mb,
        }
    }

    fn check_command(&self, program: &str, args: &[&str]) -> bool {
        let mut cmd = Command::new(program);
        cmd.args(args);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.output().map(|o| o.status.success()).unwrap_or(false)
    }
}

fn query_ram_mb() -> (u64, u64) {
    #[cfg(windows)]
    {
        let mut mem = MemoryStatusEx {
            length: std::mem::size_of::<MemoryStatusEx>() as u32,
            memory_load: 0,
            total_phys: 0,
            avail_phys: 0,
            total_page_file: 0,
            avail_page_file: 0,
            total_virtual: 0,
            avail_virtual: 0,
            avail_extended_virtual: 0,
        };
        let ok = unsafe { GlobalMemoryStatusEx(&mut mem) };
        if ok != 0 {
            return (mem.total_phys / (1024 * 1024), mem.avail_phys / (1024 * 1024));
        }
    }
    (0, 0)
}

fn query_reg_sz(key: &str, value_name: &str) -> Option<String> {
    let mut cmd = Command::new("reg.exe");
    cmd.args(["query", key, "/v", value_name]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        if line.contains(value_name) && line.contains("REG_SZ") {
            if let Some(idx) = line.find("REG_SZ") {
                let val = line[idx + 6..].trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

pub fn civil_from_days(days_since_epoch: i64) -> String {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02}")
}
