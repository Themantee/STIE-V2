use crate::{decode, mev};
use crate::config::Config;
use crate::storage::Store;

pub async fn handle_log(
    raw: String,
    cfg: &Config,
    store: &Store
) -> anyhow::Result<()> {
    let parsed: serde_json::Value = serde_json::from_str(&raw)?;

    if let Some(sig) = parsed["params"]["result"]["signature"].as_str() {
        let tx = decode::decode_transaction(sig).await?;
        if cfg.target_wallets.iter().any(|w| tx.wallets.contains(w)) {
            let label = mev::analyze(&tx);
            store.save(sig, &tx, &label)?;
        }
    }
    Ok(())
}
