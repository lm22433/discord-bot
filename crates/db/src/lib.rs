pub use sqlx::PgPool;

/// Connect to PostgreSQL and run any new migrations.
pub async fn connect(url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPool::connect(url).await?;
    sqlx::migrate!().run(&pool).await?;
    Ok(pool)
}
