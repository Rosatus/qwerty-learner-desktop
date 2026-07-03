// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;

use tauri::{LogicalSize, Manager, Size};

const DEFAULT_WIDTH: f64 = 520.0;
const DEFAULT_HEIGHT: f64 = 460.0;
const MIN_WIDTH: f64 = 360.0;
const MIN_HEIGHT: f64 = 300.0;
const MAX_WIDTH: f64 = 1920.0;
const MAX_HEIGHT: f64 = 1200.0;

#[derive(Debug, Clone, Copy)]
struct DesktopOptions {
    width: f64,
    height: f64,
    tui: bool,
    always_on_top: bool,
}

impl Default for DesktopOptions {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            tui: true,
            always_on_top: false,
        }
    }
}

impl DesktopOptions {
    fn from_args(args: impl IntoIterator<Item = String>) -> Self {
        let mut options = Self::default();
        let mut args = args.into_iter().peekable();

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--width" | "-w" => {
                    if let Some(value) = args.next() {
                        if let Some(width) = parse_dimension(&value, MIN_WIDTH, MAX_WIDTH) {
                            options.width = width;
                        }
                    }
                }
                "--height" | "-h" => {
                    if let Some(value) = args.next() {
                        if let Some(height) = parse_dimension(&value, MIN_HEIGHT, MAX_HEIGHT) {
                            options.height = height;
                        }
                    }
                }
                "--size" | "-s" => {
                    if let Some(value) = args.next() {
                        if let Some((width, height)) = parse_size(&value) {
                            options.width = width;
                            options.height = height;
                        }
                    }
                }
                "--no-tui" => {
                    options.tui = false;
                }
                "--tui" => {
                    options.tui = true;
                }
                "--always-on-top" => {
                    options.always_on_top = true;
                }
                "--normal-window" => {
                    options.always_on_top = false;
                }
                value if value.starts_with("--width=") => {
                    if let Some(width) = parse_dimension(&value[8..], MIN_WIDTH, MAX_WIDTH) {
                        options.width = width;
                    }
                }
                value if value.starts_with("--height=") => {
                    if let Some(height) = parse_dimension(&value[9..], MIN_HEIGHT, MAX_HEIGHT) {
                        options.height = height;
                    }
                }
                value if value.starts_with("--size=") => {
                    if let Some((width, height)) = parse_size(&value[7..]) {
                        options.width = width;
                        options.height = height;
                    }
                }
                _ => {}
            }
        }

        options
    }
}

fn parse_dimension(value: &str, min: f64, max: f64) -> Option<f64> {
    value
        .trim()
        .parse::<f64>()
        .ok()
        .map(|value| value.clamp(min, max))
}

fn parse_size(value: &str) -> Option<(f64, f64)> {
    let normalized = value.trim().replace('X', "x").replace(',', "x");
    let (width, height) = normalized.split_once('x')?;
    Some((
        parse_dimension(width, MIN_WIDTH, MAX_WIDTH)?,
        parse_dimension(height, MIN_HEIGHT, MAX_HEIGHT)?,
    ))
}

fn boot_script(options: DesktopOptions) -> String {
    let tui_value = if options.tui { "true" } else { "false" };
    format!(
        r#"
      (() => {{
        const tuiValue = '{tui_value}';
        if (tuiValue === 'false' || localStorage.getItem('isTuiModeAtom') === null) {{
          localStorage.setItem('isTuiModeAtom', tuiValue);
        }}
      }})();
    "#
    )
}

fn main() {
    let options = DesktopOptions::from_args(env::args().skip(1));

    tauri::Builder::default()
        .setup(move |app| {
            if let Some(window) = app.get_webview_window("main") {
                window.set_size(Size::Logical(LogicalSize {
                    width: options.width,
                    height: options.height,
                }))?;
                window.center()?;
                window.set_always_on_top(options.always_on_top)?;
                window.eval(boot_script(options))?;
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn parses_size_argument() {
        let options = DesktopOptions::from_args(args(&["--size", "640x360"]));
        assert_eq!(options.width, 640.0);
        assert_eq!(options.height, 360.0);
    }

    #[test]
    fn parses_named_dimensions_and_flags() {
        let options = DesktopOptions::from_args(args(&[
            "--width=700",
            "--height",
            "500",
            "--no-tui",
            "--always-on-top",
        ]));

        assert_eq!(options.width, 700.0);
        assert_eq!(options.height, 500.0);
        assert!(!options.tui);
        assert!(options.always_on_top);
    }

    #[test]
    fn clamps_tiny_windows_to_usable_size() {
        let options = DesktopOptions::from_args(args(&["--size", "1x2"]));
        assert_eq!(options.width, MIN_WIDTH);
        assert_eq!(options.height, MIN_HEIGHT);
    }
}
