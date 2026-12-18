#![windows_subsystem = "windows"]

use homeopathy::server::run_gui_server;

fn is_test_mode() -> bool {
    matches!(
        std::env::var("HOMEOPATHY_TEST_MODE").as_deref(),
        Ok("1" | "true" | "TRUE")
    ) || matches!(
        std::env::var("GUI_TEST_MODE").as_deref(),
        Ok("1" | "true" | "TRUE")
    )
}

fn main() {
    let _ = run_gui_server(is_test_mode());
}
