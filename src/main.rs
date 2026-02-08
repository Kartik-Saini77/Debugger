use std::{env, process};

use debugger::utils::attach::attach;
use nix::{
    sys::wait::{WaitStatus, waitpid},
    unistd::Pid,
};
use rustyline::{DefaultEditor, error::ReadlineError};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        eprintln!("No process id/binary path found");
        process::exit(1);
    }
    let pid = attach(args);
    let pid = match pid {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    };
    let wait_res = waitpid(Pid::from_raw(pid), None);
    match wait_res {
        Ok(WaitStatus::Stopped(child_pid, status)) => {
            println!("Process {} stopped by signal {:?}", child_pid, status);
            debug(pid);
        }
        Ok(status) => {
            println!("Unexpected status: {:?}", status);
            process::exit(1);
        }
        Err(e) => {
            eprintln!("Wait Pid failed: {}", e);
            process::exit(1);
        }
    };
}

fn debug(_pid: i32) {
    let mut rl = DefaultEditor::new().unwrap();
    if let Err(e) = rl.load_history(".history") {
        eprintln!("Error while loading history: {}", e);
    }
    loop {
        let readline = rl.readline("debug>> ");
        match readline {
            Ok(line) => {
                if !line.is_empty() {
                    let _ = rl.add_history_entry(line.as_str());
                }
            }
            Err(ReadlineError::Interrupted) => {
                //  Ctrl + C
                println!("^C");
                continue;
            }
            Err(ReadlineError::Eof) => {
                //  Ctrl + D
                println!("Exiting debugger");
                break;
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                break;
            }
        }
    }
    let _ = rl.save_history(".history");
}
