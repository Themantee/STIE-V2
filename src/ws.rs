use crate::{config::Config, trigger};
use crate::storage::Store;
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::connect_async;
use serde_json::json;

pub async fn start(cfg: Config, store: Store) -> anyhow::Result<()> {
    let (ws, _) = connect_async(cfg.rpc_ws).await?;
    let (mut write, mut read) = ws.split();

    write.send(json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "logsSubscribe",
        "params": ["all"]
    }).to_string().into()).await?;

    while let Some(msg) = read.next().await {
        let txt = msg?.to_text()?.to_string();
        trigger::handle_log(txt, &cfg, &store).await?;
    }
    Ok(())
}
