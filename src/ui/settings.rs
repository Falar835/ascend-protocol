use mod_api::{ClientHost, ConfigPath};
use std::sync::atomic::{AtomicU32, Ordering};

const FILE: &str = "ascend_protocol-ui.txt";
const DEFAULT: u32 = 100;
const SMALLEST: u32 = 40;
const LARGEST: u32 = 130;
const STEP: u32 = 10;

pub struct Settings {
    percent: AtomicU32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { percent: AtomicU32::new(DEFAULT) }
    }
}

impl Settings {
    // --------- size of the whole UI ---------

    pub fn percent(&self) -> u32 {
        self.percent.load(Ordering::Relaxed)
    }

    pub fn can_shrink(&self) -> bool {
        self.percent() > SMALLEST
    }

    pub fn can_grow(&self) -> bool {
        self.percent() < LARGEST
    }

    pub fn shrink(&self, host: &dyn ClientHost) {
        self.change(host, self.percent() - STEP);
    }

    pub fn grow(&self, host: &dyn ClientHost) {
        self.change(host, self.percent() + STEP);
    }

    fn change(&self, host: &dyn ClientHost, percent: u32) {
        self.percent.store(percent.clamp(SMALLEST, LARGEST), Ordering::Relaxed);
        self.save(host);
    }

    // --------- file ---------

    pub fn load(&self, host: &dyn ClientHost) {
        let saved = read_file(host, FILE).and_then(|text| text.trim().parse::<u32>().ok());
        if let Some(percent) = saved {
            self.percent.store(percent.clamp(SMALLEST, LARGEST), Ordering::Relaxed);
        }
    }

    fn save(&self, host: &dyn ClientHost) {
        write_file(host, FILE, &self.percent().to_string());
    }
}

pub fn read_file(host: &dyn ClientHost, name: &str) -> Option<String> {
    let path = ConfigPath::new(name).ok()?;
    String::from_utf8(host.config_files().read(&path).ok()?).ok()
}

pub fn write_file(host: &dyn ClientHost, name: &str, text: &str) {
    if let Ok(path) = ConfigPath::new(name) {
        let _ = host.config_files().write(&path, text.as_bytes());
    }
}
