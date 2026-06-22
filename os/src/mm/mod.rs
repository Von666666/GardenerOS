mod heap_allocator;
mod address;
mod frame_allocator;
mod page_table;
mod memory_set;

use address::{VPNRange, StepByOne};
pub use address::{PhysAddr, VirtAddr, PhysPageNum, VirtPageNum};
pub use frame_allocator::{FrameTracker, frame_alloc};
// 关键修改行：在这里增加了 translated_str 和 translated_refmut 的导出
pub use page_table::{PageTableEntry, translated_byte_buffer, translated_str, translated_refmut};
pub use memory_set::{MemorySet, KERNEL_SPACE, MapPermission, remap_test};

pub fn init() {
    heap_allocator::init_heap();
    heap_allocator::heap_test();
    frame_allocator::init_frame_allocator();
    frame_allocator::frame_allocator_test();
    KERNEL_SPACE.exclusive_access().activate();
}