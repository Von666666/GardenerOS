mod context;
mod switch;
mod task;
mod manager;
mod processor;
mod pid;

use crate::loader::get_app_data_by_name;
use alloc::sync::Arc;
use lazy_static::*;

// 提拔子模块的结构体，供内核其他模块（如 syscall, trap）直接调用
pub use context::TaskContext;
pub use switch::__switch;
pub use task::{TaskControlBlock, TaskStatus};
pub use manager::add_task;
pub use processor::{run_tasks, current_task, current_trap_cx, current_user_token, take_current_task, schedule};
pub use pid::{PidHandle, pid_alloc, KernelStack};

lazy_static! {
    /// 系统的第一个进程：初始进程 initproc
    pub static ref INITPROC: Arc<TaskControlBlock> = Arc::new(
        TaskControlBlock::new(get_app_data_by_name("initproc").unwrap())
    );
}

/// 将初始进程加入到就绪队列中，准备启动系统
pub fn add_initproc() {
    add_task(INITPROC.clone());
}

/// 暂停当前正在运行的进程，将其放回就绪队列，并切换到下一个进程（分时抢占的核心）
pub fn suspend_current_and_run_next() {
    let task = take_current_task().unwrap();
    let mut task_inner = task.inner_exclusive_access();
    let task_cx_ptr = &mut task_inner.task_cx as *mut TaskContext;
    task_inner.task_status = TaskStatus::Ready;
    drop(task_inner);
    
    // 放回队列
    add_task(task);
    // 触发调度，切换上下文
    schedule(task_cx_ptr);
}

/// 退出当前进程（进程主动退出或崩溃），将其标记为僵尸进程（Zombie），并移交子进程给 initproc
pub fn exit_current_and_run_next(exit_code: i32) {
    let task = take_current_task().unwrap();
    let mut inner = task.inner_exclusive_access();
    
    // 改变状态为僵尸进程，等待父进程回收
    inner.task_status = TaskStatus::Zombie;
    inner.exit_code = exit_code;
    
    // 核心逻辑：托孤。把当前进程的所有子进程，全部移交给全局根进程 initproc
    {
        let mut initproc_inner = INITPROC.inner_exclusive_access();
        for child in inner.children.iter() {
            child.inner_exclusive_access().parent = Some(Arc::downgrade(&INITPROC));
            initproc_inner.children.push(child.clone());
        }
    }
    
    inner.children.clear();
    // 立即释放该进程占用的用户态物理内存页
    inner.memory_set.recycle_data_pages();
    drop(inner);
    drop(task);
    
    // CPU 干净地切换到下一个就绪进程，不需要保存当前已死进程的上下文
    let mut _unused = TaskContext::zero_init();
    schedule(&mut _unused as *mut _);
}