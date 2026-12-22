use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "degree", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum Degree {
    Aas,
    As,
    Bs,
    Ms,
    PhD,
}
