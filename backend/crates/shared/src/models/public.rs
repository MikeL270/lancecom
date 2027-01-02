use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;

use crate::models::common::Degree;

crate::impl_readonly_table!(Certification, "public.certifications", paged);
crate::impl_readonly_table!(Education, "public.education", paged);
crate::impl_readonly_table!(Institution, "public.institutions", all);
crate::impl_readonly_table!(
    ProjectStub,
    "public.projects",
    "public.project_tags",
    "public.project_sponsors",
    "project_id",
    ["name", "brief", "description"],
    paged
);
crate::impl_readonly_table!(WorkHistory, "public.work_history", paged);
crate::impl_readonly_table!(Tag, "public.tags", all);

// Tables

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
#[ts(export, export_to = "models.ts")]
pub struct Certification {
    pub id: i32,
    pub issuer_id: i32,
    pub name: String,
    pub issued: NaiveDate,
    pub expires: Option<NaiveDate>,
    pub badge_url: String,
    pub credential_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
#[ts(export, export_to = "models.ts")]
pub struct Education {
    pub id: i32,
    pub institution_id: i32,
    pub degree: Degree,
    pub name: String,
    pub started: NaiveDate,
    pub finished: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
#[ts(export, export_to = "models.ts")]
pub struct Institution {
    pub id: i32,
    pub name: String,
    pub logo_url: String,
    pub website: String,
    pub location: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
#[ts(export, export_to = "models.ts")]
pub struct ProjectStub {
    pub id: i32,
    pub slug: String,
    pub name: String,
    pub brief: String,
    pub cover_image_url: Option<String>,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
#[ts(export, export_to = "models.ts")]
pub struct Project {
    #[serde(flatten)]
    #[sqlx(flatten)]
    pub stub: ProjectStub,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
#[ts(export, export_to = "models.ts")]
pub struct ProjectDetail {
    #[serde(flatten)]
    #[sqlx(flatten)]
    pub project: Project,
    #[ts(as = "Institution")]
    pub employer: sqlx::types::Json<Institution>,
    #[ts(as = "Vec<Institution>")]
    pub sponsors: sqlx::types::Json<Vec<Institution>>,
    #[ts(as = "Vec<Tag>")]
    pub tags: sqlx::types::Json<Vec<Tag>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
#[ts(export, export_to = "models.ts")]
pub struct WorkHistory {
    pub id: i32,
    pub employer_id: i32,
    pub position: String,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
#[ts(export, export_to = "models.ts")]
pub struct Tag {
    pub id: i32,
    pub name: String,
    pub icon: String,
}
