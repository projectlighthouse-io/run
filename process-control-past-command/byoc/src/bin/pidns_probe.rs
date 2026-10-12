// Probe: unshare(CLONE_NEWPID) does not move the caller. It moves its children.
use nix::sched::{unshare, CloneFlags};
use nix::sys::wait::waitpid;
use nix::unistd::{fork, getpid, ForkResult};

fn ns(what: &str) -> String {
    std::fs::read_link(format!("/proc/self/ns/{what}"))
        .map(|p| p.display().to_string())
        .unwrap_or_else(|e| e.to_string())
}

fn main() {
    println!("parent pid before unshare : {}", getpid());
    println!("parent pidns before       : {}", ns("pid"));
    println!("parent utsns before       : {}", ns("uts"));

    unshare(CloneFlags::CLONE_NEWPID | CloneFlags::CLONE_NEWUTS).expect("unshare");

    println!("parent pid after unshare  : {}", getpid());
    println!("parent pidns after        : {}   <- unchanged", ns("pid"));
    println!("parent utsns after        : {}   <- changed", ns("uts"));

    match unsafe { fork() }.unwrap() {
        ForkResult::Child => {
            println!("child pid                 : {}", getpid());
            println!("child pidns               : {}", ns("pid"));
            unsafe { libc::_exit(0) };
        }
        ForkResult::Parent { child } => {
            waitpid(child, None).unwrap();
        }
    }
}
