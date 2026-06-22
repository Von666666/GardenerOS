use crate::task::{current_user_token, current_trap_cx, suspend_current_and_run_next, exit_current_and_run_next};
use crate::syscall::syscall;
use crate::timer::set_next_trigger;
use riscv::register::{stvec, scause::{self, Trap, Exception, Interrupt}, stval, sstatus};
use crate::config::{TRAP_CONTEXT, TRAMPOLINE};
use core::arch::asm;
use riscv::register::mtvec::TrapMode;

pub fn init() { set_kernel_trap_entry(); }

fn set_kernel_trap_entry() {
    unsafe { stvec::write(trap_from_kernel as *const () as usize, TrapMode::Direct); }
}

fn set_user_trap_entry() {
    unsafe { stvec::write(TRAMPOLINE as *const () as usize, TrapMode::Direct); }
}

#[no_mangle]
pub fn trap_handler() -> ! {
    set_kernel_trap_entry();
    let cx = current_trap_cx();
    let scause = scause::read();
    let stval = stval::read();
    match scause.cause() {
        Trap::Exception(Exception::UserEnvCall) => {
            let mut cx = current_trap_cx();
            cx.sepc += 4;
            let result = syscall(cx.x[17], [cx.x[10], cx.x[11], cx.x[12]]);
            cx = current_trap_cx(); // 关键修正：重新获取！
            cx.x[10] = result as usize;
        }
        Trap::Exception(Exception::StoreFault) | Trap::Exception(Exception::StorePageFault) => {
            println!("[kernel] PageFault in application, bad addr = {:#x}, bad instruction = {:#x}, core dumped.", stval, cx.sepc);
            exit_current_and_run_next(-2);
        }
        Trap::Exception(Exception::IllegalInstruction) => {
            println!("[kernel] IllegalInstruction in application, core dumped.");
            exit_current_and_run_next(-2);
        }
        Trap::Interrupt(Interrupt::SupervisorTimer) => {
            set_next_trigger();
            suspend_current_and_run_next();
        }
        _ => panic!("Unsupported trap {:?}, stval = {:#x}!", scause.cause(), stval),
    }
    trap_return();
}

#[no_mangle]
pub fn trap_return() -> ! {
    set_user_trap_entry();
    let trap_cx_ptr = TRAP_CONTEXT;
    let user_satp = current_user_token();
    extern "C" {
        fn __alltraps();
        fn __restore();
    }
    let restore_va = __restore as *const () as usize - __alltraps as *const () as usize + TRAMPOLINE;
    unsafe {
        asm!(
            "fence.i",
            "jr {restore_va}",
            restore_va = in(reg) restore_va,
            in("a0") trap_cx_ptr,
            in("a1") user_satp,
            options(noreturn)
        );
    }
}

#[no_mangle]
pub fn trap_from_kernel() -> ! {
    panic!("a trap from kernel!");
}