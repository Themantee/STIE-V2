use rocksdb::DB;
use anyhow::Result;
use serde_json::json;

pub struct Store {
    db: DB,
}

impl Store {
    pub fn open(path: &str) -> Result<Self> {
        Ok(Self {
            db: DB::open_default(path)?
        })
    }

    pub fn save(
        &self,
        sig: &str,
        tx: &impl std::fmt::Debug,
        label: &impl std::fmt::Debug
    ) -> Result<()> {
        let v = json!({
            "tx": format!("{:?}", tx),
            "label": format!("{:?}", label)
        });
        self.db.put(sig, v.to_string())?;
        Ok(())
    }
}
