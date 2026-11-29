pub const PAGE_SIZE: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualAddress {
    value: usize,
}

impl VirtualAddress {
    pub fn new(value: usize) -> Self {
        Self { value }
    }

    pub fn page_number(&self) -> usize {
        self.value / PAGE_SIZE
    }

    pub fn offset(&self) -> usize {
        self.value % PAGE_SIZE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_address_into_page_number_and_offset() {
        let address = VirtualAddress::new(513);

        assert_eq!(address.page_number(), 2);
        assert_eq!(address.offset(), 1);
    }

    #[test]
    fn address_at_page_boundary_has_zero_offset() {
        let address = VirtualAddress::new(512);

        assert_eq!(address.page_number(), 2);
        assert_eq!(address.offset(), 0);
    }
}
