use enderloom_browser_host::{FRAME_BYTES, FRAME_SHA256};
use std::{
    env, fs,
    process::{Command, Output},
};

fn host() -> Command {
    Command::new(env!("CARGO_BIN_EXE_enderloom-browser-host"))
}

fn run_once(mut command: Command, code: i32) -> String {
    let Output {
        status,
        stdout,
        stderr,
    } = command.output().unwrap();
    assert_eq!(status.code(), Some(code));
    assert!(stderr.is_empty());
    let text = String::from_utf8(stdout).unwrap();
    assert_eq!(text.lines().count(), 1);
    text
}

#[test]
fn capabilities_do_not_claim_live_browser_or_provider_authority() {
    let mut c = host();
    c.args(["capabilities", "--json"]);
    let line = run_once(c, 0);
    assert!(line.contains(FRAME_SHA256));
    assert!(line.contains(r#""live_browser":false"#));
    assert!(line.contains(r#""authorizes_host_action":false"#));
    let mut command = host();
    command.args(["verify-frame", "--json", "review-only-marker", "unexpected"]);
    assert_eq!(
        run_once(command, 2).trim(),
        r#"{"ok":false,"error":"Usage","help":"--help"}"#
    );
}

#[test]
fn bad_input_is_unavailable_without_echoing_paths_or_painting() {
    let path = env::temp_dir().join(format!(
        "enderloom-host-{}-offline-test.bin",
        std::process::id()
    ));
    let probe = || {
        let mut command = host();
        command.args(["verify-frame", "--json"]).arg(&path);
        run_once(command, 1)
    };
    let file = fs::File::create_new(&path).unwrap();
    for len in [0, FRAME_BYTES - 1, FRAME_BYTES + 1] {
        file.set_len(len as u64).unwrap();
        assert_eq!(
            probe().trim(),
            r#"{"ok":false,"error":"Size","live_browser":false}"#
        );
    }
    file.set_len(FRAME_BYTES as u64).unwrap();
    assert_eq!(
        probe().trim(),
        r#"{"ok":false,"error":"UnreviewedFrame","live_browser":false}"#
    );
    drop(file);
    fs::remove_file(&path).unwrap();
    assert_eq!(
        probe().trim(),
        r#"{"ok":false,"error":"Read","live_browser":false}"#
    );
}
