// Probe: a lock held by another thread at the instant of the fork is locked
// forever in the child. Same mechanism as malloc's arena lock.
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use nix::sys::signal::{kill, Signal};
use nix::sys::wait::{waitpid, WaitPidFlag, WaitStatus};
use nix::unistd::{fork, ForkResult};

fn main() {
    let lock = Arc::new(Mutex::new(0u32));

    let held = Arc::clone(&lock);
    thread::spawn(move || {
        let _guard = held.lock().unwrap();
        thread::sleep(Duration::from_secs(3600));
    });
    thread::sleep(Duration::from_millis(200));

    match unsafe { fork() }.unwrap() {
        ForkResult::Child => {
            // The child is the *only* thread here. The holder does not exist.
            let _g = lock.lock().unwrap();
            unsafe { libc::_exit(0) };
        }
        ForkResult::Parent { child } => {
            for _ in 0..10 {
                thread::sleep(Duration::from_millis(100));
                match waitpid(child, Some(WaitPidFlag::WNOHANG)).unwrap() {
                    WaitStatus::StillAlive => {}
                    other => {
                        println!("child finished: {other:?}");
                        return;
                    }
                }
            }
            println!("child still alive after 1s: it is blocked on a lock with no owner");
            kill(child, Signal::SIGKILL).unwrap();
            println!("reaped: {:?}", waitpid(child, None).unwrap());
        }
    }
}
