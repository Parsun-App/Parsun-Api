use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "DELETE FROM auth_role_permissions WHERE module = 'FINANCE_TREASURY_CASH_CLOSING' AND action = 'VIEW_LIST'",
    )
    .statement()
    .await?;
    Ok(())
}
