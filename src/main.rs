use std::{env, process};

use debugger::utils::process::attach;
use nix::{sys::wait::waitpid, unistd::Pid};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        eprintln!("No process id/binary path found");
        process::exit(1);
    }
    let pid = attach(args);
    let pid  = match pid {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        },
    };
    let wait_res = waitpid(Pid::from_raw(pid), None);
    match wait_res {
        Ok(_) => {},
        Err(e) => {
            eprintln!("Wait Pid failed: {}", e);
            process::exit(1);
        }
    };
}


