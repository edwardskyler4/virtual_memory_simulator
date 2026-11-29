use std::collections::HashMap;

pub struct PageTable {
    mappings: HashMap<usize, usize>,
}

impl PageTable {
    pub fn new() -> Self {
        Self {
            mappings: HashMap::new(),
        }
    }

    pub fn map_page(&mut self, virtual_page: usize, frame_number: usize) {
        self.mappings.insert(virtual_page, frame_number);
    }

    pub fn lookup(&self, virtual_page: usize) -> Option<usize> {
        self.mappings.get(&virtual_page).copied()
    }

    pub fn unmap_page(&mut self, virtual_page: usize) -> Option<usize> {
        self.mappings.remove(&virtual_page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_virtual_page_to_physical_frame() {
        let mut page_table = PageTable::new();

        page_table.map_page(3, 1);

        assert_eq!(page_table.lookup(3), Some(1));
    }

    #[test]
    fn unmapped_page_returns_none() {
        let page_table = PageTable::new();

        assert_eq!(page_table.lookup(3), None);
    }

    #[test]
    fn removes_mapping() {
        let mut page_table = PageTable::new();

        page_table.map_page(3, 1);

        assert_eq!(page_table.unmap_page(3), Some(1));
        assert_eq!(page_table.lookup(3), None);
    }
}
