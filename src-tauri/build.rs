use std::{env, path::PathBuf, process::Command};

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../agent");
        let target = env::var("TARGET").unwrap();
        for item in [
            "src",
            "Cargo.lock",
            "Cargo.toml",
            "protocol.rs",
            "client/Cargo.toml",
            "client/src",
        ] {
            println!("cargo:rerun-if-changed={}", root.join(item).display());
        }
        let output = root.join("target");
        let status = Command::new(env::var_os("CARGO").unwrap())
            .current_dir(&root)
            .args([
                "build",
                "--workspace",
                "--release",
                "--locked",
                "--target",
                &target,
                "--target-dir",
            ])
            .arg(&output)
            .env_remove("CARGO_PROFILE_RELEASE_OPT_LEVEL")
            .env_remove("CARGO_PROFILE_RELEASE_STRIP")
            .env_remove("CARGO_ENCODED_RUSTFLAGS")
            .status()
            .expect("build Windows Agent");
        assert!(status.success(), "Windows Agent build failed");
        let exe = output.join(target).join("release/ACCPitWallAgent.exe");
        println!("cargo:rustc-env=PITWALL_AGENT_EXE={}", exe.display());
    }
    tauri_build::build()
}
