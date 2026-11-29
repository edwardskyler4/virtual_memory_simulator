use std::collections::VecDeque;

use crate::address::VirtualAddress;
use crate::memory::PhysicalMemory;
use crate::page_table::PageTable;
use crate::stats::Statistics;

pub struct VirtualMemory {
    physical_memory: PhysicalMemory,
    page_table: PageTable,
    loaded_pages: VecDeque<usize>,
    statistics: Statistics,
}

impl VirtualMemory {
    pub fn new(frame_count: usize) -> Self {
        Self {
            physical_memory: PhysicalMemory::new(frame_count),
            page_table: PageTable::new(),
            loaded_pages: VecDeque::new(),
            statistics: Statistics::new(),
        }
    }

    fn handle_page_fault(&mut self, virtual_page: usize) -> Result<usize, String> {
        self.statistics.record_page_fault();

        let frame_number = match self.physical_memory.allocate_frame() {
            Ok(frame_number) => frame_number,
            Err(_) => {
                let evicted_page = self
                    .loaded_pages
                    .pop_front()
                    .ok_or_else(|| String::from("Cannot evict: no pages are loaded"))?;

                let evicted_frame = self.page_table.unmap_page(evicted_page).ok_or_else(|| {
                    format!("Page {evicted_page} was missing from the page table")
                })?;

                self.physical_memory.free_frame(evicted_frame)?;
                self.statistics.record_eviction();

                self.physical_memory.allocate_frame()?
            }
        };

        self.page_table.map_page(virtual_page, frame_number);
        self.loaded_pages.push_back(virtual_page);

        Ok(frame_number)
    }

    pub fn translate(
        &mut self,
        virtual_address: &VirtualAddress,
    ) -> Result<(usize, usize), String> {
        let virtual_page = virtual_address.page_number();
        let offset = virtual_address.offset();

        let frame_number = match self.page_table.lookup(virtual_page) {
            Some(frame_number) => {
                self.statistics.record_hit();
                frame_number
            }
            None => self.handle_page_fault(virtual_page)?,
        };

        Ok((frame_number, offset))
    }

    pub fn read(&mut self, virtual_address: &VirtualAddress) -> Result<u8, String> {
        self.statistics.record_access();

        let (frame_number, offset) = self.translate(virtual_address)?;

        self.physical_memory.read(frame_number, offset)
    }

    pub fn write(&mut self, virtual_address: &VirtualAddress, value: u8) -> Result<(), String> {
        self.statistics.record_access();

        let (frame_number, offset) = self.translate(virtual_address)?;

        self.physical_memory.write(frame_number, offset, value)
    }

    pub fn statistics(&self) -> &Statistics {
        &self.statistics
    }
}
