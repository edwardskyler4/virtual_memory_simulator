mod address;
mod memory;
mod page_table;
mod stats;
mod virtual_memory;

use address::VirtualAddress;
use virtual_memory::VirtualMemory;

fn main() {
    let mut memory = VirtualMemory::new(2);

    let first_page = VirtualAddress::new(0);
    let second_page = VirtualAddress::new(256);
    let third_page = VirtualAddress::new(512);

    memory.write(&first_page, 10).unwrap();
    memory.write(&second_page, 20).unwrap();

    memory.read(&first_page).unwrap();
    memory.read(&second_page).unwrap();

    memory.read(&third_page).unwrap();

    let statistics = memory.statistics();

    println!("Total accesses: {}", statistics.total_accesses());
    println!("Page hits: {}", statistics.page_hits());
    println!("Page faults: {}", statistics.page_faults());
    println!("Evictions: {}", statistics.evictions());
}
