use crate::metrics::HealthReport;

pub struct App {
    pub report: HealthReport,
    pub current_tab: usize,
}

impl App {
    pub fn new(report: HealthReport) -> Self {
        Self {
            report,
            current_tab: 0,
        }
    }

    pub fn next_tab(&mut self) {
        self.current_tab = (self.current_tab + 1) % 4;
    }

    pub fn prev_tab(&mut self) {
        if self.current_tab == 0 {
            self.current_tab = 3;
        } else {
            self.current_tab -= 1;
        }
    }
}
