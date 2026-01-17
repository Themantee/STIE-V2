mod config;
mod ws;
mod trigger;
mod decode;
mod mev;
mod storage;

use anyhow::Result;
use config::Config;
use storage::Store;

#[tokio::main]
async fn main() -> Result<()> {
    let cfg = Config::load();
    let store = Store::open("stie.db")?;

    ws::start(cfg, store).await?;
    Ok(())
}
