use std::process::ExitCode;

use homeopathy::cli::parse_args;
use homeopathy::system_ops::WindowsStudioEnv;
use homeopathy::workflow::execute_action;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let action = match parse_args(&args) {
        Ok(a) => a,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(2);
        }
    };
    let env = WindowsStudioEnv::new(None);
    match execute_action(action, &env) {
        Ok(code) => ExitCode::from(code.clamp(0, 255) as u8),
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(1)
        }
    }
}
