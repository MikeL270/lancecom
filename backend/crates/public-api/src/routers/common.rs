use crate::error::AppError;

pub fn parse_query_to_id(param_ids: Option<&str>) -> Result<Vec<i32>, AppError> {
    match param_ids {
        None | Some("") => Ok(Vec::new()),
        Some(raw) => raw
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| {
                s.trim()
                    .parse::<i32>()
                    .map_err(|_| AppError::BadRequest(format!("invalid id: {s}")))
            })
            .collect(),
    }
}
