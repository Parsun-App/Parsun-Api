use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE returns ADD COLUMN IF NOT EXISTS status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE'").statement().await?;
    tx.query("ALTER TABLE returns ADD COLUMN IF NOT EXISTS cancelled_at TIMESTAMP NULL").statement().await?;
    tx.query("ALTER TABLE returns ADD COLUMN IF NOT EXISTS cancelled_reason VARCHAR(500) NULL").statement().await?;
    tx.query("ALTER TABLE returns ADD COLUMN IF NOT EXISTS cancelled_by UUID NULL").statement().await?;
    tx.query("ALTER TABLE purchase_returns ADD COLUMN IF NOT EXISTS status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE'").statement().await?;
    tx.query("ALTER TABLE purchase_returns ADD COLUMN IF NOT EXISTS cancelled_at TIMESTAMP NULL").statement().await?;
    tx.query("ALTER TABLE purchase_returns ADD COLUMN IF NOT EXISTS cancelled_reason VARCHAR(500) NULL").statement().await?;
    tx.query("ALTER TABLE purchase_returns ADD COLUMN IF NOT EXISTS cancelled_by UUID NULL").statement().await?;
    Ok(())
}
