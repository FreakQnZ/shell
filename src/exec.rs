use std::ffi::CString;
use nix::sys::wait::{waitpid, WaitStatus};
use nix::unistd::{execve, fork, ForkResult};

pub fn run_cmd(cmd: &str, args: &[String]) {
    let c_command = CString::new(cmd).expect("Failed to convert command to a CString");
    let mut c_args_vec = vec![c_command.clone()];
    for arg in args {
        c_args_vec.push(CString::new(arg.as_str()).expect("Failed to convert arg to a CString"));
    }

    let c_args: Vec<&CString> = c_args_vec.iter().collect();

    match unsafe { fork() } {
        Ok(ForkResult::Parent {child}) => {
            // println!("Parent process, waiting for child {}", child);

            match waitpid(child, None) {
                Ok(WaitStatus::Exited(_pid, _status)) => {
                    // println!("Child {} exited with status {}", pid, status);
                }
                Ok(WaitStatus::Signaled(pid, signal, _)) => {
                    println!("Child {} was killed by signal {:?}", pid, signal);
                }
                Ok(other) => {
                    println!("Child process changed state {:?}", other);
                }
                Err(e) => {
                    eprintln!("Error waiting for child process: {}", e);
                }
            }
        }

        Ok(ForkResult::Child) => {
            // println!("In child process");
            let _ = execve::<&CString, &CString>(&c_command, &c_args, &[]);
            println!("Error executing command");
            // if let Err(e) = execve::<&CString, &CString>(&c_command, &c_args, &[]) {
            //     eprintln!("Error executing command: {}", e);
            // }
            std::process::exit(1)

        }

        Err(e) => {
            println!("Fork failed: {:?}", e);
        }
    }

}