use nix::{sys::ptrace::{self, attach}, unistd::Pid};

pub struct Process {
    pid: Pid,
}

impl Process {
    fn new(pid: Pid) -> Self {
        Self { pid }
    }

    fn pid(&self) -> Pid {
        self.pid
    }
    
    fn attach(pid_arg: &str) -> Result<Process, String> {
        let pid = pid_arg
            .parse::<i32>()
            .map_err(|_|"Invalid PID: not a valid number")?;
        if pid < 0 {
            return Err(String::from("Invalid PID: must be positive"))
        }
        attach(Pid::from_raw(pid))
            .map_err(|e|format!("Failed to attach: {}", e))?;

        let process = Process::new(Pid::from_raw(pid));
        
        Ok(process)
    }
}
