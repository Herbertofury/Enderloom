//! Noninteractive local adapter for the archived authored Noxviola v1 example.
#![forbid(unsafe_code)]

use enderloom_browser_host::{Capture, Side, Split, SurfaceError, FRAME_SHA256};
use sha2::{Digest, Sha256};
use std::{env, path::Path, process::ExitCode};

const HELP: &str = "enderloom-browser-host capabilities --json\nenderloom-browser-host verify-frame --json FILE\nEnderloom offline acceptance: verify an explicitly supplied authored frame, not a live browser.";

fn replay(path: &Path) -> Result<(), SurfaceError> {
    const WIDTH: usize = 1438;
    const STRIDE: usize = WIDTH * 4;
    const PAGE_BYTES: usize = 960 * 4;
    const WORKSPACE: [u8; 4] = [45, 57, 82, 255];
    const PIXEL_SHA256: &str = "edb158f0f6ba5b9970494045622292eff3aff6f54519875e6eb3237323d0df4f";
    let capture = Capture::open(path)?;
    let mut canvas = vec![0; STRIDE * 640];
    for (side, left) in [(Side::Right, 460), (Side::Left, 960)] {
        let split = Split::new(WIDTH as u32, f64::from(left) / 1420., side)
            .ok_or(SurfaceError::Viewport)?;
        canvas.as_chunks_mut::<4>().0.fill(WORKSPACE);
        split.paint(split.ticket(640)?, &capture, &mut canvas)?;
        let mut digest = Sha256::new();
        for row in canvas.as_chunks::<STRIDE>().0 {
            let (page, untouched) = match side {
                Side::Left => row.split_at(PAGE_BYTES),
                Side::Right => {
                    let (rest, page) = row.split_at(STRIDE - PAGE_BYTES);
                    (page, rest)
                }
            };
            if untouched
                .as_chunks::<4>()
                .0
                .iter()
                .any(|&pixel| pixel != WORKSPACE)
            {
                return Err(SurfaceError::Viewport);
            }
            digest.update(page);
        }
        if format!("{:x}", digest.finalize()) != PIXEL_SHA256 {
            return Err(SurfaceError::UnreviewedFrame);
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--help" || flag == "-h" => println!("{HELP}"),
        [flag] if flag == "--version" => {
            println!("enderloom-browser-host {}", env!("CARGO_PKG_VERSION"))
        }
        [cmd, mode] if cmd == "capabilities" && mode == "--json" => {
            println!(
                r#"{{"schema":"enderloom.browser-host.v1","version":"{}","scope":"retained-fixture-only","producer":"noxviola.host-surface.v1","expected_sha256":"{FRAME_SHA256}","live_browser":false,"authorizes_host_action":false}}"#,
                env!("CARGO_PKG_VERSION")
            );
        }
        [cmd, mode, file] if cmd == "verify-frame" && mode == "--json" => {
            if let Err(error) = replay(Path::new(file)) {
                println!(r#"{{"ok":false,"error":"{error:?}","live_browser":false}}"#);
                return ExitCode::from(1);
            }
            println!(
                r#"{{"ok":true,"scope":"retained-fixture-only","pages_checked":2,"pixels_per_page":614400,"outside_unchanged":true,"live_browser":false,"authorizes_host_action":false}}"#
            );
        }
        _ => {
            println!(r#"{{"ok":false,"error":"Usage","help":"--help"}}"#);
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
