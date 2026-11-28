//! Pershing Mod Manager.
//!
//! Placeholder entry point that proves the toolchain builds and tests on every
//! platform.

fn main() {
    println!("{}", banner());
}

fn banner() -> String {
    format!(
        "{} {} ({}-{})",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
}

#[cfg(test)]
mod tests {
    use super::banner;

    #[test]
    fn banner_names_the_crate_and_platform() {
        let text = banner();
        assert!(text.starts_with(env!("CARGO_PKG_NAME")));
        assert!(text.contains(std::env::consts::OS));
    }
}
