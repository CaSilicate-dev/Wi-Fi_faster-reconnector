use serde::Deserialize;

#[derive(Deserialize)]
pub struct AppConfig {
    pub address: String,
    pub reconnect_command: String,
    pub max_fault: i32,
    pub cd_ms: i32,
    pub interval_ms: i32,
}

pub struct FaultCounter {
    count: i32,
}
impl FaultCounter {
    pub fn new(count: i32) -> Self {
        Self { count }
    }

    pub fn increment(&mut self) {
        self.count += 1;
    }

    pub fn decrement(&mut self) {
        if !((self.count - 1) < 0) {
            self.count -= 1;
        }
    }

    pub fn count(&self) -> i32 {
        self.count
    }

    pub fn set_count(&mut self, count: i32) {
        self.count = count;
    }
}
