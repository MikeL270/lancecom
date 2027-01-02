#[macro_export]
macro_rules! impl_readonly_table {
        ($ty:ty, $table:literal, all) => {
            $crate::impl_readonly_table!(@get_by_id $ty, $table);

            impl $ty {
                pub async fn list_all(pool: &sqlx::PgPool) -> Result<Vec<$ty>, sqlx::Error> {
                    sqlx::query_as::<_, $ty>(concat!("SELECT * FROM ", $table, " ORDER BY id"))
                        .fetch_all(pool)
                        .await
                }
            }
        };

        ($ty:ty, $table:literal, paged) => {
            $crate::impl_readonly_table!(@get_by_id $ty, $table);

            impl $ty {
                pub async fn list_page(
                pool: &sqlx::PgPool,
                limit: i64,
                offset: i64,
            ) -> Result<$crate::models::common::Paginated<$ty>, sqlx::Error> {


                    let rows = sqlx::query_as::<_, $crate::models::common::RowWithTotal<$ty>>(concat!(
                    "SELECT *, COUNT(*) OVER() AS total FROM ",
                    $table,
                    " ORDER BY id LIMIT $1 OFFSET $2"
                ))
                .bind(limit)
                .bind(offset)
                .fetch_all(pool)
                .await?;

                let total = rows.first().map(|r| r.total).unwrap_or(0);
                let items = rows.into_iter().map(|r| r.item).collect();
                let safe_limit = limit.max(1);
                let total_pages = (total + safe_limit - 1) / safe_limit;

                Ok($crate::models::common::Paginated {
                    items,
                    total,
                    total_pages,
                    limit,
                    offset,
                })
            }
        }
    };

     ($ty:ty, $table:literal, $tag_table:literal,
    $sponsor_table:literal, $fk_col:literal,
    [$($search_col:literal),+], paged) => {
        $crate::impl_readonly_table!(@get_by_id $ty, $table);

        impl $ty {
            pub async fn list_page(
                pool: &sqlx::PgPool,
                limit: i64,
                offset: i64,
                tag_ids: &[i32],
                institution_ids: &[i32],
                q: Option<&str>
            ) -> Result<$crate::models::common::Paginated<$ty>, sqlx::Error> {
                let search_pattern = q
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(|s| format!("%{s}%"));

                let rows = sqlx::query_as::<_, $crate::models::common::RowWithTotal<$ty>>(concat!(
                    "SELECT t.*, COUNT(*) OVER() AS total FROM ",
                    $table,
                    " t WHERE (cardinality($3::int[]) = 0 OR (",
                    "SELECT COUNT(DISTINCT j.tag_id) FROM ",
                    $tag_table,
                    " j WHERE j.",
                    $fk_col,
                    " = t.id AND j.tag_id = ANY($3)",
                    ") = cardinality($3))",
                    " AND (cardinality($4::int[]) = 0 OR (",
                    "SELECT COUNT(DISTINCT rel.inst_id) FROM (",
                    "SELECT t.employer_id AS inst_id UNION ",
                    "SELECT s.sponsor_id AS inst_id FROM ",
                    $sponsor_table,
                    " s where s.",
                    $fk_col,
                    " = t.id",
                    ") rel WHERE rel.inst_id = ANY($4)",
                    ") = cardinality($4)) ",
                    "AND ($5::text IS NULL OR FALSE",
                    $(" OR t.", $search_col, " ILIKE $5",)+
                    " ) ",
                    "ORDER BY t.id LIMIT $1 OFFSET $2",
                ))
                .bind(limit)
                .bind(offset)
                .bind(tag_ids)
                .bind(institution_ids)
                .bind(search_pattern)
                .fetch_all(pool)
                .await?;

                let total = rows.first().map(|r| r.total).unwrap_or(0);
                let items = rows.into_iter().map(|r| r.item).collect();
                let safe_limit = limit.max(1);
                let total_pages = (total + safe_limit - 1) / safe_limit;

                Ok($crate::models::common::Paginated {
                    items,
                    total,
                    total_pages,
                    limit,
                    offset,
                })
            }
        }
    };

    (@get_by_id $ty:ty, $table:literal) => {
        impl $ty {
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
