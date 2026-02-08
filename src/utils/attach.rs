use std::{ffi::CString, process};

use nix::{sys::ptrace::{self}, unistd::{ForkResult, execv, fork}};

use crate::debug::process::Process;

pub fn attach(args: Vec<String>) -> Result<Process, String> {
    if args.len() == 3 && args[1] == "-p" {
        //  -p target_pid
        Process::attach(&args[2])
    } else {
        //  Spin up a new process and attach to it
        let program_path = args[1].clone();

        unsafe {
            let fork_res = fork();
            match fork_res {
                Ok(ForkResult::Parent { child }) => {
                    let pid = child.as_raw();
                    Ok(pid)
                },
                Ok(ForkResult::Child) => {
                    let traceme_res = ptrace::traceme();
                    if let Err(e) = traceme_res {
                        eprintln!("Tracing child process failed: {}", e);
                        process::exit(1);
                    }
                    let program_path_c = CString::new(program_path)
                        .expect("CString conversion failed");
                    let exec_args = vec![program_path_c.clone()];
                    let exec_res = execv(&program_path_c, &exec_args);
                    let Err(e) = exec_res;
                    eprintln!("Exec failed: {}", e);
                    process::exit(1);
                },
                Err(e) => Err(format!("Fork failed: {}", e)),
            }
        }
    }
    ()
}
