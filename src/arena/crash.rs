//! Crash reports from the real game loop. A panic there writes the panic, a backtrace and the
//! last state report (the debug dump's text, kept from up to a second before) to
//! `<home>/<game>/crash-<time>.txt`, then ends the program, so a crash met in hand testing
//! leaves its evidence behind.
use std::sync::Mutex;

static STATE: Mutex<String> = Mutex::new(String::new());

/// Set the panic hook. The default hook still prints the panic to the terminal.
pub fn install() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let backtrace = std::backtrace::Backtrace::force_capture();
        // `try_lock`: the panic may have come while the state was being kept.
        let state = match STATE.try_lock() {
            Ok(state) if !state.is_empty() => state.clone(),
            _ => "(none kept yet)".to_owned(),
        };
        let thread = std::thread::current();
        let text = format!(
            "ArenaVM {} crashed in thread {}: {info}\n\nbacktrace:\n{backtrace}\n\nstate report, from up to a second before:\n{state}\n",
            env!("CARGO_PKG_VERSION"),
            thread.name().unwrap_or("unnamed"),
        );
        match write(&text) {
            Ok(path) => eprintln!("Crash report saved: {}", path.display()),
            Err(error) => eprintln!("Crash report failed: {error:#}"),
        }
        default(info);
        // The game loop runs on the main thread inside the window's callbacks, which can't be
        // unwound through; end here rather than abort.
        if thread.name() == Some("main") {
            std::process::exit(101);
        }
    }));
}

/// Keep this state report for a crash report.
pub fn keep(text: String) {
    if let Ok(mut state) = STATE.lock() {
        *state = text;
    }
}

fn write(text: &str) -> anyhow::Result<std::path::PathBuf> {
    let dir = crate::arena::script::savestate::home().join(crate::games::active().slug);
    std::fs::create_dir_all(&dir)?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let path = dir.join(format!("crash-{stamp}.txt"));
    std::fs::write(&path, text)?;
    Ok(path)
}
