use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("UPDATE products SET base_unit = 'M'
WHERE code LIKE 'NYLON%' AND base_unit <> 'M'").statement().await?;
    tx.query("UPDATE products SET base_unit = 'KG'
WHERE code LIKE 'MONET%' AND base_unit <> 'KG'").statement().await?;
    tx.query("UPDATE products SET base_unit = 'KG'
WHERE (
code LIKE 'ANCLA%'
OR code LIKE 'ESTOPA%'
OR code = 'EST-001'
OR code = 'CLAVO008'
) AND base_unit <> 'KG'").statement().await?;
    Ok(())
}
