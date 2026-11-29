#[derive(Debug, Default, PartialEq, Eq)]
pub struct Statistics {
    total_accesses: usize,
    page_hits: usize,
    page_faults: usize,
    evictions: usize,
}

impl Statistics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_access(&mut self) {
        self.total_accesses += 1;
    }

    pub fn record_hit(&mut self) {
        self.page_hits += 1;
    }

    pub fn record_page_fault(&mut self) {
        self.page_faults += 1;
    }

    pub fn record_eviction(&mut self) {
        self.evictions += 1;
    }

    pub fn total_accesses(&self) -> usize {
        self.total_accesses
    }

    pub fn page_hits(&self) -> usize {
        self.page_hits
    }

    pub fn page_faults(&self) -> usize {
        self.page_faults
    }

    pub fn evictions(&self) -> usize {
        self.evictions
    }
}
