use std::{ffi::CString, process};

use nix::{sys::ptrace::{self}, unistd::{ForkResult, Pid, execv, fork}};

pub fn attach(args: Vec<String>) -> Result<i32, String> {
    if args.len() == 3 && args[1] == "-p" {
        //  -p target_pid
        let pid = args[2]
            .parse::<i32>()
            .map_err(|_|"Invalid PID: not a valid number")?;
        if pid < 0 {
            return Err(String::from("Invalid PID: must be positive"))
        }
        ptrace::attach(Pid::from_raw(pid))
            .map_err(|e|format!("Failed to attach: {}", e))?;
        
        Ok(pid)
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
}
