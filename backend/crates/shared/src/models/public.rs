use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::models::common::Degree;

crate::impl_readonly_table!(Certification, "public.certifications");
crate::impl_readonly_table!(Education, "public.education");
crate::impl_readonly_table!(Institution, "public.institutions");
crate::impl_readonly_table!(Project, "public.projects");
crate::impl_readonly_table!(WorkHistory, "public.work_history");
crate::impl_readonly_table!(Tag, "public.tags");

// Tables

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Certification {
    pub id: i32,
    pub issuer_id: i32,
    pub name: String,
    pub issued: NaiveDate,
    pub expires: Option<NaiveDate>,
    pub badge_url: String,
    pub credential_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Education {
    pub id: i32,
    pub institution_id: i32,
    pub degree: Degree,
    pub name: String,
    pub started: NaiveDate,
    pub finished: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Institution {
    pub id: i32,
    pub name: String,
    pub logo_url: String,
    pub website: String,
    pub location: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Project {
    pub id: i32,
    pub slug: String,
    pub name: String,
    pub brief: String,
    pub description: String,
    pub cover_image_url: Option<String>,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct WorkHistory {
    pub id: i32,
    pub employer_id: i32,
    pub position: String,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Tag {
    pub id: i32,
    pub name: String,
}
