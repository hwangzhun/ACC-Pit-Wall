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
            "update-public.pem",
            "client/Cargo.toml",
            "client/src",
        ] {
            println!("cargo:rerun-if-changed={}", root.join(item).display());
        }
        println!("cargo:rerun-if-env-changed=PITWALL_AGENT_TARGET_DIR");
        let output = env::var_os("PITWALL_AGENT_TARGET_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("target"));
        // Release packaging has already built and signed these exact bytes.
        // A second PE link may change even the timestamp and invalidate the signature.
        println!("cargo:rerun-if-env-changed=PITWALL_PREBUILT_AGENT");
        let prebuilt = env::var("PITWALL_PREBUILT_AGENT").as_deref() == Ok("1");
        if !prebuilt {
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
        }
        let exe = output.join(target).join("release/ACCPitWallAgent.exe");
        println!("cargo:rerun-if-changed={}", exe.display());
        println!("cargo:rustc-env=PITWALL_AGENT_EXE={}", exe.display());
        let signature = exe.with_extension("exe.sig");
        println!("cargo:rerun-if-changed={}", signature.display());
        let bytes = if prebuilt {
            let bytes = std::fs::read(signature).expect("missing Agent release signature");
            assert_eq!(bytes.len(), 64, "invalid Agent release signature");
            bytes
        } else {
            Vec::new()
        };
        if bytes.len() != 64 {
            println!("cargo:warning=Agent release signature missing, remote upgrades disabled");
        }
        std::fs::write(
            PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("agent.sig"),
            bytes,
        )
        .unwrap();
    }
    tauri_build::build()
}
