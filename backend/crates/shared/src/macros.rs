#[macro_export]
macro_rules! impl_readonly_table {
    ($ty:ty, $table:literal) => {
        impl $ty {
            pub async fn list_page(
                pool: &sqlx::PgPool,
                limit: i64,
                offset: i64,
            ) -> Result<Vec<$ty>, sqlx::Error> {
                sqlx::query_as::<_, $ty>(concat!(
                    "SELECT * FROM ",
                    $table,
                    " ORDER BY id LIMIT $1 OFFSET $2"
                ))
                .bind(limit)
                .bind(offset)
                .fetch_all(pool)
                .await
            }

            pub async fn get_by_id(
                pool: &sqlx::PgPool,
                id: i32,
            ) -> Result<Option<$ty>, sqlx::Error> {
                sqlx::query_as::<_, $ty>(concat!("SELECT * FROM ", $table, " WHERE id = $1"))
                    .bind(id)
                    .fetch_optional(pool)
                    .await
            }
        }
    };
}
