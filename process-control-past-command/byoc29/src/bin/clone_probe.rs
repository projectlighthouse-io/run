// Probe: nix::sched::clone — child created directly in the namespace.
use nix::sched::{clone, CloneFlags};
use nix::sys::wait::waitpid;
use nix::unistd::getpid;

fn main() {
    let mut stack = vec![0u8; 1024 * 1024];

    let cb = Box::new(|| {
        // Already inside the new UTS namespace: no unshare needed.
        let ns = std::fs::read_link("/proc/self/ns/uts").unwrap();
        println!("child pid {} utsns {}", getpid(), ns.display());
        0
    });

    let parent_ns = std::fs::read_link("/proc/self/ns/uts").unwrap();
    println!("parent pid {} utsns {}", getpid(), parent_ns.display());

    let child = unsafe {
        clone(
            cb,
            &mut stack,
            CloneFlags::CLONE_NEWUTS,
            Some(libc::SIGCHLD),
        )
    }
    .expect("clone");

    println!("waitpid: {:?}", waitpid(child, None).unwrap());
}
