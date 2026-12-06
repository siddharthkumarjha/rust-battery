use std::{env, path::Path};

fn building_in_termux() -> bool {
    if !env::var("HOST").is_ok_and(|host| host.contains("android")) {
        return false;
    }

    env::var_os("TERMUX_VERSION").is_some()
        || env::var("PREFIX").is_ok_and(|prefix_path| prefix_path.contains("/com.termux/"))
        || Path::new("/data/data/com.termux/files/usr").is_dir()
}

fn main() {
    println!("cargo:rustc-check-cfg=cfg(termux)");
    println!("cargo:rerun-if-env-changed=TERMUX_VERSION");
    println!("cargo:rerun-if-env-changed=PREFIX");

    match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") | Ok("ios") => {
            println!("cargo:rustc-link-lib=framework=IOKit");
        }
        Ok("android") if env::var_os("CARGO_FEATURE_TERMUX").is_some() || building_in_termux() => {
            println!("cargo:rustc-cfg=termux");
        }
        Ok(other) if env::var_os("CARGO_FEATURE_TERMUX").is_some() => {
            println!("cargo:warning=feature `termux` ignored: target_os is {other}, not `android`");
        }
        _ => {}
    }
}
