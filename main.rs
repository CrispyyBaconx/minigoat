mod gotify;
mod setup;
mod types;
mod utils;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    #[cfg(not(any(windows, target_os = "linux")))]
    compile_error!("Unsupported target OS: only Windows and Linux are supported");

    Ok(())
}
