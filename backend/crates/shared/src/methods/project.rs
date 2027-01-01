use crate::models::public::ProjectDetail;
use sqlx::{PgPool, query_as};

impl ProjectDetail {
    pub async fn get_by_id(pool: &PgPool, id: i32) -> Result<Option<ProjectDetail>, sqlx::Error> {
        query_as::<_, Self>(
            r#"
            SELECT
                p.*,
                to_jsonb(e) AS employer,
                COALESCE(
                    (
                        SELECT jsonb_agg(to_jsonb(s) ORDER BY s.id)
                        FROM public.project_sponsors ps
                        JOIN public.institutions s ON s.id = ps.sponsor_id
                        WHERE ps.project_id = p.id
                    ),
                    '[]'::jsonb
                ) AS sponsors,
                COALESCE(
                    (
                        SELECT jsonb_agg(to_jsonb(t) ORDER BY t.id)
                        FROM public.project_tags pt
                        JOIN public.tags t ON t.id = pt.tag_id
                        WHERE pt.project_id = p.id
                    ),
                    '[]'::jsonb
                ) AS tags
            FROM public.projects p
            JOIN public.institutions e ON e.id = p.employer_id
            WHERE p.id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(pool)
        .await
    }
}
